## 1. Harness and the Java samples

Files: `smartsa/e2e/tests/steps/stub_llm.rs`, `smartsa/e2e/tests/steps/start_rules.rs` (new), `smartsa/e2e/tests/steps/mod.rs`, `smartsa/e2e/tests/steps/world.rs`, `smartsa/e2e/tests/features/start_rules.feature` (new), `smartsa/e2e/tests/fixtures/start-rules/java/` (new), `docs/smartsa.example.yaml`
Needs: none

- [x] 1.1 Stub: an answer keyed by several prompt substrings that must all match (design D3)
- [x] 1.2 Red: `start_rules.feature` with both Scenario Outlines and the `java` Examples row; steps that copy the language folder, add `docs/smartsa.example.yaml` as `smartsa.yaml`, commit, run `--all --no-cache`, read `expected.tsv` and assert the report and the stub log (D4, D5); run `just e2e "Each language's samples"` — fails: no Java samples
- [x] 1.3 Green: Java samples — one planted piece and one near miss per start rule, with `expected.tsv`; fix the Java/TypeScript language sets of `docs/smartsa.example.yaml` where a sample of its own is not selected
- [x] 1.4 Commit the group

## 2. Go samples

Files: `smartsa/e2e/tests/features/start_rules.feature`, `smartsa/e2e/tests/fixtures/start-rules/go/` (new), `docs/smartsa.example.yaml`
Needs: 1

- [x] 2.1 Red: add the `go` Examples row to both outlines; it fails: no Go samples
- [x] 2.2 Green: Go samples with `expected.tsv`; fix the Go language sets where needed
- [x] 2.3 Commit the group

## 3. Rust samples

Files: `smartsa/e2e/tests/features/start_rules.feature`, `smartsa/e2e/tests/fixtures/start-rules/rust/` (new), `docs/smartsa.example.yaml`
Needs: 2

- [x] 3.1 Red: add the `rust` Examples row to both outlines; it fails: no Rust samples
- [x] 3.2 Green: Rust samples with `expected.tsv`; fix the Rust language sets where needed
- [x] 3.3 Commit the group

## 4. Python samples

Files: `smartsa/e2e/tests/features/start_rules.feature`, `smartsa/e2e/tests/fixtures/start-rules/python/` (new), `docs/smartsa.example.yaml`
Needs: 3

- [ ] 4.1 Red: add the `python` Examples row to both outlines; it fails: no Python samples
- [ ] 4.2 Green: Python samples with `expected.tsv`; fix the Python language sets where needed
- [ ] 4.3 Commit the group

## 5. TypeScript samples

Files: `smartsa/e2e/tests/features/start_rules.feature`, `smartsa/e2e/tests/fixtures/start-rules/typescript/` (new), `docs/smartsa.example.yaml`
Needs: 4

- [ ] 5.1 Red: add the `typescript` Examples row to both outlines; it fails: no TypeScript samples
- [ ] 5.2 Green: TypeScript samples with `expected.tsv`; fix the TypeScript language sets where needed
- [ ] 5.3 Commit the group

## 6. Manual run and release

Files: `openspec/changes/five-language-e2e/manual-run.md` (new), `smartsa/smartsa/Cargo.toml`, `smartsa/smartsa/Cargo.lock`
Needs: 5

- [ ] 6.1 Manual run with the real local model on each language folder (design D7); write the per-language counts into `manual-run.md`
- [ ] 6.2 Bump `[workspace.package] version` in `smartsa/smartsa/Cargo.toml` to 0.4.1
- [ ] 6.3 Commit the group
