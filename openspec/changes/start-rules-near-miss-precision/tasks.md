## 1. Sharper L01 and C01 prompts

Files: `docs/smartsa.example.yaml` (moved to `components/config-loader/rules/L01.yaml` and `C01.yaml` when `rule-sets` merged)
Needs: none

- [x] 1.1 L01: rewrite `prompt.question` to restate the message as a requirement first and check that the condition is true exactly when it is broken; add `not_violation` items for negative requirements ("must not exceed", "cannot be empty") whose guard checks the opposite
- [x] 1.2 L01: add a second `ok` example with a "must not exceed" message and its correct guard to each language set (java/typescript/python, go, rust); no name or code from `smartsa/e2e/tests/fixtures/start-rules/`
- [x] 1.3 C01: rewrite `prompt.question` to pair each argument with the parameter at its position and report only when an argument clearly means a different parameter of the same signature; add `not_violation` items for an argument whose name differs from the parameter but fits its meaning, and for a call where only one argument's name can be matched
- [x] 1.4 C01: add a second `ok` example with a correctly ordered call whose argument names differ from the parameter names to each language set; no name or code from `smartsa/e2e/tests/fixtures/start-rules/`
- [x] 1.5 Run `just e2e "start rules"` (the start-rules E2E scenarios) and the config-loader tests that read the example file; both pass
- [x] 1.6 Commit the group

## 2. Manual run with the real model

Files: `openspec/changes/start-rules-near-miss-precision/manual-run.md`, `docs/smartsa.example.yaml`
Needs: 1

- [x] 2.1 Run the baseline first (the example file from `origin/main`), then the new one: run smartsa with the real local model (`SMARTSA_LLM_URL=http://127.0.0.1:1234/v1 SMARTSA_MODEL=qwen2.5-coder-14b-instruct-mlx`, `--all --no-cache`, the example file as `smartsa.yaml`) on each of the five sample sets copied into a fresh git repository; count planted found and near misses reported per rule as in the `five-language-e2e` manual run; when the server does not answer, ask the user to start it in LM Studio
- [x] 2.2 When an L01 or C01 near miss is still reported or a planted L01 or C01 piece is missed, edit the L01 or C01 prompt and run again; at most 3 rounds in all
- [x] 2.3 Write `manual-run.md`: date, model, binary, the count table per language, L01 and C01 rows before and after, and what remains
- [x] 2.4 Commit the group

## 3. Reason first

Files: `smartsa/smartsa/components/rule-checker/src/core/application/prompt_builder.rs`, `prompt_builder_test.rs`, `smartsa/smartsa/components/config-loader/rules/prompt_template.txt`, the config-loader test of the built-in template, tests that hold a sample answer, `docs/smartsa-spec.md`
Needs: 2

- [x] 3.1 Red: in `prompt_builder_test.rs`, the violation example's sample answer is `{"reason": …, "violation": true, "line": …, "quote": …}` (reason first); the allowed example's stays `{"violation": false}`; run it, it fails
- [x] 3.2 Green: `sample_answer` writes the reason first; update every other test that holds the old order of a sample answer
- [x] 3.3 Red: a config-loader unit test reads the built-in template and finds the answer line `{"reason": "...", "violation": true|false, "line": number, "quote": "..."}` and a requirement that the reason is written first; run it, it fails
- [x] 3.4 Green: `prompt_template.txt` shows that answer line, its `reason` requirement says "write it first: one or two short sentences checking the code against the rule; then set violation from it", and its no-violation line stays `{"violation": false}`
- [x] 3.5 `docs/smartsa-spec.md` § 4: the answer format shows `{"reason": "...", "violation": true, "line": 42, "quote": "..."}`
- [x] 3.6 Commit the group

## 4. Reasoning model settings

Files: `docs/smartsa.example.yaml`, `AGENTS.md`, `CLAUDE.md`, `docs/smartsa-spec.md`, `docs/rule-catalog.md`
Needs: 3

- [x] 4.1 `docs/smartsa.example.yaml`: `llm_timeout_seconds: 180`, with a comment that a reasoning model needs about a minute per call
- [x] 4.2 `AGENTS.md` and `CLAUDE.md` § Local LLM for manual runs: the manual-run model is `qwen3-30b-a3b-thinking-2507-mlx` (Qwen3-30B-A3B-Thinking-2507, MLX 4-bit, loaded with a context of at least 16384; about 68 s per call; its reasoning comes apart from the answer content); `qwen2.5-coder-14b-instruct-mlx` stays for comparison; the run line uses the new id and `SMARTSA_LLM_TIMEOUT_SECONDS=180`
- [x] 4.3 `docs/smartsa.example.yaml`: `model: qwen3:30b-a3b-thinking-2507-q4_K_M`, with a comment that a 7–14B model is faster but misses more; `docs/smartsa-spec.md` § 1 (line 17) and level A in `docs/rule-catalog.md` (line 26): "a local reasoning model of about 30B parameters (3B active)"; the `CLAUDE.md`/`AGENTS.md` § Release version line says the current version
- [x] 4.4 Commit the group

## 5. Manual run with the reasoning model

Files: `openspec/changes/start-rules-near-miss-precision/manual-run.md`
Needs: 3, 4

- [x] 5.1 Build the binary; run smartsa with the example settings file (all thirteen start rules, `llm_timeout_seconds: 180`), `SMARTSA_MODEL=qwen3-30b-a3b-thinking-2507-mlx`, `--all --no-cache`, on the Java sample set copied into a fresh git repository; count planted found, near misses reported, other findings and unchecked pairs per rule; when the model is not loaded, ask the user to load it in LM Studio
- [x] 5.2 Add to `manual-run.md`: the strategy comparison table of `design.md`, the counts of 5.1 with the date, model, binary and time, and the same Java run on `qwen3-30b-a3b-instruct-2507-mlx` (no reasoning) for comparison
- [x] 5.3 Commit the group

## 6. Reason first in the change and pair templates

Files: `smartsa/smartsa/components/config-loader/rules/change_prompt_template.txt`, `pair_prompt_template.txt`, `defaults_layer_test.rs`
Needs: 3

- [x] 6.1 Red: `defaults_layer_test.rs` checks that the built-in change and pair templates show the reason first in the answer line and carry the "write it first" requirement; run them, they fail
- [x] 6.2 Green: both templates show `reason` first (the pair one keeps `piece`) and carry the requirement of `prompt_template.txt`
- [x] 6.3 Commit the group

## 7. Release

Files: `smartsa/smartsa/Cargo.toml`, `smartsa/smartsa/Cargo.lock`
Needs: 5, 6

- [ ] 7.1 Bump `[workspace.package] version` to the next MINOR above `origin/main` (0.14.0: `main` is at 0.13.0), and the proposal's target version with it
- [ ] 7.2 Commit the group

## Manual checks

None: the manual run with the real model is task group 5, done by the agent.
