# Design

## Context

See proposal.md for why. The workspace `smartsa/smartsa/` has one crate per component, each split into `core/` (domain, application) and `adapters/` (primary gateway, secondary adapters); the shared arch test bans serde, clap, YAML, colour crates and `std::fs/env/process` in `core/`; components talk only through gateways. Today `RunCheck` (command-line) loads settings and, on a dry run, reads the diff, cuts pieces and pairs them with rules; a normal run does nothing. `report-writer` (text-report) already writes the report, decides exit 0/1 and draws progress, but nothing calls it. `config-loader` holds every LLM setting (`llm_url`, `model`, `temperature` as text, `llm_api_key_env`, `llm_timeout_seconds`, `llm_retries`, `parallel`, `cache`, `cache_dir`, `only_changed_lines`), the prompt template and the full rules, but its public views expose only what the dry run needs. The L4 page `docs/modules/rule-checker/overview.page.yaml` and `docs/architecture/result-cache.page.yaml` sketch the types and the cache.

## Goals / Non-Goals

**Goals:**
- A new crate `components/rule-checker` that checks a list of pairs and returns findings, counts and per-call facts, with an OpenAI-compatible client and a SQLite cache as secondary adapters.
- The full run in `RunCheck`: settings → diff → pieces → pairs → checks → report → exit code.

**Non-Goals:**
- `callee_signatures` (read, no effect), diff-scope prompt template, JSON/SARIF output, suppression comments.

## Decisions

| Question | Chosen | Why | Rejected |
|---|---|---|---|
| Where the code lives | new crate `components/rule-checker` (core/ + adapters/, arch test via `core_purity_test!()`, slice/component features via `features_main!`) | each component is its own crate; the L4 page names it | a module of command-line |
| Async or threads | core ports are `async fn` traits used through generics; core runs pairs with `futures::stream::iter(..).buffer_unordered(parallel)`; the primary gateway owns a tokio runtime (`new_multi_thread`) and `block_on`s the run; command-line stays sync | sqlx is async only and reqwest's async client fits it; `futures` is already a workspace dependency and keeps tokio out of core | `ureq` + threads (sqlx would still need a runtime); `rusqlite` (kit picks sqlx) |
| HTTP client | `reqwest` (rustls, json) in `adapters/secondary/openai`; `POST {llm_url}/chat/completions` with one user message, `model`, `temperature` (the text parsed to a number in the adapter), `stream: false`; `Authorization: Bearer <key>` only when the key variable is set; per-call timeout from `llm_timeout_seconds` | tech matrix: reqwest/ureq for outbound HTTP | a system message plus a user message (the template is one text) |
| Preflight | before the first real call (after the cache lookups, only when a pair misses the cache): `GET {llm_url}/models`; connection error → `CheckError::Unreachable`; the model id not in the list → `CheckError::UnknownModel` with up to 5 ids for the hint; both become `RunFailure` with exit 2 | gives the spec's exit 2 with a clear message before any work; a run fully answered from the cache needs no server | treating the first failed call as fatal (a 404 says less) |
| Answer parsing | in the openai adapter (serde_json): take the message content, strip a ```` ```json ```` fence, else take the text from the first `{` to its last `}`; decode `{violation, line?, quote?, reason?}`; no object or a bad one → `CallError::Unreadable` | core may not use serde; Qwen fences its JSON | a strict parse |
| Errors of a call | port `LlmClient::ask(&Prompt) -> Result<Answer, CallError>` with `CallError::{Retryable, Unreadable, Unreachable}`; 5xx and timeouts are `Retryable`; other 4xx are `Unreadable`; core retries `Retryable` up to `llm_retries` times, then the vote is lost | the retry rule is policy, so it lives in core and is unit-tested with a fake | retries in the adapter |
| Votes | votes of one pair run one after another; a vote that ends `Unreadable` or out of retries does not count; violation when violating answers > half of the counted answers; the finding comes from the first violating answer; no counted answer → the pair is unchecked | spec; keeps `parallel` meaning "calls at once" | voting over all asked calls |
| Line, quote, column | core `verify`: piece line → file line `first_line + line - 1`; with `quote_required` the trimmed quote must be in the piece text (a quote over several lines is matched against the whole text and its line is the line where it starts); the line is the answer's line when that line holds the quote, else the first piece line that holds it; column = byte offset of the quote in that line + 1 (chars, not bytes); without `quote_required` and no quote the column is 1 and an out-of-piece line is clamped to the piece; with `only_changed_lines` the file line must be in the piece's changed lines | spec; the report shows `line:column` | trusting the model's line |
| Prompt | core `PromptBuilder` replaces exactly `{name} {question} {violation_if} {not_violation} {examples} {language} {code}`; list items are written `- <item>` one per line; each example is `Example (<violation|ok>):`, the code, then `Answer: <json>` built in core as text (`{"violation": true, "line": <n>, "quote": "<quote>", "reason": "<reason>"}` with the line of the quote in the example, or `{"violation": false}`), JSON-escaped by a small core helper | spec 3.2; no serde in core | `format!` over the whole template (would eat the JSON braces) |
| Cache key | SHA-256 (`sha2`) over length-prefixed parts: prompt, model, temperature text, votes; hex | the result-cache page | hashing only the piece text |
| Cache store | `adapters/secondary/sqlite`: sqlx SQLite at `<cache_dir>/verdicts.sqlite` (cwd-relative), WAL, `sqlx::migrate!` with one migration creating `verdict` as the result-cache page draws it; `get` sets `used_at`; `put` upserts; `prune(now - 30 days)` at the end of a run; the folder is created when missing | the result-cache page | a JSON file |
| Broken or newer cache | opening, migrating or the first query fails, or the database holds a migration this binary does not know → the gateway runs with a no-op cache and returns a warning text; command-line prints `warning: …` on stderr (yellow bold on a terminal) | spec; the run must not fail on a cache | failing the run |
| Time | core port `Clock::now() -> u64` (Unix seconds); system clock adapter; tests pass a fixed clock | the 30-day rule needs a testable now | `SystemTime` in core |
| Progress | the gateway takes a `&mut dyn FnMut(&str, &str)` step callback (rule id, path) called once per finished pair (hits too); command-line passes report-writer's `ProgressHandle::step`, after `start(pairs)`, and calls `finish()` before writing the report | report-writer owns indicatif; rule-checker stays free of it | rule-checker depending on report-writer |
| Gateway API | `CheckGateway::check(&CheckRequest, step) -> Result<CheckResult, CheckError>`; `CheckRequest { llm: LlmSettings {url, model, temperature, api_key: Option<String>, timeout, retries, parallel}, cache: CacheSettings {enabled, dir}, template, only_changed_lines, pairs: Vec<CheckPair> }`; `CheckPair { piece: PieceInput {path, language, text, first_line, changed_lines}, rule: RuleInput {id, name, severity, votes, quote_required, question, violation_if, not_violation, examples} }`; `CheckResult { findings (in pair order), calls: u64, cache_hits: u64, unchecked: u64, per_pair: Vec<PairCall {rule_id, path, line, outcome}>, warnings: Vec<String> }`; `CheckError { text, hint }` | data in, data out; the caller maps its own types | passing command-line's types |
| Findings order | results are collected with their pair index and sorted by it before return | spec: same order whatever order calls end in | completion order |
| Settings views | config-loader `MergedSettings` gains `llm() -> LlmView`, `cache() -> CacheView`, `prompt_template()`, `only_changed_lines()`, `model()`; `RuleView` gains `severity`, `quote_required`, `prompt {question, violation_if, not_violation}` and `LanguageSetView.examples: Vec<ExampleView {verdict, code, quote, reason}>`; the API key is read from the env map of the run (the variable `llm_api_key_env` names) and reaches the checker as a plain `String` that no output prints | the views are the only way out of config-loader | rule-checker reading the settings file |
| Run wiring | `DryRunPorts` becomes `RunPorts` with two more ports: `PairChecking` (adapter `GatewayPairChecking` → rule-checker) and `Reporting` (adapter `GatewayReporting` → report-writer); `RunOutcome` gains `report: String` (stdout) and `warnings: Vec<String>` (stderr) and `exit` gains `Findings` (1); `RunCommand` gains `quiet`, `verbose`, `no_cache` if missing; the app's `main.rs` wires the real gateways | the existing port-per-component pattern | calling gateways from `run_check.rs` directly |
| Report facts | version from `CARGO_PKG_VERSION`, mode text, files = changed files read, pieces, rules = distinct rule ids in the pairs, model; `calls` = HTTP chat requests sent (retries included); per-pair call line: `Took(total time)`, `Cached` or `Unchecked`; line of a call line = the piece's first line | report spec | counting pairs as calls |
| `.gitignore` | add `/.smartsa/` | the cache quotes checked code (result-cache page, privacy row) | |
| Default server | keep Ollama `http://localhost:11434/v1` | the proposal and the example file | LM Studio's port |
| Stub model server in tests | adapter integration tests: `wiremock` (tech matrix); slice/component: in-memory fake `LlmClient`; E2E: a small stub OpenAI-compatible server written with `axum` inside the e2e workspace's World, on a real TCP port, scripted per scenario (answers per prompt substring, status codes, delay, model list, request log); the SUT binary talks to it over HTTP | AGENTS.md § Local LLM: "Automated tests never call a real model: they use a stub OpenAI-compatible server" — this project rule beats the kit's E2E rule "real or production-equivalent, no wiremock"; a real HTTP server is the closest stand-in | wiremock in E2E; a real model in CI |
| New dependencies | `reqwest` (rustls-tls, json), `tokio` (rt-multi-thread, time, macros for tests), `sqlx` (sqlite, runtime-tokio, migrate), `sha2`, `serde`, `serde_json`, `wiremock` (dev), `axum` (e2e dev) — each pinned `=x.y.z` at the latest release at apply time | `exact-versions.md` | |
| Version | 0.4.0 in the last task group; version scenarios move to 0.4.0 | proposal | |

### Test level per scenario

| Requirement | Scenario | Level |
|---|---|---|
| Prompt from the template | Placeholders are filled | unit |
| Prompt from the template | Other braces stay | unit |
| Examples in the prompt | Examples carry sample answers | unit |
| Asking the model | The configured model is asked | integration (openai adapter, wiremock) |
| Asking the model | The API key is sent from the environment | integration (bearer header) + E2E (key never in stdout/stderr) |
| Majority of votes | Two of three votes find a violation | component |
| Majority of votes | A tie is no violation | component |
| Reading the answer | A fenced answer is read | integration (openai adapter, wiremock) |
| Reading the answer | The line is counted from the piece | unit |
| Reading the answer | An unreadable answer leaves the pair unchecked | component |
| Quote and changed-line check | A made-up quote is dropped | unit |
| Quote and changed-line check | The quote sets the line and column | unit |
| Quote and changed-line check | A finding on an unchanged line is dropped | unit |
| Quote and changed-line check | A quote is not checked when the rule does not require one | unit |
| Failed calls | A server error is retried | component (fake counts asks) + integration (5xx and timeout map to retryable) |
| Failed calls | Retries run out | component |
| Failed calls | No server stops the run | E2E |
| Failed calls | An unknown model stops the run | E2E |
| Calls at once | Calls run side by side | component (fake tracks open calls) |
| Calls at once | One call at a time | component |
| Calls at once | Findings keep the pair order | component (fake ends calls in reverse order) |
| Result cache | A second run answers from the cache | E2E |
| Result cache | A changed rule is asked again | component (in-memory cache) |
| Result cache | A cached answer is checked again | component |
| Cache upkeep | The cache can be turned off | component |
| Cache upkeep | A broken cache is skipped | E2E |
| Cache upkeep | Old entries are removed | component (in-memory cache prunes) + integration (sqlite adapter, fixed clock) |
| The full run | Planted findings are reported | E2E |
| The full run | Nothing to check | E2E |

## Interface mock

[LLM check messages mock](mock/llm-check.page.yaml) — the new `error:`/`hint:` lines for a missing server and an unknown model, and the cache `warning:` line; the report itself follows the agreed text-report mock.

## Risks / Trade-offs

- [A tokio runtime inside a sync command line] → one runtime per run, built in the gateway; nothing else in the app is async.
- [Servers that do not serve `GET /models`] → OpenAI, Ollama, LM Studio and vLLM all do; a 404 on it is read as "no model list" and the preflight is skipped (only connection errors stop the run then).
- [The E2E stub is our own code] → it is small, scripted per scenario, and the openai adapter is also tested against wiremock; a manual run against LM Studio checks the real model once.
- [Byte vs char columns] → columns count chars; unit tests cover a non-ASCII line.
- [Temperature kept as text] → parsed to `f64` in the openai adapter; a value that does not parse was already refused by the settings check.
