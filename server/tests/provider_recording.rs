//! Verifies one request-body serialization is used for recording and HTTP.

use std::time::Duration;

use cursor_server::{
    config::{ProviderConfig, ProviderKind},
    model::{
        ContentPart, ModelInvocation, ModelRequest, ModelSpec, NewLlmCall, ProjectedContent,
        ProjectedMessage, PromptSpec, ProviderType, Role,
    },
    provider::{CallRecorder, OpenAiChatProvider, Provider},
    store::Store,
};
use futures_util::StreamExt;
use reqwest::header::{HeaderMap, HeaderValue, CONTENT_TYPE};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::TcpListener,
};
use tokio_util::sync::CancellationToken;

struct CapturedRequest {
    content_type: Option<String>,
    body: Vec<u8>,
}

async fn capture_provider_request(
    response: &'static [u8],
) -> (String, tokio::sync::oneshot::Receiver<CapturedRequest>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let (sender, receiver) = tokio::sync::oneshot::channel();
    tokio::spawn(async move {
        let (socket, _) = listener.accept().await.unwrap();
        let mut reader = BufReader::new(socket);
        let captured = read_http_request(&mut reader).await.unwrap();
        let mut socket = reader.into_inner();
        socket.write_all(response).await.unwrap();
        let _ = sender.send(captured);
    });
    (format!("http://{address}/v1/chat/completions"), receiver)
}

async fn read_http_request(
    reader: &mut BufReader<tokio::net::TcpStream>,
) -> std::io::Result<CapturedRequest> {
    let mut headers = Vec::new();
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).await?;
        if line == "\r\n" || line == "\n" || line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.trim_end().split_once(':') {
            headers.push((name.trim().to_ascii_lowercase(), value.trim().to_string()));
        }
    }
    let content_length = headers
        .iter()
        .find(|(name, _)| name == "content-length")
        .and_then(|(_, value)| value.parse::<usize>().ok())
        .unwrap_or(0);
    let mut body = vec![0; content_length];
    if content_length > 0 {
        reader.read_exact(&mut body).await?;
    }
    Ok(CapturedRequest {
        content_type: headers
            .into_iter()
            .find(|(name, _)| name == "content-type")
            .map(|(_, value)| value),
        body,
    })
}

const SSE_RESPONSE: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\n\r\ndata: {\"choices\":[{\"delta\":{\"content\":\"hi\"},\"finish_reason\":null}]}\n\ndata: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n";

async fn start_recorder(store: Store, call_id: &str) -> CallRecorder {
    store.set_detailed_logging(true).await.unwrap();
    CallRecorder::start(
        store,
        NewLlmCall {
            call_id: call_id.into(),
            run_id: "run".into(),
            conversation_id: "conversation".into(),
            provider_call_index: 0,
            model_hash: "model".into(),
            provider_type: ProviderType::OpenAiChat,
            provider_url: "https://example.com".into(),
            request_type: ProviderType::OpenAiChat,
            request_url: "https://example.com/v1/chat/completions".into(),
            model_id: "test-model".into(),
            display_name: "Test Model".into(),
            reasoning_effort: None,
            fast: false,
            message_count: 1,
            tool_count: 0,
            detailed: false,
        },
    )
    .await
    .unwrap()
}

fn invocation() -> ModelInvocation {
    ModelInvocation {
        call_id: "call".into(),
        run_id: "run".into(),
        conversation_id: "conversation".into(),
        provider_call_index: 0,
        request: ModelRequest {
            prompt: PromptSpec {
                instructions: String::new(),
                tools: Vec::new(),
            },
            model: ModelSpec::new("test-model"),
            history: vec![ProjectedMessage {
                message_id: "user-1".into(),
                role: Role::User,
                content: ProjectedContent::Parts(vec![ContentPart::Text {
                    text: "hello".into(),
                }]),
            }],
        },
    }
}

fn config(request_url: String, custom_headers: HeaderMap) -> ProviderConfig {
    ProviderConfig {
        kind: ProviderKind::OpenAiChat,
        request_url,
        api_key: "test-key".into(),
        custom_headers,
        max_output_tokens: None,
        request_timeout: Duration::from_secs(5),
        allowed_body_fields: None,
    }
}

async fn drain(provider: OpenAiChatProvider) {
    let mut stream = provider.stream(invocation(), CancellationToken::new());
    while let Some(event) = stream.next().await {
        event.unwrap();
    }
}

#[tokio::test]
async fn recorded_request_body_matches_bytes_sent_to_the_provider() {
    let directory = tempfile::tempdir().unwrap();
    let store = Store::connect(&format!(
        "sqlite://{}",
        directory.path().join("test.db").display()
    ))
    .await
    .unwrap();
    let recorder = start_recorder(store.clone(), "body-bytes").await;
    let (url, captured) = capture_provider_request(SSE_RESPONSE).await;
    let provider = OpenAiChatProvider::new(reqwest::Client::new(), config(url, HeaderMap::new()))
        .with_recorder(Some(recorder));
    drain(provider).await;

    let captured = captured.await.unwrap();
    let stored: String =
        sqlx::query_scalar("SELECT body_json FROM llm_call_requests WHERE call_id = ?")
            .bind("body-bytes")
            .fetch_one(store.pool())
            .await
            .unwrap();
    let request = store.llm_call_request("body-bytes").await.unwrap().unwrap();
    let summary = store.llm_call("body-bytes").await.unwrap().unwrap();
    assert_eq!(captured.body, stored.as_bytes());
    assert_eq!(
        request.body,
        serde_json::from_slice::<serde_json::Value>(&captured.body).unwrap()
    );
    assert_eq!(summary.request_bytes, Some(captured.body.len() as i64));
    assert_eq!(request.byte_count, captured.body.len() as i64);
    assert_eq!(captured.content_type.as_deref(), Some("application/json"));
}

#[tokio::test]
async fn custom_content_type_overrides_the_json_default() {
    let directory = tempfile::tempdir().unwrap();
    let store = Store::connect(&format!(
        "sqlite://{}",
        directory.path().join("test.db").display()
    ))
    .await
    .unwrap();
    let recorder = start_recorder(store, "content-type").await;
    let (url, captured) = capture_provider_request(SSE_RESPONSE).await;
    let mut headers = HeaderMap::new();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("text/plain"));
    let provider = OpenAiChatProvider::new(reqwest::Client::new(), config(url, headers))
        .with_recorder(Some(recorder));
    drain(provider).await;

    let captured = captured.await.unwrap();
    assert_eq!(captured.content_type.as_deref(), Some("text/plain"));
}
