//! A stub OpenAI-compatible model server for the E2E scenarios: a real HTTP
//! server on a free local port, on its own thread and tokio runtime, scripted
//! per scenario. Automated tests never call a real model.

use std::collections::VecDeque;
use std::net::TcpListener as StdListener;
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::Duration;

use axum::Router;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use serde_json::json;
use tokio::sync::oneshot;

/// The models the stub lists unless a scenario says otherwise.
pub const STUB_MODELS: [&str; 2] = ["qwen2.5-coder-14b-instruct-mlx", "qwen2.5-7b-instruct-mlx"];

/// One request the stub received.
#[derive(Debug, Clone)]
pub struct LoggedRequest {
    pub path: String,
    pub authorization: Option<String>,
    pub body: String,
}

/// What the stub answers and what it saw.
#[derive(Debug)]
struct Script {
    /// (prompt substrings, answer text): the first entry whose substrings
    /// all appear in the prompt wins.
    answers: Vec<(Vec<String>, String)>,
    default_answer: String,
    /// Status codes returned, one per chat request, before any answer.
    statuses: VecDeque<u16>,
    delay: Duration,
    models: Vec<String>,
    log: Vec<LoggedRequest>,
}

type Shared = Arc<Mutex<Script>>;

/// A running stub server; it stops when dropped.
#[derive(Debug)]
pub struct StubLlm {
    port: u16,
    script: Shared,
    shutdown: Option<oneshot::Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl StubLlm {
    /// Starts the stub on `127.0.0.1` at a free port, answering
    /// `{"violation": false}` and listing [`STUB_MODELS`].
    pub fn start() -> Self {
        let listener = StdListener::bind("127.0.0.1:0").expect("bind a free local port");
        listener
            .set_nonblocking(true)
            .expect("a non-blocking listener");
        let port = listener.local_addr().expect("the stub's address").port();
        let script: Shared = Arc::new(Mutex::new(Script {
            answers: Vec::new(),
            default_answer: r#"{"violation": false}"#.to_owned(),
            statuses: VecDeque::new(),
            delay: Duration::ZERO,
            models: STUB_MODELS.iter().map(|m| (*m).to_owned()).collect(),
            log: Vec::new(),
        }));
        let (shutdown, stopped) = oneshot::channel::<()>();
        let state = Arc::clone(&script);
        let thread = std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                .expect("the stub's runtime");
            runtime.block_on(async move {
                let listener =
                    tokio::net::TcpListener::from_std(listener).expect("the stub's listener");
                let app = Router::new()
                    .route("/v1/chat/completions", post(chat))
                    .route("/v1/models", get(models))
                    .with_state(state);
                axum::serve(listener, app)
                    .with_graceful_shutdown(async move {
                        let _ = stopped.await;
                    })
                    .await
                    .expect("the stub serves");
            });
        });
        Self {
            port,
            script,
            shutdown: Some(shutdown),
            thread: Some(thread),
        }
    }

    /// The base URL a run's `llm_url` names: `http://127.0.0.1:<port>/v1`.
    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}/v1", self.port)
    }

    fn script(&self) -> MutexGuard<'_, Script> {
        self.script.lock().expect("the stub's script")
    }

    /// Answers `answer` to every prompt that holds `needle`.
    pub fn answer_when(&self, needle: &str, answer: &str) {
        self.answer_when_all(&[needle], answer);
    }

    /// Answers `answer` to every prompt that holds all of `needles`.
    pub fn answer_when_all(&self, needles: &[&str], answer: &str) {
        let needles = needles.iter().map(|n| (*n).to_owned()).collect();
        self.script().answers.push((needles, answer.to_owned()));
    }

    /// Returns `status` to the next chat requests, one per request, in order.
    #[allow(dead_code, reason = "scripting for scenarios of later changes")]
    pub fn fail_with(&self, statuses: &[u16]) {
        self.script().statuses.extend(statuses);
    }

    /// Waits `delay` before each chat answer.
    #[allow(dead_code, reason = "scripting for scenarios of later changes")]
    pub fn set_delay(&self, delay: Duration) {
        self.script().delay = delay;
    }

    /// The model ids `GET /v1/models` lists.
    #[allow(dead_code, reason = "scripting for scenarios of later changes")]
    pub fn set_models(&self, models: &[&str]) {
        self.script().models = models.iter().map(|m| (*m).to_owned()).collect();
    }

    /// Every request received so far, in order.
    pub fn requests(&self) -> Vec<LoggedRequest> {
        self.script().log.clone()
    }

    /// The chat requests received so far.
    pub fn chat_requests(&self) -> Vec<LoggedRequest> {
        self.requests()
            .into_iter()
            .filter(|r| r.path.ends_with("/chat/completions"))
            .collect()
    }
}

impl Drop for StubLlm {
    fn drop(&mut self) {
        if let Some(shutdown) = self.shutdown.take() {
            let _ = shutdown.send(());
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn log(state: &Shared, uri: &Uri, headers: &HeaderMap, body: String) {
    let authorization = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    state
        .lock()
        .expect("the stub's script")
        .log
        .push(LoggedRequest {
            path: uri.path().to_owned(),
            authorization,
            body,
        });
}

async fn chat(State(state): State<Shared>, uri: Uri, headers: HeaderMap, body: String) -> Response {
    let (status, delay, answer) = {
        log(&state, &uri, &headers, body.clone());
        let mut script = state.lock().expect("the stub's script");
        let status = script.statuses.pop_front();
        let answer = script
            .answers
            .iter()
            .find(|(needles, _)| needles.iter().all(|n| body.contains(n.as_str())))
            .map_or_else(|| script.default_answer.clone(), |(_, a)| a.clone());
        (status, script.delay, answer)
    };
    if let Some(code) = status {
        let code = StatusCode::from_u16(code).expect("a valid status code");
        return (code, "stub failure").into_response();
    }
    if !delay.is_zero() {
        tokio::time::sleep(delay).await;
    }
    axum::Json(json!({
        "choices": [{"message": {"role": "assistant", "content": answer}}]
    }))
    .into_response()
}

async fn models(State(state): State<Shared>, uri: Uri, headers: HeaderMap) -> Response {
    log(&state, &uri, &headers, String::new());
    let ids = state.lock().expect("the stub's script").models.clone();
    let data: Vec<_> = ids.iter().map(|id| json!({"id": id})).collect();
    axum::Json(json!({ "data": data })).into_response()
}
