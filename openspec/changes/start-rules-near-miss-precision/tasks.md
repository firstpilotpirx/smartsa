## 1. Sharper L01 and C01 prompts

Files: `docs/smartsa.example.yaml`
Needs: none

- [x] 1.1 L01: rewrite `prompt.question` to restate the message as a requirement first and check that the condition is true exactly when it is broken; add `not_violation` items for negative requirements ("must not exceed", "cannot be empty") whose guard checks the opposite
- [x] 1.2 L01: add a second `ok` example with a "must not exceed" message and its correct guard to each language set (java/typescript/python, go, rust); no name or code from `smartsa/e2e/tests/fixtures/start-rules/`
- [x] 1.3 C01: rewrite `prompt.question` to pair each argument with the parameter at its position and report only when an argument clearly means a different parameter of the same signature; add `not_violation` items for an argument whose name differs from the parameter but fits its meaning, and for a call where only one argument's name can be matched
- [x] 1.4 C01: add a second `ok` example with a correctly ordered call whose argument names differ from the parameter names to each language set; no name or code from `smartsa/e2e/tests/fixtures/start-rules/`
- [x] 1.5 Run `just e2e "start rules"` (the start-rules E2E scenarios) and the config-loader tests that read the example file; both pass
- [ ] 1.6 Commit the group

## 2. Manual run with the real model

Files: `openspec/changes/start-rules-near-miss-precision/manual-run.md`, `docs/smartsa.example.yaml`
Needs: 1

- [ ] 2.1 Run the baseline first (the example file from `origin/main`), then the new one: run smartsa with the real local model (`SMARTSA_LLM_URL=http://127.0.0.1:1234/v1 SMARTSA_MODEL=qwen2.5-coder-14b-instruct-mlx`, `--all --no-cache`, the example file as `smartsa.yaml`) on each of the five sample sets copied into a fresh git repository; count planted found and near misses reported per rule as in the `five-language-e2e` manual run; when the server does not answer, ask the user to start it in LM Studio
- [ ] 2.2 When an L01 or C01 near miss is still reported or a planted L01 or C01 piece is missed, edit the L01 or C01 prompt and run again; at most 3 rounds in all
- [ ] 2.3 Write `manual-run.md`: date, model, binary, the count table per language, L01 and C01 rows before and after, and what remains
- [ ] 2.4 Commit the group

## 3. Release

Files: `smartsa/smartsa/Cargo.toml`, `smartsa/smartsa/Cargo.lock`
Needs: 2

- [ ] 3.1 Bump `[workspace.package] version` to 0.4.2
- [ ] 3.2 Commit the group

## Manual checks

None: the manual run with the real model is task group 2, done by the agent.
