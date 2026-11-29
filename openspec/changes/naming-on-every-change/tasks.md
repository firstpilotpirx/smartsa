## 1. Rule field and new scopes in config-loader

Files: `smartsa/smartsa/components/config-loader/` (decoder, validation, `rules/*.yaml`, `RuleView`), `smartsa/smartsa/components/command-line/src/` (settings and select adapters, test support), `smartsa/smartsa/components/command-line/tests/fixtures/rules/`, `smartsa/e2e/tests/fixtures/rules/`, `smartsa/e2e/tests/steps/`
Needs: none

- [x] 1.1 Text: add `report_unchanged_lines: false` to every rule file (built-in rules, test fixtures, E2E rule files)
- [x] 1.2 Red: component scenarios "A rule file with no report-unchanged-lines field fails" and "The new scopes are accepted" in `settings.feature`; keep the other "Rule file format" scenarios green
- [x] 1.3 Green: decode the required `report_unchanged_lines` (bool) with the file and field named on a miss; accept the scopes `class_change` and `package`; `RuleView.report_unchanged_lines`
- [ ] 1.4 Commit the group

## 2. Deleted and renamed files in diff-reader

Files: `smartsa/smartsa/components/diff-reader/`, `smartsa/smartsa/components/command-line/src/` (neutral values for the new fields)
Needs: 1

- [ ] 2.1 Red: unit tests of `ReadChanges`: a deleted code file is returned in the deleted paths and not in the files; a renamed file keeps its old path
- [ ] 2.2 Green: `ChangedFileView.old_path`; `DiffGateway::read` returns `ChangedFiles { files, deleted }`
- [ ] 2.3 Red: adapter integration test of the folder listing under the working-tree root (git mode and ready diff), not recursive
- [ ] 2.4 Green: gateway function to list a folder's files beside `worktree_file`: files git does not ignore in a git mode, the plain folder with a ready diff
- [ ] 2.5 Commit the group

## 3. New pieces in code-cutter

Files: `smartsa/smartsa/components/code-cutter/`, `smartsa/smartsa/components/command-line/src/` (neutral values for the new fields)
Needs: 2

- [ ] 3.1 Red: unit tests of `change_pieces` for "A changed class is a class change piece" (the class gets a `class_change` piece, the method keeps its `change` piece) and "A new class is not a class change piece"
- [ ] 3.2 Green: scope `class_change`; class twin of `change_pieces`, matched by name then order
- [ ] 3.3 Red: unit tests of the short form: declaration line and first line of each direct member with their file lines, for after and before code, per language grammar ("A large class is checked in its short form")
- [ ] 3.4 Green: parser `header_line` and `member_lines` on class units; `Piece.short` on class and class change pieces
- [ ] 3.5 Red: unit test "A class moved to another package is a class piece" (a changed Java package line and a changed Go package clause give class pieces of every outermost class)
- [ ] 3.6 Green: parser gives the package line; `cut_file` counts every outermost class as changed when that line is changed
- [ ] 3.7 Red: unit tests of `package_piece`: "Package names per language", "A package piece has only its package", the text lines (file name line, class declaration lines, outermost function signatures), every line changed, "A config file gives no package piece"
- [ ] 3.8 Green: scope `package`; `CutGateway::package_piece(folder, files) -> Option<PieceView>`
- [ ] 3.9 Commit the group

## 4. Short-form fallback in rule-selector

Files: `smartsa/smartsa/components/rule-selector/`, `smartsa/smartsa/components/command-line/src/` (neutral values for the new fields)
Needs: 3

- [ ] 4.1 Red: unit tests of `CompiledRule::detect`: a class piece over the limit with a short form within it is `Asked` with the short form ("A large class is checked in its short form"); a short form over the limit is `Size` ("A short form over the limit is not paired"); a method piece has no fallback
- [ ] 4.2 Green: `PieceSpec.short_lines: Option<u32>`; `Pair`/`PairView.short`; `select` and `explain` give the same decision; scopes `class_change` and `package` pass through
- [ ] 4.3 Commit the group

## 5. Line map, unchanged lines and the class change prompt in rule-checker

Files: `smartsa/smartsa/components/rule-checker/`, `smartsa/smartsa/components/command-line/src/` (neutral values for the new fields)
Needs: 4

- [ ] 5.1 Red: unit tests of `prompt_builder` and `verify` for "A short form keeps its file lines" (numbers from the line map, finding at the mapped line); keep "File lines and changed marks" green
- [ ] 5.2 Green: `PieceInput.line_numbers` and `before_line_numbers`; `numbered` and `verify` read the map when set
- [ ] 5.3 Red: unit test of `verify` for "A rule that reports unchanged lines keeps the name line"; keep "A finding on an unchanged line is dropped" green
- [ ] 5.4 Green: `CheckRule.report_unchanged_lines`; `verify` skips the changed-line drop when it is true
- [ ] 5.5 Red: unit test of `prompt_builder` for "A class change piece uses the change template" and of `verify` for "A quote from the old class code is dropped" and "A line missing from a short form is its first line"; keep "Other pieces keep the shared template" green
- [ ] 5.6 Green: the change template for any piece with code before the change; a line not in the line map counts as no line
- [ ] 5.7 Commit the group

## 6. Package pieces, short forms and the dry run in a run

Files: `smartsa/smartsa/components/command-line/` (port `WorkingTree` renamed from `PairFiles` and its adapter, package step, mapping to selector and checker, dry run listing and output, slice features and fixtures), `smartsa/e2e/tests/` (features, steps, Java sample fixtures)
Needs: 1, 2, 3, 4, 5

- [ ] 6.1 Red: unit test of the dry run output "A short-form pair is marked" (dim `(short form)` at the line's end) and a package piece listed under its folder path
- [ ] 6.2 Green: `DryRunListing` carries the short flag; the folder path sorts with the file paths
- [ ] 6.3 Red: slice scenarios "A changed class is a class change piece", "A large class is checked in its short form" and "An excluded file is left out of the package piece" (dry run); update the kept piece counts ("The pairs and the call count are listed": 5 pieces)
- [ ] 6.4 Green: rename `PairFiles` to `WorkingTree` with `list`; package step after cutting (changed, added, deleted and both rename sides, grouped by folder and language; excluded paths neither start nor join a package piece); map `short`, `line_numbers` and `report_unchanged_lines` into selection and check items
- [ ] 6.5 Red: E2E scenarios in `code_pieces.feature` on a Java sample: "A changed class gives the package piece of its folder", "A deleted file gives the package piece of its folder", "A rename alone gives the package pieces of both folders", "A class moved to another package is a class piece"; update kept E2E piece counts
- [ ] 6.6 Green: fix what the E2E runs show in the wiring
- [ ] 6.7 Red: E2E scenario in `rule_check.feature`: "A rule that reports unchanged lines keeps the name line" with `only_changed_lines: true`, a stub server quoting the unchanged name line of a Java method
- [ ] 6.8 Green: fix what the E2E run shows
- [ ] 6.9 Commit the group

## 7. Docs and release

Files: `docs/smartsa-spec.md`, `docs/modules/`, `docs/smartsa.example.yaml`, `CLAUDE.md`, `smartsa/smartsa/Cargo.toml`, `smartsa/smartsa/Cargo.lock`, `smartsa/e2e/Cargo.lock`
Needs: 6

- [ ] 7.1 Text: update the docs `design.md` § Recorded decisions names: `docs/smartsa-spec.md` (`{scope}`, `{package}`, `{before}` rows, change template paragraph, rule field table, § 3.1 `only_changed_lines` row, § 3.4 `name_regex` row, the answer-line note, § 4 steps 4 and 7), the L4 pages under `docs/modules/` (code-cutter, command-line, diff-reader, config-loader, rule-checker, rule-selector), `docs/smartsa.example.yaml` comments if they list scopes or rule fields, and the version line of `CLAUDE.md` § Release
- [ ] 7.2 Bump `[workspace.package] version` in `smartsa/smartsa/Cargo.toml` to 0.16.0 and refresh the lock files
- [ ] 7.3 Commit the group
