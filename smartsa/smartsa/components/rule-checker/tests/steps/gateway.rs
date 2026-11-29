//! Steps that drive the rule checker through its gateway, against a stub
//! OpenAI-compatible server (wiremock) and a real cache folder.

use std::fmt;
use std::time::Duration;

use cucumber::{given, then, when};
use rule_checker::{CacheSettings, CheckGateway, CheckRequest, LlmSettings};
use serde_json::json;
use tempfile::TempDir;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::fakes::{MODEL, VIOLATION_LINE, VIOLATION_QUOTE};
use super::world::CheckWorld;

/// A stub model server on its own runtime, kept alive for the scenario.
pub struct StubServer {
    runtime: tokio::runtime::Runtime,
    server: Option<MockServer>,
}

impl Drop for StubServer {
    // A dropped MockServer verifies itself with a futures executor, which
    // may not run inside cucumber's: drop it on a thread of its own.
    fn drop(&mut self) {
        if let Some(server) = self.server.take() {
            let handle = self.runtime.handle().clone();
            let _ = std::thread::spawn(move || {
                let _entered = handle.enter();
                drop(server);
            })
            .join();
        }
    }
}

impl fmt::Debug for StubServer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StubServer")
            .field("uri", &self.url())
            .finish_non_exhaustive()
    }
}

impl StubServer {
    /// A server that serves `MODEL` and reports a violation for every pair.
    fn violating() -> Self {
        let runtime = tokio::runtime::Runtime::new().expect("a runtime for the stub server");
        let server = runtime.block_on(async {
            let server = MockServer::start().await;
            Mock::given(method("GET"))
                .and(path("/models"))
                .respond_with(
                    ResponseTemplate::new(200).set_body_json(json!({"data": [{"id": MODEL}]})),
                )
                .mount(&server)
                .await;
            let content = json!({
                "violation": true,
                "line": VIOLATION_LINE,
                "quote": VIOLATION_QUOTE,
                "reason": "the method resets the counter",
            })
            .to_string();
            Mock::given(method("POST"))
                .and(path("/chat/completions"))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "choices": [{"message": {"role": "assistant", "content": content}}]
                })))
                .mount(&server)
                .await;
            server
        });
        Self {
            runtime,
            server: Some(server),
        }
    }

    fn url(&self) -> String {
        self.server
            .as_ref()
            .map(MockServer::uri)
            .unwrap_or_default()
    }
}

#[given("a model server that reports a violation for every pair")]
fn violating_server(world: &mut CheckWorld) {
    world.server = Some(StubServer::violating());
}

#[given("a cache file that holds no valid cache")]
fn broken_cache_file(world: &mut CheckWorld) {
    let dir = TempDir::new().expect("a temp cache folder");
    std::fs::write(dir.path().join("verdicts.sqlite"), "this is not a database")
        .expect("the broken cache file was written");
    world.cache_dir = Some(dir);
}

#[when("the pair is checked through the gateway")]
fn check_through_gateway(world: &mut CheckWorld) {
    let server = world.server.as_ref().expect("a stub model server");
    let dir = world.cache_dir.as_ref().expect("a cache folder");
    let request = CheckRequest {
        llm: LlmSettings {
            url: server.url(),
            model: MODEL.to_owned(),
            temperature: "0".to_owned(),
            api_key: None,
            timeout: Duration::from_secs(5),
            retries: 0,
            parallel: 2,
        },
        cache: CacheSettings {
            enabled: true,
            dir: dir.path().to_path_buf(),
        },
        template: world.settings.template.clone(),
        change_template: world.settings.change_template.clone(),
        pair_template: world.settings.pair_template.clone(),
        only_changed_lines: false,
        pairs: world.pairs.clone(),
    };
    let mut step = |_: &str, _: &str| {};
    world.gateway_result = Some(CheckGateway::check(&request, &mut step));
}

#[then("the error stream holds a warning about the cache")]
fn warning_about_cache(world: &mut CheckWorld) {
    let result = world
        .gateway_result
        .as_ref()
        .expect("the gateway ran")
        .as_ref()
        .expect("the check did not fail");
    assert_eq!(result.warnings.len(), 1, "warnings: {:?}", result.warnings);
    let warning = &result.warnings[0];
    assert!(
        warning.starts_with("the result cache ") && warning.contains("cannot be used"),
        "warning: {warning}"
    );
}

#[then("the gateway reports one finding")]
fn gateway_reports_one_finding(world: &mut CheckWorld) {
    let result = world
        .gateway_result
        .as_ref()
        .expect("the gateway ran")
        .as_ref()
        .expect("the check did not fail");
    assert_eq!(result.findings.len(), 1, "findings: {:?}", result.findings);
    assert_eq!(result.findings[0].quote, VIOLATION_QUOTE);
}
