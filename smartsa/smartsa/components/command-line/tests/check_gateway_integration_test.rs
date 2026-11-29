//! The secondary check gateway against the real Rule checker gateway and a
//! wiremock model server; no real model is called.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    reason = "test code: a failed step is a panic"
)]

use std::net::TcpListener;

use command_line::GatewayPairChecking;
use command_line::core::application::pair_checking::{CheckInput, PairChecking};
use command_line::core::domain::check_config::CheckConfig;
use command_line::core::domain::check_item::CheckItem;
use command_line::core::domain::piece::{Piece, PieceFacts};
use command_line::core::domain::rule_filter::RuleFilter;
use command_line::core::domain::rule_prompt::RulePrompt;
use command_line::core::domain::scope::Scope;
use serde_json::json;
use tempfile::TempDir;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const MODEL: &str = "stub-model";

/// A wiremock server on a runtime of its own: the gateway builds its own
/// runtime, which may not start inside another one.
struct Stub {
    server: Option<MockServer>,
    runtime: tokio::runtime::Runtime,
}

impl Drop for Stub {
    fn drop(&mut self) {
        let _entered = self.runtime.enter();
        drop(self.server.take());
    }
}

impl Stub {
    fn violating() -> Self {
        let runtime = tokio::runtime::Runtime::new().expect("a runtime for the stub");
        let server = runtime.block_on(async {
            let server = MockServer::start().await;
            Mock::given(method("GET"))
                .and(path("/models"))
                .respond_with(
                    ResponseTemplate::new(200).set_body_json(json!({"data": [{"id": MODEL}]})),
                )
                .mount(&server)
                .await;
            let answer = "```json\n{\"violation\": true, \"line\": 2, \"quote\": \"count = 0;\", \"reason\": \"the check resets the counter\"}\n```";
            Mock::given(method("POST"))
                .and(path("/chat/completions"))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "choices": [{"message": {"role": "assistant", "content": answer}}]
                })))
                .mount(&server)
                .await;
            server
        });
        Self {
            server: Some(server),
            runtime,
        }
    }

    fn url(&self) -> String {
        self.server.as_ref().expect("the server runs").uri()
    }
}

fn input(url: &str, cwd: &TempDir) -> CheckInput {
    CheckInput {
        cwd: cwd.path().to_path_buf(),
        config: CheckConfig {
            llm_url: url.to_owned(),
            model: MODEL.to_owned(),
            temperature: "0".to_owned(),
            timeout_seconds: 5,
            retries: 0,
            parallel: 1,
            cache: false,
            cache_dir: ".smartsa/cache".into(),
            prompt_template: "{name}\n{question}\n{code}".to_owned(),
            only_changed_lines: false,
            fail_on: "error".to_owned(),
            color: "never".to_owned(),
            ..CheckConfig::default()
        },
        api_key: None,
        items: vec![CheckItem {
            piece: Piece {
                path: "src/Shop.java".to_owned(),
                language: "java".to_owned(),
                scope: Scope::Method,
                name: "isValid".to_owned(),
                text: "boolean isValid() {\n    count = 0;\n    return true;\n}".to_owned(),
                first_line: 10,
                last_line: 13,
                changed_lines: vec![10, 11, 12, 13],
                facts: PieceFacts::default(),
                before: None,
                message: None,
                short: None,
            },
            rule: RuleFilter {
                id: "N01".to_owned(),
                name: "Query method with a side effect".to_owned(),
                severity: "error".to_owned(),
                scope: "method".to_owned(),
                votes: 1,
                quote_required: true,
                prompt: RulePrompt {
                    question: "Does the query method change state?".to_owned(),
                    ..RulePrompt::default()
                },
                ..RuleFilter::default()
            },
            examples: Vec::new(),
            pair: None,
            short: false,
        }],
    }
}

#[test]
fn a_fenced_violation_becomes_a_finding_with_its_call_counts() {
    let stub = Stub::violating();
    let cwd = TempDir::new().expect("a temp folder");
    let mut steps = Vec::new();

    let output = GatewayPairChecking::new()
        .check(&input(&stub.url(), &cwd), &mut |rule, path| {
            steps.push(format!("{rule} {path}"));
        })
        .expect("the check ran");

    assert_eq!(output.findings.len(), 1);
    let finding = &output.findings[0];
    assert_eq!(finding.path, "src/Shop.java");
    assert_eq!((finding.line, finding.column), (11, 5));
    assert_eq!(finding.severity, "error");
    assert_eq!(finding.rule_id, "N01");
    assert_eq!(finding.quote, "count = 0;");
    assert_eq!(finding.reason, "the check resets the counter");
    assert_eq!(output.calls, 1);
    assert_eq!(output.cache_hits, 0);
    assert_eq!(output.unchecked, 0);
    assert_eq!(output.calls_made.len(), 1);
    assert_eq!(steps, ["N01 src/Shop.java"]);
}

#[test]
fn a_closed_port_gives_the_unreachable_failure() {
    let port = TcpListener::bind("127.0.0.1:0")
        .expect("a free port")
        .local_addr()
        .expect("its address")
        .port();
    let url = format!("http://127.0.0.1:{port}/v1");
    let cwd = TempDir::new().expect("a temp folder");

    let failure = GatewayPairChecking::new()
        .check(&input(&url, &cwd), &mut |_, _| {})
        .expect_err("nothing listens");

    assert_eq!(
        failure.text,
        format!("cannot reach the LLM server at {url}")
    );
    assert_eq!(
        failure.hint,
        "start the server, or set settings.llm_url (--llm-url) to its address"
    );
}
