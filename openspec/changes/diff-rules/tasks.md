## 1. Rule field and change template in the settings

Files: `smartsa/smartsa/components/config-loader/`, every rule fixture (`components/*/tests/fixtures/rules/`, `smartsa/e2e/tests/fixtures/rules/`, rule bodies in test steps)
Needs: none

- [x] 1.1 Red: component scenario "A rule file with no needs-message field fails" in `config-loader/tests/features/component/settings.feature`; run it and see it fail
- [x] 1.2 Green: add the required field `needs_message` to the rule DTO, `Rule`, the rule view and `print`; add `needs_message: false` to the thirteen built-in rule files (code and config) and every rule fixture; the scenario passes
- [x] 1.3 Red: component scenario "The settings file replaces the change prompt template"; run it and see it fail
- [x] 1.4 Green: top-level key `change_prompt_template` with the built-in default `rules/change_prompt_template.txt` (the mock's layout), in the defaults layer, `Config`, the merged view and `print`; the scenario passes
- [x] 1.5 Commit the group (`kit ship`)

## 2. Old text and commit messages in the diff reader

Files: `smartsa/smartsa/components/diff-reader/`
Needs: none

- [x] 2.1 Red: unit tests in `unified_diff_test.rs` for the old path of a renamed file and the hunks' old-side lines; and in a new `old_text_test.rs` for rebuilding the old text from the checked text and the hunks (one hunk, two hunks, a pure addition, a pure removal); run them and see them fail
- [x] 2.2 Green: `FileDiff` keeps the old path and the hunks; a domain function rebuilds the old text; the unit tests pass
- [x] 2.3 Red: slice scenario "A ready diff gives the code before it" in `diff-reader/tests/features/slice/code_pieces.feature` (the changed file's old text holds the removed line); run it and see it fail
- [x] 2.4 Green: `ReadChanges` fills `before_text` for a ready diff; `ChangedFile` and `ChangedFileView` gain `before_text` and `message`; the scenario passes
- [x] 2.5 Red: adapter integration tests in `diff-reader/tests/git_diff_source_integration_test.rs`: the old revision per mode (merge base, `from`, `HEAD^`, `HEAD`, the index), no old revision for a root commit, an untracked file with no old text, a renamed file read at its old path, and the messages of the commits that touch a file, oldest first, for the branch, the range and the last commit, none for the working-tree modes; run them and see them fail
- [x] 2.6 Green: `SourceDiff` gains the old revision and the commit range; the git source reads them; `ReadChanges` fills `before_text` and `message` per file; the tests pass
- [x] 2.7 Commit the group (`kit ship`)

## 3. Change pieces in the cutter

Files: `smartsa/smartsa/components/code-cutter/`
Needs: 2

- [x] 3.1 Red: component scenarios "A changed method is a change piece in each language", "A new method is not a change piece" and "Every-file mode makes no change pieces" in `code-cutter/tests/features/component/code_pieces.feature`; unit tests in `cut_pieces_test.rs` for matching methods of one name by order; run them and see them fail
- [x] 3.2 Green: `Scope::Change` (order diff, method, change, class, file); `ChangedFile` gains `before_text` and `message`; `CutPieces` parses the old text, matches outermost methods by name and order, and makes a change piece with the old method's text and first line and the message; the scenarios and unit tests pass
- [ ] 3.3 Commit the group (`kit ship`)

## 4. Rules that need a message

Files: `smartsa/smartsa/components/rule-selector/`
Needs: none

- [x] 4.1 Red: slice scenario "A rule that needs a message is not paired without one" in `rule-selector/tests/features/slice/code_pieces.feature`; run it and see it fail
- [x] 4.2 Green: `RuleSpec.needs_message`, the piece's `has_message` and the `change` scope in the selector; the filter skips the pair; the scenario passes
- [x] 4.3 Commit the group (`kit ship`)

## 5. The change prompt in the checker

Files: `smartsa/smartsa/components/rule-checker/`
Needs: none

- [x] 5.1 Red: component scenarios "The change placeholders are filled", "Other pieces keep the shared template" and "A quote from the old code is dropped" in `rule-checker/tests/features/component/rule_check.feature`; run them and see them fail
- [x] 5.2 Green: `CheckRequest.change_template`; `PieceInput` gains the old code, its first line, the message and the change flag; `PromptBuilder` picks the change template for a change piece and fills `{before}`, `{after}` and `{message}`, writing `{before}` with the same function as `{code}`; the quote check stays on the code after; the scenarios pass
- [x] 5.3 Commit the group (`kit ship`)

## 6. Wiring and the modes end to end

Files: `smartsa/smartsa/components/command-line/`, `smartsa/e2e/tests/features/code_pieces.feature`, `smartsa/e2e/tests/steps/`
Needs: 1, 2, 3, 4, 5

- [x] 6.1 Red: E2E scenarios "A new file has no change piece", "The last commit is compared with its parent", "Unstaged changes are compared with the staged text", "The branch gives every message that touches the file" and "Uncommitted changes have no message" in `e2e/tests/features/code_pieces.feature`, with a test change rule from a rule path; run them and see them fail
- [x] 6.2 Green: command-line maps `before_text`, `message`, the `change` scope word, `needs_message` and `change_prompt_template` through its gateways and the dry run; the scenarios pass
- [ ] 6.3 Commit the group (`kit ship`)

## 7. The start rule X01

Files: `smartsa/smartsa/components/config-loader/rules/X01.yaml`, `docs/smartsa.example.yaml`, `docs/modules/`, `docs/design-progress.md`, `openspec/specs/start-rules/spec.md` (Purpose), `smartsa/e2e/tests/fixtures/diff-rules/`, `smartsa/e2e/tests/features/start_rules.feature`, `smartsa/e2e/tests/steps/start_rules.rs`, `docs/smartsa-spec.md`, `docs/rule-catalog.md`
Needs: 6

- [ ] 7.1 Red: E2E scenarios "A contradicting message is reported in each language" (an outline over the five languages) and "X01 does not run with no commit message" in `e2e/tests/features/start_rules.feature`, with samples in `e2e/tests/fixtures/diff-rules/<lang>/` (two methods before and after, a marker in the planted method); run them and see them fail
- [ ] 7.2 Green: built-in `X01.yaml` (scope change, `needs_message: true`, one language set for all five languages with one violation and one allowed example each), embedded with the other built-in rules; `docs/smartsa.example.yaml` turns X01 on; the scenarios pass
- [ ] 7.3 Update `docs/smartsa-spec.md` (§ 2 and § 3 rule fields, scopes and the built-in groups gaining X, § 4 step 4 filters gaining `needs_message`, § 6 no longer postpones diff rules, the "10 start rules" counts), `docs/rule-catalog.md` (X01 built in), `docs/design-progress.md` (start rule count) and the module overviews `docs/modules/{config-loader,diff-reader,code-cutter,rule-selector,rule-checker,command-line}/overview.page.yaml` (`Scope::Change`, `Piece` before and message, `ChangedFile` `before_text` and `message`, `needs_message`/`has_message`, `change_template`); `kit page check` passes on every page file touched
- [ ] 7.4 Commit the group (`kit ship`)

## 8. Release

Files: `smartsa/smartsa/Cargo.toml`
Needs: 1, 2, 3, 4, 5, 6, 7

- [ ] 8.1 Bump `[workspace.package] version` to 0.12.0; `kit version-check diff-rules` passes
- [ ] 8.2 Commit the group (`kit ship`)

## Manual checks

none
