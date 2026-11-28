use std::time::Duration;

use serde::{Deserialize, Serialize};

use super::answer_text::read_answer;
use crate::core::application::llm_client::LlmClient;
use crate::core::domain::answer::Answer;
use crate::core::domain::call_error::CallError;
use crate::core::domain::prompt::Prompt;

/// How to reach the model server.
pub struct OpenAiSettings {
    /// The API base, such as `http://localhost:11434/v1`.
    pub url: String,
    pub model: String,
    /// The temperature as the settings hold it, such as `0.1`.
    pub temperature: String,
    /// Sent as the bearer token when present; never printed.
    pub api_key: Option<String>,
    /// The longest one call may take.
    pub timeout: Duration,
}

/// An OpenAI-compatible chat client.
pub struct OpenAiClient {
    http: reqwest::Client,
    base: String,
    model: String,
    temperature: f64,
    api_key: Option<String>,
}

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    temperature: f64,
    stream: bool,
    messages: [Message<'a>; 1],
}

#[derive(Serialize)]
struct Message<'a> {
    role: &'a str,
    content: &'a str,
}

#[derive(Deserialize)]
struct ChatResponse {
    #[serde(default)]
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: ReplyMessage,
}

#[derive(Deserialize)]
struct ReplyMessage {
    #[serde(default)]
    content: Option<String>,
}

#[derive(Deserialize)]
struct ModelList {
    data: Vec<ModelEntry>,
}

#[derive(Deserialize)]
struct ModelEntry {
    id: String,
}

impl OpenAiClient {
    /// A client for the given server.
    ///
    /// # Errors
    ///
    /// A text naming the reason when the temperature is not a number or the
    /// HTTP client cannot be built.
    pub fn new(settings: OpenAiSettings) -> Result<Self, String> {
        // A second install (another client in the same process) is refused
        // and harmless: the ring provider is then already the default.
        let _ = rustls::crypto::ring::default_provider().install_default();
        let temperature = settings
            .temperature
            .trim()
            .parse::<f64>()
            .map_err(|_| format!("the temperature {} is not a number", settings.temperature))?;
        let http = reqwest::Client::builder()
            .timeout(settings.timeout)
            .build()
            .map_err(|error| format!("cannot build the HTTP client: {error}"))?;
        Ok(Self {
            http,
            base: settings.url.trim_end_matches('/').to_owned(),
            model: settings.model,
            temperature,
            api_key: settings.api_key,
        })
    }

    fn with_key(&self, request: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        match &self.api_key {
            Some(key) => request.bearer_auth(key),
            None => request,
        }
    }
}

/// A failed send: no connection is unreachable, everything else may pass on
/// a retry.
fn send_error(error: &reqwest::Error) -> CallError {
    if error.is_connect() && !error.is_timeout() {
        CallError::Unreachable
    } else {
        CallError::Retryable
    }
}

/// A failed body read: a timeout may pass on a retry, a bad body will not.
fn body_error(error: &reqwest::Error) -> CallError {
    if error.is_timeout() {
        CallError::Retryable
    } else {
        CallError::Unreadable
    }
}

impl LlmClient for OpenAiClient {
    async fn ask(&self, prompt: &Prompt) -> Result<Answer, CallError> {
        let body = ChatRequest {
            model: &self.model,
            temperature: self.temperature,
            stream: false,
            messages: [Message {
                role: "user",
                content: prompt.as_str(),
            }],
        };
        let request = self
            .http
            .post(format!("{}/chat/completions", self.base))
            .json(&body);
        let response = self
            .with_key(request)
            .send()
            .await
            .map_err(|e| send_error(&e))?;
        let status = response.status();
        if status.is_server_error() {
            return Err(CallError::Retryable);
        }
        if !status.is_success() {
            return Err(CallError::Unreadable);
        }
        let reply: ChatResponse = response.json().await.map_err(|e| body_error(&e))?;
        let content = reply
            .choices
            .into_iter()
            .next()
            .and_then(|choice| choice.message.content)
            .ok_or(CallError::Unreadable)?;
        read_answer(&content)
    }

    async fn models(&self) -> Result<Option<Vec<String>>, CallError> {
        let request = self.http.get(format!("{}/models", self.base));
        let response = self
            .with_key(request)
            .send()
            .await
            .map_err(|e| send_error(&e))?;
        // A 404 (or any other refusal) means the server keeps no model list:
        // the preflight is then skipped.
        if !response.status().is_success() {
            return Ok(None);
        }
        match response.json::<ModelList>().await {
            Ok(list) => Ok(Some(list.data.into_iter().map(|m| m.id).collect())),
            Err(_) => Ok(None),
        }
    }
}
