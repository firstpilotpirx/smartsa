//! The OpenAI-compatible client against a wiremock server.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    reason = "test code"
)]

use std::time::Duration;

use rule_checker::adapters::secondary::openai::openai_client::{OpenAiClient, OpenAiSettings};
use rule_checker::core::application::llm_client::LlmClient;
use rule_checker::core::domain::answer::Answer;
use rule_checker::core::domain::call_error::CallError;
use rule_checker::core::domain::prompt::Prompt;
use serde_json::{Value, json};
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

const MODEL: &str = "qwen2.5-coder-14b-instruct-mlx";
const TEST_KEY: &str = "sk-test-0000";

fn client(url: &str, api_key: Option<&str>, timeout: Duration) -> OpenAiClient {
    OpenAiClient::new(OpenAiSettings {
        url: url.to_owned(),
        model: MODEL.to_owned(),
        temperature: "0.1".to_owned(),
        api_key: api_key.map(str::to_owned),
        timeout,
    })
    .expect("the client is built")
}

fn client_for(server: &MockServer) -> OpenAiClient {
    client(
        &format!("{}/v1", server.uri()),
        None,
        Duration::from_secs(5),
    )
}

fn chat_reply(content: &str) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({
        "id": "chatcmpl-1",
        "object": "chat.completion",
        "choices": [{
            "index": 0,
            "message": { "role": "assistant", "content": content },
            "finish_reason": "stop"
        }]
    }))
}

async fn serve_chat(server: &MockServer, reply: ResponseTemplate) {
    Mock::given(method("POST"))
        .and(path("/v1/chat/completions"))
        .respond_with(reply)
        .mount(server)
        .await;
}

fn prompt() -> Prompt {
    Prompt::new("Does this method break the rule?\n{\"violation\": false}".to_owned())
}

async fn chat_requests(server: &MockServer) -> Vec<Request> {
    server
        .received_requests()
        .await
        .expect("requests are recorded")
        .into_iter()
        .filter(|r| r.url.path() == "/v1/chat/completions")
        .collect()
}

#[tokio::test]
async fn the_configured_model_is_asked() {
    let server = MockServer::start().await;
    serve_chat(&server, chat_reply(r#"{"violation": false}"#)).await;

    let answer = client_for(&server).ask(&prompt()).await;

    assert_eq!(answer, Ok(Answer::default()));
    let requests = chat_requests(&server).await;
    assert_eq!(requests.len(), 1);
    let body: Value = serde_json::from_slice(&requests[0].body).expect("a JSON body");
    assert_eq!(body["model"], MODEL);
    assert_eq!(body["temperature"], json!(0.1));
    assert_eq!(body["stream"], json!(false));
    assert_eq!(
        body["messages"],
        json!([{ "role": "user", "content": prompt().as_str() }])
    );
}

#[tokio::test]
async fn the_api_key_is_sent_as_the_bearer_token() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/chat/completions"))
        .and(header(
            "authorization",
            format!("Bearer {TEST_KEY}").as_str(),
        ))
        .respond_with(chat_reply(r#"{"violation": false}"#))
        .mount(&server)
        .await;
    let client = client(
        &format!("{}/v1", server.uri()),
        Some(TEST_KEY),
        Duration::from_secs(5),
    );

    assert_eq!(client.ask(&prompt()).await, Ok(Answer::default()));
}

#[tokio::test]
async fn no_key_sends_no_authorization_header() {
    let server = MockServer::start().await;
    serve_chat(&server, chat_reply(r#"{"violation": false}"#)).await;

    assert_eq!(
        client_for(&server).ask(&prompt()).await,
        Ok(Answer::default())
    );
    let requests = chat_requests(&server).await;
    assert_eq!(requests.len(), 1);
    assert!(!requests[0].headers.contains_key("authorization"));
}

fn violation() -> Answer {
    Answer {
        violation: true,
        line: Some(3),
        quote: Some("count = 0;".to_owned()),
        reason: Some("the check also resets the counter".to_owned()),
        piece: None,
    }
}

const VIOLATION_JSON: &str = r#"{"violation": true, "line": 3, "quote": "count = 0;", "reason": "the check also resets the counter"}"#;

#[tokio::test]
async fn a_fenced_answer_is_read() {
    let server = MockServer::start().await;
    serve_chat(
        &server,
        chat_reply(&format!("```json\n{VIOLATION_JSON}\n```")),
    )
    .await;

    assert_eq!(client_for(&server).ask(&prompt()).await, Ok(violation()));
}

#[tokio::test]
async fn text_around_the_object_is_read() {
    let server = MockServer::start().await;
    serve_chat(
        &server,
        chat_reply(&format!(
            "Here is my answer: {VIOLATION_JSON} Hope it helps."
        )),
    )
    .await;

    assert_eq!(client_for(&server).ask(&prompt()).await, Ok(violation()));
}

#[tokio::test]
async fn plain_text_is_unreadable() {
    let server = MockServer::start().await;
    serve_chat(&server, chat_reply("Yes, the method breaks the rule.")).await;

    assert_eq!(
        client_for(&server).ask(&prompt()).await,
        Err(CallError::Unreadable)
    );
}

#[tokio::test]
async fn a_server_error_is_retryable() {
    let server = MockServer::start().await;
    serve_chat(&server, ResponseTemplate::new(503)).await;

    assert_eq!(
        client_for(&server).ask(&prompt()).await,
        Err(CallError::Retryable)
    );
}

#[tokio::test]
async fn a_timeout_is_retryable() {
    let server = MockServer::start().await;
    serve_chat(
        &server,
        chat_reply(r#"{"violation": false}"#).set_delay(Duration::from_secs(2)),
    )
    .await;
    let client = client(
        &format!("{}/v1", server.uri()),
        None,
        Duration::from_millis(200),
    );

    assert_eq!(client.ask(&prompt()).await, Err(CallError::Retryable));
}

#[tokio::test]
async fn another_client_error_is_unreadable() {
    let server = MockServer::start().await;
    serve_chat(&server, ResponseTemplate::new(400)).await;

    assert_eq!(
        client_for(&server).ask(&prompt()).await,
        Err(CallError::Unreadable)
    );
}

/// A local address where nothing listens.
fn closed_url() -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a free port");
    let port = listener.local_addr().expect("an address").port();
    drop(listener);
    format!("http://127.0.0.1:{port}/v1")
}

#[tokio::test]
async fn a_closed_port_is_unreachable() {
    let client = client(&closed_url(), None, Duration::from_secs(5));

    assert_eq!(client.ask(&prompt()).await, Err(CallError::Unreachable));
    assert_eq!(client.models().await, Err(CallError::Unreachable));
}

#[tokio::test]
async fn models_lists_the_served_ids() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "list",
            "data": [
                { "id": MODEL, "object": "model" },
                { "id": "qwen2.5-7b-instruct-mlx", "object": "model" }
            ]
        })))
        .mount(&server)
        .await;

    assert_eq!(
        client_for(&server).models().await,
        Ok(Some(vec![
            MODEL.to_owned(),
            "qwen2.5-7b-instruct-mlx".to_owned()
        ]))
    );
}

#[tokio::test]
async fn no_model_list_gives_none() {
    let server = MockServer::start().await;

    assert_eq!(client_for(&server).models().await, Ok(None));
}
