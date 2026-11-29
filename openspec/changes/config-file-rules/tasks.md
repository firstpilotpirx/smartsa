## 1. Config languages and their pieces (code-cutter)

Files: `smartsa/smartsa/components/code-cutter/` (`src/core/domain/language.rs`, `language_test.rs`, `src/adapters/secondary/parser/tree_sitter/tree_sitter_parser.rs` and its tests, `tests/features/component/code_pieces.feature`, `tests/steps/`)
Needs: none

- [x] 1.1 Red: unit tests in `language_test.rs` for every config extension (`.toml`, `.yaml`, `.yml`, `.json`, `.xml`, `.gradle`, `.gradle.kts`, `.sql`, `.dockerfile`), every name rule (`Dockerfile`, `Dockerfile.worker`, `Containerfile`, `go.mod`), the ids and `is_config()`; a parser test that a config language yields no units
- [x] 1.2 Green: add the eight config variants to `Language` with `id()` and `is_config()`; `from_path` checks `.gradle.kts`, then the extension, then the name; `grammar` returns `None` for a config language and `units` returns no units
- [x] 1.3 Red: component test for "A config file is read by its extension"
- [x] 1.4 Green: make "A config file is read by its extension" pass
- [x] 1.5 Red: component test for "A config file is read by its name"
- [x] 1.6 Green: make "A config file is read by its name" pass
- [x] 1.7 Red: component test for "A file with no known extension or name is dropped"
- [x] 1.8 Green: make "A file with no known extension or name is dropped" pass
- [x] 1.9 Red: component test for "A changed config file gives a file piece and a diff piece"
- [x] 1.10 Green: make "A changed config file gives a file piece and a diff piece" pass
- [x] 1.11 Update the language-id doc comments in code-cutter, rule-selector and command-line that list only the five code ids
- [x] 1.12 Commit the group

## 2. Rule pairing of config pieces (rule-selector)

Files: `smartsa/smartsa/components/rule-selector/` (`tests/features/component/`, `tests/steps/`)
Needs: 1

- [x] 2.1 Red: component test for "A rule of a code language does not reach a config file"
- [x] 2.2 Green: make "A rule of a code language does not reach a config file" pass
- [x] 2.3 Red: component test for "A config file over the size limit is not paired"
- [x] 2.4 Green: make "A config file over the size limit is not paired" pass
- [x] 2.5 Commit the group

## 3. Config start rules K06, K09, K14 (config-loader, example settings, E2E)

Files: `smartsa/smartsa/components/config-loader/rules/` (new `K06.yaml`, `K09.yaml`, `K14.yaml`), `smartsa/smartsa/components/config-loader/src/adapters/secondary/rule_files/built_in/`, `docs/smartsa.example.yaml`, `smartsa/e2e/tests/features/start_rules.feature`, `smartsa/e2e/tests/steps/start_rules.rs`, `smartsa/e2e/tests/fixtures/start-rules/config/`
Needs: 1

- [x] 3.1 Red: E2E scenarios "The config samples are reported", "The config samples reach the model with their rules", "A config rule does not reach code" and "A config start rule runs with no rule path", with the sample config files and their `expected.tsv` (marker text in the piece column) and the steps' `RULES` grown to 13
- [x] 3.2 Green: write `K06.yaml`, `K09.yaml` and `K14.yaml` (scope file, lines 1 to 400, the language sets and paths of design.md, one violation and one ok example per set); add them to `BUILT_IN` after the ten; turn them on in `docs/smartsa.example.yaml`
- [x] 3.3 Keep green the existing E2E scenarios "Each language's samples are reported", "Each language's samples reach the model with their rules" and "A start rule runs with no rule path" with thirteen rules on; reword their feature text to the ten code start rules
- [x] 3.4 Update the built-in rule tests of config-loader for thirteen rules
- [x] 3.5 Commit the group

## 4. Unchanged scenarios stay green

Files: tests that count pieces or files in a repository that holds a config file
Needs: 1, 3

- [x] 4.1 Run the existing code-pieces scenarios "An excluded file is dropped", "A file of another language is dropped", "A deleted file is dropped", "An untracked file is checked with the uncommitted changes", "Every line of an untracked file is changed", "An ignored untracked file is not checked", "An excluded untracked file is not checked", "The unstaged mode does not check an untracked file", "The staged mode does not check an untracked file", "The last-commit mode does not check an untracked file" and "The branch mode does not check an untracked file"; fix every test whose piece or file count now holds the settings file or another config file
- [x] 4.2 Commit the group

## 5. Docs and release

Files: `docs/smartsa-spec.md`, `docs/rule-catalog.md`, `docs/modules/code-cutter/overview.page.yaml`, `smartsa/smartsa/Cargo.toml`
Needs: 1, 2, 3, 4

- [ ] 5.1 `docs/smartsa-spec.md`: config rules are no longer postponed in § 6; the start rules are thirteen; the config languages are listed where the five code languages are; K joins the built-in rule groups (N, D, L, C, U, S, T)
- [ ] 5.2 `docs/rule-catalog.md`: mark K06, K09 and K14 as start rules and widen K06 to every build file; note that K09 leaves out the layer-order sign
- [ ] 5.3 `docs/modules/code-cutter/overview.page.yaml`: the language is found by extension or name; tree-sitter grammars cover the code languages only; the `Language` enum lists the eight config variants
- [ ] 5.4 Bump `[workspace.package] version` in `smartsa/smartsa/Cargo.toml` to 0.10.0
- [ ] 5.5 Commit the group
