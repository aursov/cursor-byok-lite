//! Persists immutable internal Conversation checkpoints.
use sha2::{Digest, Sha256};
use sqlx::{Sqlite, Transaction};

use crate::{
    model::{CanonicalMessage, CheckpointId, ConversationId, RunId},
    Error, Result,
};

use super::{now_ms, Store};

impl Store {
    pub async fn ensure_conversation(
        &self,
        conversation_id: &ConversationId,
    ) -> Result<CheckpointId> {
        let _write = self.writes.lock().await;
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let checkpoint = Self::ensure_conversation_tx(&mut tx, conversation_id).await?;
        tx.commit().await?;
        Ok(checkpoint)
    }

    pub async fn load_checkpoint_messages(
        &self,
        checkpoint_id: CheckpointId,
    ) -> Result<Vec<CanonicalMessage>> {
        let mut tx = self.pool.begin().await?;
        let messages = Self::load_checkpoint_messages_tx(&mut tx, checkpoint_id.0).await?;
        tx.commit().await?;
        Ok(messages)
    }

    pub async fn checkpoint_parent(
        &self,
        checkpoint_id: CheckpointId,
    ) -> Result<Option<CheckpointId>> {
        let parent = sqlx::query_scalar::<_, Option<i64>>(
            "SELECT parent_checkpoint_id FROM conversation_checkpoints WHERE checkpoint_id = ?",
        )
        .bind(checkpoint_id.0)
        .fetch_optional(&self.pool)
        .await?
        .flatten()
        .map(CheckpointId);
        Ok(parent)
    }

    pub async fn load_current_messages(
        &self,
        conversation_id: &ConversationId,
    ) -> Result<Vec<CanonicalMessage>> {
        let Some(checkpoint_id) = sqlx::query_scalar::<_, i64>(
            "SELECT current_checkpoint_id FROM conversations WHERE conversation_id = ?",
        )
        .bind(conversation_id.as_str())
        .fetch_optional(&self.pool)
        .await?
        else {
            return Ok(Vec::new());
        };
        self.load_checkpoint_messages(CheckpointId(checkpoint_id))
            .await
    }

    pub async fn match_checkpoint_prefix(
        &self,
        conversation_id: &ConversationId,
        base_checkpoint_id: CheckpointId,
        additions: &[CanonicalMessage],
    ) -> Result<(CheckpointId, usize)> {
        let mut checkpoint = base_checkpoint_id;
        let mut messages = self.load_checkpoint_messages(checkpoint).await?;
        for (index, addition) in additions.iter().enumerate() {
            messages.push(addition.clone());
            let digest = message_digest(&messages)?;
            let child = sqlx::query_scalar::<_, i64>(
                "SELECT checkpoint_id FROM conversation_checkpoints
                 WHERE conversation_id = ? AND parent_checkpoint_id = ? AND state_digest = ?",
            )
            .bind(conversation_id.as_str())
            .bind(checkpoint.0)
            .bind(digest.as_slice())
            .fetch_optional(&self.pool)
            .await?
            .map(CheckpointId);
            let Some(child) = child else {
                return Ok((checkpoint, index));
            };
            checkpoint = child;
        }
        Ok((checkpoint, additions.len()))
    }

    pub async fn import_checkpoint(
        &self,
        conversation_id: &ConversationId,
        messages: &[CanonicalMessage],
    ) -> Result<CheckpointId> {
        let digest = message_digest(messages)?;
        let _write = self.writes.lock().await;
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let current = Self::ensure_conversation_tx(&mut tx, conversation_id).await?;
        if let Some(existing) = sqlx::query_scalar::<_, i64>(
            "SELECT checkpoint_id FROM conversation_checkpoints
             WHERE conversation_id = ? AND state_digest = ?",
        )
        .bind(conversation_id.as_str())
        .bind(digest.as_slice())
        .fetch_optional(&mut *tx)
        .await?
        {
            tx.commit().await?;
            return Ok(CheckpointId(existing));
        }

        let current_messages = Self::load_checkpoint_messages_tx(&mut tx, current.0).await?;
        let (parent, additions) = if messages.starts_with(&current_messages) {
            (current, &messages[current_messages.len()..])
        } else {
            let root: i64 = sqlx::query_scalar(
                "SELECT checkpoint_id FROM conversation_checkpoints
                 WHERE conversation_id = ? AND parent_checkpoint_id IS NULL",
            )
            .bind(conversation_id.as_str())
            .fetch_one(&mut *tx)
            .await?;
            (CheckpointId(root), messages)
        };
        let checkpoint =
            Self::insert_checkpoint_tx(&mut tx, conversation_id, parent, additions, digest).await?;
        tx.commit().await?;
        Ok(checkpoint)
    }

    pub async fn append_checkpoint(
        &self,
        conversation_id: &ConversationId,
        run_id: &RunId,
        expected: CheckpointId,
        current: &[CanonicalMessage],
        additions: &[CanonicalMessage],
    ) -> Result<CheckpointId> {
        if additions.is_empty() {
            return Ok(expected);
        }
        let current = self.resolve_checkpoint_messages(expected, current).await?;
        let mut full = current;
        full.extend_from_slice(additions);
        let digest = message_digest(&full)?;
        let _write = self.writes.lock().await;
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let checkpoint = Self::append_checkpoint_with_digest_tx(
            &mut tx,
            conversation_id,
            run_id,
            expected,
            additions,
            digest,
        )
        .await?;
        tx.commit().await?;
        Ok(checkpoint)
    }

    pub async fn replace_checkpoint(
        &self,
        conversation_id: &ConversationId,
        run_id: &RunId,
        expected: CheckpointId,
        messages: &[CanonicalMessage],
    ) -> Result<CheckpointId> {
        let digest = message_digest(messages)?;
        let _write = self.writes.lock().await;
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        Self::require_active_head_tx(&mut tx, conversation_id, run_id, expected).await?;
        let root: i64 = sqlx::query_scalar(
            "SELECT checkpoint_id FROM conversation_checkpoints
             WHERE conversation_id = ? AND parent_checkpoint_id IS NULL",
        )
        .bind(conversation_id.as_str())
        .fetch_one(&mut *tx)
        .await?;
        let checkpoint = Self::insert_checkpoint_tx(
            &mut tx,
            conversation_id,
            CheckpointId(root),
            messages,
            digest,
        )
        .await?;
        let updated = sqlx::query(
            "UPDATE conversations SET current_checkpoint_id = ?, updated_at_ms = ?
             WHERE conversation_id = ? AND current_checkpoint_id = ? AND active_run_id = ?",
        )
        .bind(checkpoint.0)
        .bind(now_ms())
        .bind(conversation_id.as_str())
        .bind(expected.0)
        .bind(run_id.as_str())
        .execute(&mut *tx)
        .await?
        .rows_affected();
        if updated != 1 {
            return Err(Error::Store(format!(
                "lost active ownership while replacing checkpoint for run {run_id}"
            )));
        }
        sqlx::query("UPDATE runs SET head_checkpoint_id = ?, updated_at_ms = ? WHERE run_id = ?")
            .bind(checkpoint.0)
            .bind(now_ms())
            .bind(run_id.as_str())
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(checkpoint)
    }

    pub async fn append_message_once(
        &self,
        conversation_id: &ConversationId,
        run_id: &RunId,
        expected: CheckpointId,
        current: &[CanonicalMessage],
        message: &CanonicalMessage,
    ) -> Result<(CheckpointId, bool)> {
        let current = self.resolve_checkpoint_messages(expected, current).await?;
        if let Some(existing) = current.iter().find(|existing| {
            existing.message_id == message.message_id
                || message.runtime_event_id.is_some()
                    && existing.runtime_event_id == message.runtime_event_id
        }) {
            return if existing == message {
                Ok((expected, false))
            } else {
                Err(Error::Store(format!(
                    "message id or runtime event reused with different content: {}",
                    message.message_id
                )))
            };
        }
        Ok((
            self.append_checkpoint(
                conversation_id,
                run_id,
                expected,
                &current,
                std::slice::from_ref(message),
            )
            .await?,
            true,
        ))
    }

    pub(crate) async fn resolve_checkpoint_messages(
        &self,
        checkpoint_id: CheckpointId,
        cached: &[CanonicalMessage],
    ) -> Result<Vec<CanonicalMessage>> {
        let digest = message_digest(cached)?;
        let stored: Option<Vec<u8>> = sqlx::query_scalar(
            "SELECT state_digest FROM conversation_checkpoints WHERE checkpoint_id = ?",
        )
        .bind(checkpoint_id.0)
        .fetch_optional(&self.pool)
        .await?;
        if stored.as_deref() == Some(digest.as_slice()) {
            return Ok(cached.to_vec());
        }
        self.load_checkpoint_messages(checkpoint_id).await
    }

    pub(crate) async fn append_checkpoint_tx(
        tx: &mut Transaction<'_, Sqlite>,
        conversation_id: &ConversationId,
        run_id: &RunId,
        expected: CheckpointId,
        current: &[CanonicalMessage],
        additions: &[CanonicalMessage],
    ) -> Result<CheckpointId> {
        let mut full = current.to_vec();
        full.extend_from_slice(additions);
        let digest = message_digest(&full)?;
        Self::append_checkpoint_with_digest_tx(
            tx,
            conversation_id,
            run_id,
            expected,
            additions,
            digest,
        )
        .await
    }

    async fn append_checkpoint_with_digest_tx(
        tx: &mut Transaction<'_, Sqlite>,
        conversation_id: &ConversationId,
        run_id: &RunId,
        expected: CheckpointId,
        additions: &[CanonicalMessage],
        digest: [u8; 32],
    ) -> Result<CheckpointId> {
        Self::require_active_head_tx(tx, conversation_id, run_id, expected).await?;
        if sqlx::query_scalar::<_, i64>(
            "SELECT checkpoint_id FROM conversation_checkpoints
             WHERE conversation_id = ? AND state_digest = ?",
        )
        .bind(conversation_id.as_str())
        .bind(digest.as_slice())
        .fetch_optional(&mut **tx)
        .await?
        .is_some()
        {
            return Err(Error::Store(
                "active append would reuse an existing checkpoint instead of creating a child"
                    .into(),
            ));
        }
        let checkpoint =
            Self::insert_checkpoint_tx(tx, conversation_id, expected, additions, digest).await?;
        let updated = sqlx::query(
            "UPDATE conversations SET current_checkpoint_id = ?, updated_at_ms = ?
             WHERE conversation_id = ? AND current_checkpoint_id = ? AND active_run_id = ?",
        )
        .bind(checkpoint.0)
        .bind(now_ms())
        .bind(conversation_id.as_str())
        .bind(expected.0)
        .bind(run_id.as_str())
        .execute(&mut **tx)
        .await?
        .rows_affected();
        if updated != 1 {
            return Err(Error::Store(format!(
                "lost active ownership while appending checkpoint for run {run_id}"
            )));
        }
        sqlx::query("UPDATE runs SET head_checkpoint_id = ?, updated_at_ms = ? WHERE run_id = ?")
            .bind(checkpoint.0)
            .bind(now_ms())
            .bind(run_id.as_str())
            .execute(&mut **tx)
            .await?;
        Ok(checkpoint)
    }

    async fn insert_checkpoint_tx(
        tx: &mut Transaction<'_, Sqlite>,
        conversation_id: &ConversationId,
        parent: CheckpointId,
        additions: &[CanonicalMessage],
        digest: [u8; 32],
    ) -> Result<CheckpointId> {
        for message in additions {
            Self::put_message_tx(tx, conversation_id, message).await?;
        }
        let checkpoint = sqlx::query(
            "INSERT INTO conversation_checkpoints
             (conversation_id, parent_checkpoint_id, state_digest, created_at_ms)
             VALUES (?, ?, ?, ?)",
        )
        .bind(conversation_id.as_str())
        .bind(parent.0)
        .bind(digest.as_slice())
        .bind(now_ms())
        .execute(&mut **tx)
        .await?
        .last_insert_rowid();
        for (ordinal, message) in additions.iter().enumerate() {
            sqlx::query(
                "INSERT INTO checkpoint_messages(checkpoint_id, ordinal, conversation_id, message_id)
                 VALUES (?, ?, ?, ?)",
            )
            .bind(checkpoint)
            .bind(ordinal as i64)
            .bind(conversation_id.as_str())
            .bind(&message.message_id)
            .execute(&mut **tx)
            .await?;
        }
        Ok(CheckpointId(checkpoint))
    }
}

pub(crate) fn message_digest(messages: &[CanonicalMessage]) -> Result<[u8; 32]> {
    let mut hasher = Sha256::new();
    for message in messages {
        let bytes = serde_json::to_vec(message)?;
        hasher.update((bytes.len() as u64).to_be_bytes());
        hasher.update(bytes);
    }
    Ok(hasher.finalize().into())
}

#[cfg(test)]
mod tests {
    use crate::model::{
        CanonicalMessage, ConversationId, MessageContent, ModelSpec, Origin, PreparedRun,
        PromptSpec, Role, RunAction, RunId, RunKind, ToolCall, ToolResult, ToolRoundAssistant,
        ToolRoundId,
    };

    use super::*;

    async fn claimed() -> (
        tempfile::TempDir,
        Store,
        ConversationId,
        RunId,
        CheckpointId,
    ) {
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
        (directory, store, conversation_id, run_id, base)
    }

    fn user(id: &str, text: &str) -> CanonicalMessage {
        let mut message = CanonicalMessage::text(id, Role::User, Origin::User, text);
        message.runtime_event_id = Some(format!("event:{id}"));
        message
    }

    fn assistant(id: &str, text: &str) -> CanonicalMessage {
        CanonicalMessage {
            message_id: id.into(),
            role: Role::Assistant,
            origin: Origin::Assistant,
            content: MessageContent::Assistant {
                text: text.into(),
                thinking: String::new(),
                tool_round_id: None,
                replay_state: None,
                tool_calls: Vec::new(),
            },
            runtime_event_id: None,
        }
    }

    #[tokio::test]
    async fn duplicate_runtime_event_in_the_current_branch_is_idempotent() {
        let (_directory, store, conversation_id, run_id, mut checkpoint) = claimed().await;
        let message = user("user-1", "hello");
        let (next, inserted) = store
            .append_message_once(&conversation_id, &run_id, checkpoint, &[], &message)
            .await
            .unwrap();
        assert!(inserted);
        checkpoint = next;
        let current = store.load_checkpoint_messages(checkpoint).await.unwrap();
        let (same, inserted) = store
            .append_message_once(&conversation_id, &run_id, checkpoint, &current, &message)
            .await
            .unwrap();
        assert!(!inserted);
        assert_eq!(same, checkpoint);
        assert_eq!(
            store.load_checkpoint_messages(checkpoint).await.unwrap(),
            current
        );
    }

    #[tokio::test]
    async fn compaction_does_not_treat_pre_compaction_ids_as_duplicates() {
        let (_directory, store, conversation_id, run_id, checkpoint) = claimed().await;
        let old_user = user("user-old", "first");
        let checkpoint = store
            .append_checkpoint(
                &conversation_id,
                &run_id,
                checkpoint,
                &[],
                &[old_user.clone(), assistant("assistant-old", "ok")],
            )
            .await
            .unwrap();
        let summary = user("summary", "compacted");
        let checkpoint = store
            .replace_checkpoint(
                &conversation_id,
                &run_id,
                checkpoint,
                std::slice::from_ref(&summary),
            )
            .await
            .unwrap();
        let compacted = store.load_checkpoint_messages(checkpoint).await.unwrap();
        assert_eq!(compacted, vec![summary.clone()]);
        let (next, inserted) = store
            .append_message_once(&conversation_id, &run_id, checkpoint, &compacted, &old_user)
            .await
            .unwrap();
        assert!(inserted);
        assert_eq!(
            store.load_checkpoint_messages(next).await.unwrap(),
            vec![summary, old_user]
        );
    }

    #[tokio::test]
    async fn stale_cached_history_is_reloaded_from_sql_before_append() {
        let (_directory, store, conversation_id, run_id, checkpoint) = claimed().await;
        let first = user("user-1", "hello");
        let checkpoint = store
            .append_checkpoint(
                &conversation_id,
                &run_id,
                checkpoint,
                &[],
                std::slice::from_ref(&first),
            )
            .await
            .unwrap();
        let second = user("user-2", "again");
        let next = store
            .append_checkpoint(
                &conversation_id,
                &run_id,
                checkpoint,
                &[],
                std::slice::from_ref(&second),
            )
            .await
            .unwrap();
        assert_eq!(
            store.load_checkpoint_messages(next).await.unwrap(),
            vec![first, second]
        );
    }

    #[tokio::test]
    async fn append_and_tool_result_keep_run_history_equal_to_sql() {
        let (_directory, store, conversation_id, run_id, checkpoint) = claimed().await;
        let first = user("user-1", "hello");
        let mut current = Vec::new();
        let checkpoint = store
            .append_checkpoint(
                &conversation_id,
                &run_id,
                checkpoint,
                &current,
                std::slice::from_ref(&first),
            )
            .await
            .unwrap();
        current.push(first);
        assert_eq!(
            store.load_checkpoint_messages(checkpoint).await.unwrap(),
            current
        );

        let round_id = ToolRoundId::new("round");
        store
            .create_tool_round(
                &round_id,
                &run_id,
                checkpoint,
                &ToolRoundAssistant {
                    text: "call".into(),
                    thinking: String::new(),
                    model_call_id: "model:0".into(),
                    replay_state: None,
                },
                &[ToolCall {
                    index: 0,
                    call_id: "call-1".into(),
                    model_call_id: "model:0".into(),
                    name: "read".into(),
                    arguments_text: "{}".into(),
                    arguments: serde_json::json!({}),
                    argument_error: None,
                }],
                None,
            )
            .await
            .unwrap();
        let committed = store
            .commit_tool_result(
                &conversation_id,
                &run_id,
                &round_id,
                &ToolResult {
                    call_id: "call-1".into(),
                    content: "ok".into(),
                    is_error: false,
                    image: None,
                },
                checkpoint,
                &current,
            )
            .await
            .unwrap();
        current.extend(committed.added.iter().cloned());
        assert_eq!(
            store
                .load_checkpoint_messages(committed.checkpoint_id)
                .await
                .unwrap(),
            current
        );
    }

    #[tokio::test]
    async fn match_checkpoint_prefix_reuses_digest_matched_children() {
        let (_directory, store, conversation_id, run_id, base) = claimed().await;
        let first = user("user-1", "hello");
        let second = assistant("assistant-1", "ok");
        let after_user = store
            .append_checkpoint(
                &conversation_id,
                &run_id,
                base,
                &[],
                std::slice::from_ref(&first),
            )
            .await
            .unwrap();
        let current = store.load_checkpoint_messages(after_user).await.unwrap();
        let after_assistant = store
            .append_checkpoint(
                &conversation_id,
                &run_id,
                after_user,
                &current,
                std::slice::from_ref(&second),
            )
            .await
            .unwrap();
        let (matched, reused) = store
            .match_checkpoint_prefix(&conversation_id, base, &[first, second])
            .await
            .unwrap();
        assert_eq!(matched, after_assistant);
        assert_eq!(reused, 2);
    }
}
