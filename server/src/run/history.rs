//! Owns the run's checkpoint pair and guarantees provider history ends with a user message.

use std::sync::Arc;

use crate::{
    model::{
        CanonicalMessage, CheckpointId, ContentPart, ConversationId, ProjectedContent,
        ProjectedMessage, Role, RunId, ToolResult, ToolRoundId,
    },
    store::{Store, ToolCommit},
    Result,
};

use super::{CommitBarrier, CommitCause, MessagesCommitted};

/// In-memory conversation history for one run, keyed by the committed checkpoint.
///
/// SQLite remains the source of truth. The pair is updated only after a successful
/// commit. If the cached digest no longer matches the checkpoint, messages are
/// reloaded from SQL before the next write.
pub(super) struct RunHistory {
    checkpoint_id: CheckpointId,
    messages: Arc<[CanonicalMessage]>,
}

impl RunHistory {
    pub(super) async fn load(store: &Store, checkpoint_id: CheckpointId) -> Result<Self> {
        let messages = store.load_checkpoint_messages(checkpoint_id).await?;
        Ok(Self {
            checkpoint_id,
            messages: Arc::from(messages),
        })
    }

    pub(super) fn checkpoint_id(&self) -> CheckpointId {
        self.checkpoint_id
    }

    pub(super) fn messages(&self) -> &[CanonicalMessage] {
        &self.messages
    }

    pub(super) fn committed(
        &self,
        cause: CommitCause,
        barrier: CommitBarrier,
        tool_round_version: u64,
    ) -> MessagesCommitted {
        MessagesCommitted {
            checkpoint_id: self.checkpoint_id,
            messages: Arc::clone(&self.messages),
            tool_round_version,
            cause,
            barrier,
        }
    }

    pub(super) async fn sync(&mut self, store: &Store, checkpoint_id: CheckpointId) -> Result<()> {
        if self.checkpoint_id != checkpoint_id {
            *self = Self::load(store, checkpoint_id).await?;
            return Ok(());
        }
        let resolved = store
            .resolve_checkpoint_messages(self.checkpoint_id, &self.messages)
            .await?;
        if resolved.as_slice() != self.messages.as_ref() {
            self.messages = Arc::from(resolved);
        }
        Ok(())
    }

    pub(super) async fn append(
        &mut self,
        store: &Store,
        conversation_id: &ConversationId,
        run_id: &RunId,
        additions: &[CanonicalMessage],
    ) -> Result<CheckpointId> {
        self.refresh(store).await?;
        let next = store
            .append_checkpoint(
                conversation_id,
                run_id,
                self.checkpoint_id,
                &self.messages,
                additions,
            )
            .await?;
        if next != self.checkpoint_id {
            self.apply_append(next, additions);
        }
        Ok(next)
    }

    pub(super) async fn append_once(
        &mut self,
        store: &Store,
        conversation_id: &ConversationId,
        run_id: &RunId,
        message: &CanonicalMessage,
    ) -> Result<bool> {
        self.refresh(store).await?;
        let (next, inserted) = store
            .append_message_once(
                conversation_id,
                run_id,
                self.checkpoint_id,
                &self.messages,
                message,
            )
            .await?;
        if inserted {
            self.apply_append(next, std::slice::from_ref(message));
        } else if next != self.checkpoint_id {
            *self = Self::load(store, next).await?;
        }
        Ok(inserted)
    }

    pub(super) async fn replace(
        &mut self,
        store: &Store,
        conversation_id: &ConversationId,
        run_id: &RunId,
        messages: Vec<CanonicalMessage>,
    ) -> Result<CheckpointId> {
        let next = store
            .replace_checkpoint(conversation_id, run_id, self.checkpoint_id, &messages)
            .await?;
        self.checkpoint_id = next;
        self.messages = Arc::from(messages);
        Ok(next)
    }

    pub(super) async fn commit_tool_result(
        &mut self,
        store: &Store,
        conversation_id: &ConversationId,
        run_id: &RunId,
        round_id: &ToolRoundId,
        result: &ToolResult,
    ) -> Result<ToolCommit> {
        let committed = store
            .commit_tool_result(
                conversation_id,
                run_id,
                round_id,
                result,
                self.checkpoint_id,
                &self.messages,
            )
            .await?;
        if committed.base_checkpoint_id == self.checkpoint_id {
            self.apply_append(committed.checkpoint_id, &committed.added);
        } else {
            *self = Self::load(store, committed.checkpoint_id).await?;
        }
        Ok(committed)
    }

    async fn refresh(&mut self, store: &Store) -> Result<()> {
        self.sync(store, self.checkpoint_id).await
    }

    fn apply_append(&mut self, checkpoint_id: CheckpointId, additions: &[CanonicalMessage]) {
        let mut messages = Vec::with_capacity(self.messages.len() + additions.len());
        messages.extend_from_slice(&self.messages);
        messages.extend_from_slice(additions);
        self.checkpoint_id = checkpoint_id;
        self.messages = Arc::from(messages);
    }
}

/// Appends a transient user message when the history ends with the assistant.
///
/// Providers read an assistant-terminated history as a prefill request, and
/// Anthropic refuses it outright: "This model does not support assistant
/// message prefill. The conversation must end with a user message." The
/// appended message is provider-visible only; it is never persisted, so the
/// committed checkpoint stays an exact prefix of the next turn.
pub(super) fn user_terminated(
    mut history: Vec<ProjectedMessage>,
    message_id: &str,
    text: &str,
) -> Vec<ProjectedMessage> {
    if history
        .last()
        .is_none_or(|message| message.role != Role::Assistant)
    {
        return history;
    }
    history.push(ProjectedMessage {
        message_id: message_id.into(),
        role: Role::User,
        content: ProjectedContent::Parts(vec![ContentPart::Text { text: text.into() }]),
    });
    history
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(id: &str, role: Role) -> ProjectedMessage {
        ProjectedMessage {
            message_id: id.into(),
            role,
            content: ProjectedContent::Parts(vec![ContentPart::Text { text: id.into() }]),
        }
    }

    #[test]
    fn assistant_terminated_history_gains_a_user_tail() {
        let history = vec![message("u1", Role::User), message("a1", Role::Assistant)];
        let terminated = user_terminated(history.clone(), "tail", "continue");
        assert_eq!(terminated[..2], history[..]);
        assert_eq!(terminated.last().unwrap().role, Role::User);
        assert_eq!(terminated.last().unwrap().message_id, "tail");
    }

    #[test]
    fn user_and_tool_terminated_histories_are_untouched() {
        let user = vec![message("a1", Role::Assistant), message("u2", Role::User)];
        assert_eq!(user_terminated(user.clone(), "tail", "continue"), user);
        let tool = vec![message("a1", Role::Assistant), message("t1", Role::Tool)];
        assert_eq!(user_terminated(tool.clone(), "tail", "continue"), tool);
        assert!(user_terminated(Vec::new(), "tail", "continue").is_empty());
    }

    #[tokio::test]
    async fn mismatched_checkpoint_id_reloads_sql_history() {
        use crate::{
            model::{
                CanonicalMessage, ConversationId, ModelSpec, Origin, PreparedRun, PromptSpec,
                RunAction, RunId, RunKind,
            },
            store::Store,
        };

        let directory = tempfile::tempdir().unwrap();
        let store = Store::connect(&format!(
            "sqlite://{}",
            directory.path().join("test.db").display()
        ))
        .await
        .unwrap();
        let conversation_id = ConversationId::new("conversation");
        let base = store.ensure_conversation(&conversation_id).await.unwrap();
        let run_id = RunId::new("run");
        store
            .claim_run(&PreparedRun {
                run_id: run_id.clone(),
                cursor_request_id: None,
                conversation_id: conversation_id.clone(),
                kind: RunKind::Root,
                model: ModelSpec::new("model"),
                prompt: PromptSpec {
                    instructions: String::new(),
                    tools: Vec::new(),
                },
                initial_messages: Vec::new(),
                action: RunAction::Resume {
                    pending_tool_round: None,
                },
                base_checkpoint_id: base,
            })
            .await
            .unwrap();
        let message = CanonicalMessage::text("user-1", Role::User, Origin::User, "hello");
        let next = store
            .append_checkpoint(
                &conversation_id,
                &run_id,
                base,
                &[],
                std::slice::from_ref(&message),
            )
            .await
            .unwrap();
        let mut history = RunHistory::load(&store, base).await.unwrap();
        assert!(history.messages().is_empty());
        history.sync(&store, next).await.unwrap();
        assert_eq!(history.checkpoint_id(), next);
        assert_eq!(history.messages(), [message].as_slice());
    }
}
