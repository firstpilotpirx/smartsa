## 1. Rule checker crate and the prompt

Files: `smartsa/smartsa/components/rule-checker/` (new: Cargo.toml, src/lib.rs, src/core/, tests/arch_test.rs), `smartsa/smartsa/Cargo.toml`, `metrics/unsafe.tsv`
Needs: none

- [x] 1.1 Create the crate `components/rule-checker` (core/ + adapters/, `core_purity_test!()` arch test), add it to the workspace deps and `metrics/unsafe.tsv` (`rule-checker 0`); domain types `RuleInput`, `PieceInput`, `CheckPair`, `Answer`, `Finding`, `Prompt`
- [x] 1.2 Red: unit test for "Placeholders are filled" (lists one item per line, examples with their sample answers)
- [x] 1.3 Green: core `PromptBuilder` and the example-answer JSON text helper
- [x] 1.4 Red: unit test for "Other braces stay"
- [x] 1.5 Green: replace only the seven known placeholders
- [x] 1.6 Red: unit test for "Examples carry sample answers"
- [x] 1.7 Green: write each example's sample answer
- [ ] 1.8 Commit the group

## 2. Line, quote and changed-line check

Files: `smartsa/smartsa/components/rule-checker/src/core/`
Needs: 1

- [x] 2.1 Red: unit test for "The line is counted from the piece"
- [x] 2.2 Green: core `verify` maps the piece line to the file line
- [x] 2.3 Red: unit test for "A made-up quote is dropped"
- [x] 2.4 Green: drop a violation whose trimmed quote is not in the piece when `quote_required`
- [x] 2.5 Red: unit test for "The quote sets the line and column" (also a non-ASCII line)
- [x] 2.6 Green: line from the quote, the model's line when several lines hold it, column in chars
- [x] 2.7 Red: unit test for "A finding on an unchanged line is dropped"
- [x] 2.8 Green: keep only changed lines with `only_changed_lines`
- [x] 2.9 Red: unit test for "A quote is not checked when the rule does not require one"
- [x] 2.10 Green: no quote check without `quote_required`; column 1, line clamped to the piece
- [ ] 2.11 Commit the group

## 3. Checking pairs: votes, retries, calls at once, cache rules

Files: `smartsa/smartsa/components/rule-checker/src/core/application/`, `smartsa/smartsa/components/rule-checker/tests/` (component features, fakes)
Needs: 2

- [ ] 3.1 Core ports `LlmClient` (`ask`, `models`), `VerdictCache` (`get`, `put`, `prune`), `Clock`; in-memory fakes for tests; cache key (SHA-256 over prompt, model, temperature, votes)
- [ ] 3.2 Red: component scenarios "Two of three votes find a violation" and "A tie is no violation"
- [ ] 3.3 Green: core `check_pairs` asks each pair `votes` times and takes the majority of counted answers
- [ ] 3.4 Red: component scenario "An unreadable answer leaves the pair unchecked"
- [ ] 3.5 Green: an unreadable answer is no vote; no counted vote → unchecked, counted
- [ ] 3.6 Red: component scenarios "A server error is retried" and "Retries run out"
- [ ] 3.7 Green: retry `Retryable` up to `llm_retries` times; count every request as a call
- [ ] 3.8 Red: component scenarios "Calls run side by side" and "One call at a time"
- [ ] 3.9 Green: `buffer_unordered(parallel)` over pairs; findings sorted back into pair order
- [ ] 3.10 Red: component scenarios "A changed rule is asked again", "A cached answer is checked again" and "The cache can be turned off"
- [ ] 3.11 Green: look up every key first, verify cached answers again, write only checked pairs, no cache when turned off, prune at the end; preflight `models` only when a pair misses the cache
- [ ] 3.12 Commit the group

## 4. OpenAI-compatible client

Files: `smartsa/smartsa/components/rule-checker/src/adapters/secondary/openai/`, `smartsa/smartsa/components/rule-checker/tests/openai_integration_test.rs`, `smartsa/smartsa/Cargo.toml`
Needs: 3

- [ ] 4.1 Add pinned `reqwest`, `tokio`, `serde`, `serde_json`, `wiremock` (dev) to the workspace
- [ ] 4.2 Red: integration test for "The configured model is asked" (wiremock sees model, temperature, prompt)
- [ ] 4.3 Green: `OpenAiClient::ask` posts one chat request
- [ ] 4.4 Red: integration test for "The API key is sent from the environment" (bearer header; none when the key is absent)
- [ ] 4.5 Green: send the key as the bearer token when given
- [ ] 4.6 Red: integration test for "A fenced answer is read" (also text around the object, and plain text → unreadable)
- [ ] 4.7 Green: strip the fence, take the first object, decode the answer
- [ ] 4.8 Red: integration tests: 5xx and a timeout give retryable, other 4xx unreadable, a closed port unreachable, `models` lists ids and a 404 on it gives no list
- [ ] 4.9 Green: map the errors and implement `models`
- [ ] 4.10 Commit the group

## 5. SQLite result cache

Files: `smartsa/smartsa/components/rule-checker/src/adapters/secondary/sqlite/`, `smartsa/smartsa/components/rule-checker/migrations/`, `smartsa/smartsa/components/rule-checker/tests/sqlite_integration_test.rs`, `smartsa/smartsa/Cargo.toml`
Needs: 3, 4

- [ ] 5.1 Add pinned `sqlx` (sqlite, runtime-tokio, migrate) and `sha2` to the workspace
- [ ] 5.2 Red: integration test: put then get returns the answer and sets `used_at`; a missing folder is created
- [ ] 5.3 Green: `SqliteVerdictCache` with the `verdict` migration and WAL
- [ ] 5.4 Red: integration test for "Old entries are removed" (fixed clock)
- [ ] 5.5 Green: `prune` deletes rows unused for 30 days
- [ ] 5.6 Red: integration tests: a file that is not a database and a database with an unknown migration give an open error
- [ ] 5.7 Green: report both as an open error with its reason
- [ ] 5.8 Commit the group

## 6. Rule checker gateway and settings views

Files: `smartsa/smartsa/components/rule-checker/src/adapters/primary/`, `smartsa/smartsa/components/config-loader/src/adapters/primary/settings/gateway/`
Needs: 4, 5

- [ ] 6.1 Red: unit tests for the new config-loader views: `llm()`, `cache()`, `prompt_template()`, `only_changed_lines()`, `model()`, and `RuleView` severity, quote_required, prompt and examples
- [ ] 6.2 Green: add the views
- [ ] 6.3 Red: component scenario: the gateway with a broken cache file returns findings and one warning
- [ ] 6.4 Green: `CheckGateway::check` builds the runtime, the adapters and the system clock, falls back to a no-op cache with a warning, maps unreachable and unknown model to `CheckError` with the hints of the mock
- [ ] 6.5 Commit the group

## 7. The full run

Files: `smartsa/smartsa/components/command-line/src/`, `smartsa/smartsa/components/command-line/tests/`, `smartsa/smartsa/apps/smartsa/src/main.rs`, `smartsa/e2e/` (stub server, steps, `tests/features/rule_check.feature`), `smartsa/smartsa/Cargo.toml`, `smartsa/e2e/Cargo.toml`
Needs: 6

- [ ] 7.1 E2E stub OpenAI-compatible server (axum, in the World, real TCP port, scripted answers, status codes, delay, model list, request log); pinned `axum`
- [ ] 7.2 Red: E2E "Planted findings are reported" and "Nothing to check"
- [ ] 7.3 Green: `RunPorts` with `PairChecking` and `Reporting` ports and their gateway adapters; `RunCheck` runs settings → diff → pieces → pairs → checks → report; `RunOutcome` carries the report, warnings and exit 1; progress on stderr; `main.rs` wires the real gateways
- [ ] 7.4 Red: E2E "No server stops the run" and "An unknown model stops the run"
- [ ] 7.5 Green: `CheckError` becomes the run failure with exit 2
- [ ] 7.6 Red: E2E "A second run answers from the cache" and "A broken cache is skipped"
- [ ] 7.7 Green: cache settings and `--no-cache` reach the checker; warnings print as `warning:` on stderr, yellow bold on a terminal
- [ ] 7.8 Red: E2E "The API key is sent from the environment" (the key is in neither output)
- [ ] 7.9 Green: read the key from the variable the settings name and pass it only to the checker
- [ ] 7.10 Integration tests for the command-line adapters `GatewayPairChecking` (against the rule-checker gateway and a wiremock server) and `GatewayReporting` (writes a report to a buffer)
- [ ] 7.11 Commit the group

## 8. Docs and version

Files: `AGENTS.md`, `docs/modules/rule-checker/overview.page.yaml`, `docs/architecture/smartsa-cli.page.yaml`, `.gitignore`, `smartsa/smartsa/Cargo.toml`, version scenarios in `smartsa/smartsa/components/command-line/tests/` and `smartsa/e2e/tests/features/lint_cli.feature`
Needs: 7

- [ ] 8.1 Update the L4 rule-checker page to the real types and ports; mark the run wiring on the container page
- [ ] 8.2 Add `/.smartsa/` to `.gitignore`
- [ ] 8.3 Set the workspace version to 0.4.0, move the version scenarios to 0.4.0 and fix the version line in `AGENTS.md` § Release
- [ ] 8.4 Commit the group

Manual checks the user performs: none (the project lists no area for a manual run).
