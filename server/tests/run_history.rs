//! Verifies in-memory run history stays aligned with SQL and provider requests.
#[path = "support/fake_provider.rs"]
mod fake_provider;
#[path = "support/fixtures.rs"]
mod fixtures;

use std::sync::Arc;

use cursor_server::{
    model::{
        CanonicalMessage, ConversationId, ModelSpec, Origin, PreparedRun, PromptSpec, Role,
        RunAction, RunId, RunKind,
    },
    provider::{FinishReason, ModelEvent},
    run::{self, CommitCause, RunEngine, RunEvent, RunOutcome},
};

#[tokio::test]
async fn provider_request_history_matches_committed_messages_at_dispatch() {
    let (_directory, store) = fixtures::temp_store().await;
    let conversation_id = ConversationId::new("conversation");
    let base_checkpoint_id = store.ensure_conversation(&conversation_id).await.unwrap();
    let mut initial = CanonicalMessage::text("user-1", Role::User, Origin::User, "hello");
    initial.runtime_event_id = Some("event:user-1".into());
    let provider = fake_provider::FakeProvider::default();
    provider.push(vec![
        ModelEvent::Start {
            model_call_id: "call".into(),
        },
        ModelEvent::TextStart,
        ModelEvent::TextDelta("ok".into()),
        ModelEvent::TextEnd,
        ModelEvent::Done(FinishReason::Stop),
    ]);
    let prepared = PreparedRun {
        run_id: RunId::new("run"),
        cursor_request_id: None,
        conversation_id: conversation_id.clone(),
        kind: RunKind::Root,
        model: ModelSpec::new("model"),
        prompt: PromptSpec {
            instructions: String::new(),
            tools: Vec::new(),
        },
        initial_messages: vec![initial],
        action: RunAction::Start,
        base_checkpoint_id,
    };
    let (port, mut session, handle) = run::channel(prepared.run_id.clone(), 32);
    let cancellation = handle.cancellation();
    let engine_store = store.clone();
    let engine_provider = provider.clone();
    let task = tokio::spawn(async move {
        RunEngine::new(engine_store, Arc::new(engine_provider))
            .run(prepared, port, cancellation)
            .await
    });

    let mut initial_snapshot = None;
    let mut final_checkpoint = None;
    loop {
        match session.events.recv().await.unwrap() {
            RunEvent::MessagesCommitted(committed) => {
                match committed.cause {
                    CommitCause::InitialMessages => {
                        initial_snapshot = Some(committed.messages.clone());
                    }
                    CommitCause::FinalTurn => final_checkpoint = Some(committed.checkpoint_id),
                    _ => {}
                }
                committed.barrier.complete(Ok(()));
            }
            RunEvent::Ended(outcome) => {
                assert_eq!(outcome, RunOutcome::Completed);
                break;
            }
            _ => {}
        }
    }
    assert_eq!(task.await.unwrap(), RunOutcome::Completed);

    let requests = provider.requests();
    assert_eq!(requests.len(), 1);
    let snapshot = initial_snapshot.expect("initial commit snapshot");
    let projected = cursor_server::model::project_messages(&snapshot).unwrap();
    assert_eq!(requests[0].history.len(), projected.len());
    assert_eq!(requests[0].history.len(), 1);

    let checkpoint = final_checkpoint.expect("final checkpoint");
    let sql = store.load_checkpoint_messages(checkpoint).await.unwrap();
    assert_eq!(sql[0].message_id, "user-1");
    assert_eq!(sql.len(), 2);
}
