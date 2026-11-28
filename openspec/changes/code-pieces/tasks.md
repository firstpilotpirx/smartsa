## 1. Rule selector crate

Files: smartsa/smartsa/components/rule-selector/, smartsa/smartsa/Cargo.toml
Needs: none

- [ ] 1.1 Scaffold the crate `components/rule-selector` (core/, adapters/primary/select/gateway/, `rule_selector_config.rs`, `arch_test.rs` with the shared core-purity check, `slice_features.rs` cucumber target); pin `regex` and `globset` exactly in the workspace; verify `just test arch` passes
- [ ] 1.2 Red: unit tests for `LineLimit::holds`, `CompiledSet` matching (paths, name, body, skip) and `CompiledRule::applies` (enabled, scope, language); verify they fail with `just test rule_selector`
- [ ] 1.3 Green: implement the domain filters; verify the unit tests pass
- [ ] 1.4 Red: slice scenarios "A disabled rule is not paired", "A rule of another language set is not paired", "A rule outside its paths is not paired", "A piece outside the size limit is not paired", "The name regex picks the method", "The body regex picks the method" in `tests/features/slice/code_pieces.feature`; verify they fail with `just features "is not paired"` and `just features "regex picks"`
- [ ] 1.5 Green: implement `SelectRules` and `SelectGateway::{new, select}`; verify the six scenarios pass
- [ ] 1.6 Red: slice scenarios "Only the named rule runs" and "A skipped rule does not run"; verify they fail
- [ ] 1.7 Green: apply the only and skip lists in `SelectRules`; verify both pass
- [ ] 1.8 Red: slice scenario "A bad regex fails" (the gateway returns an error naming N01 and `rules.N01.language_sets[0].name_regex`), plus a unit test for a bad glob; verify they fail
- [ ] 1.9 Green: compile patterns once in `SelectGateway::new` and map failures to `SelectError`; verify they pass
- [ ] 1.10 Commit the group (`kit ship`)

## 2. Code cutter crate

Files: smartsa/smartsa/components/code-cutter/, smartsa/smartsa/Cargo.toml
Needs: 1

- [ ] 2.1 Scaffold the crate `components/code-cutter` (core/, adapters/primary/cut/gateway/, adapters/secondary/parser/tree_sitter/, `code_cutter_config.rs`, `arch_test.rs`, `component_features.rs`); pin `tree-sitter` and the five grammar crates to versions that build together; verify `just test arch` passes
- [ ] 2.2 Red: unit tests for `Language::from_path` (the extensions of the spec, unknown ones) and piece picking in `CutPieces` (outermost method and class, file piece, runs of changed lines, whole-file without diff pieces) over a mocked `UnitParser`; verify they fail
- [ ] 2.3 Green: implement `Language`, `Scope`, `CodeUnit`, `Piece` and `CutPieces`; verify the unit tests pass
- [ ] 2.4 Red: `tests/tree_sitter_integration_test.rs` — one invented fixture per language holding every node kind of the design table, a nested function and comments, annotations, attributes or decorators above units; assert each unit's kind, name, start and end line; verify it fails
- [ ] 2.5 Green: implement `TreeSitterParser` per language with the start-line rule; verify the test passes
- [ ] 2.6 Red: component scenarios "A file of another language is dropped", "A changed method is cut whole in each language", "A changed class and file are pieces", "Adjacent changed lines make one diff piece", "A nested function belongs to its method", "An annotation starts the piece", "Every-file mode makes no diff pieces" in `tests/features/component/code_pieces.feature`; verify they fail with `just features`
- [ ] 2.7 Green: implement `CutGateway::cut` and its view types; verify the seven scenarios pass
- [ ] 2.8 Update `docs/modules/code-cutter/overview.page.yaml` (no `SourceReader`; the cutter gets text with each file) and run `kit page check` on it
- [ ] 2.9 Commit the group (`kit ship`)

## 3. Diff reader crate

Files: smartsa/smartsa/components/diff-reader/, smartsa/smartsa/Cargo.toml
Needs: 2

- [ ] 3.1 Scaffold the crate `components/diff-reader` (core/, adapters/primary/diff/gateway/, adapters/secondary/git/command/, adapters/secondary/patch/file/, `diff_reader_config.rs`, `arch_test.rs`, `slice_features.rs`); verify `just test arch` passes
- [ ] 3.2 Red: unit tests for `UnifiedDiff::parse` — added and changed lines, `+c,0` removal marks line c (line 1 when c is 0), renames, deleted files, binary files, several files; verify they fail
- [ ] 3.3 Green: implement the parser and `LineRange`; verify the unit tests pass
- [ ] 3.4 Red: slice scenarios "An excluded file is dropped" and "A deleted file is dropped" over fake `DiffSource` and `TextSource`; verify they fail
- [ ] 3.5 Green: implement `ReadChanges` (exclude globs compiled once, deleted and binary files dropped, text attached) and `DiffGateway::read`; verify both pass
- [ ] 3.6 Red: `tests/git_command_integration_test.rs` — a temp repository per mode (branch against base, range, uncommitted, staged, unstaged, last commit incl. a root commit, every file) asserting files, changed lines and the revision's text; plus not a repository and an unknown ref; verify it fails
- [ ] 3.7 Green: implement `GitDiffSource` and `GitTextSource` per the design's mode table, with ref checks and errors with hints; verify the test passes
- [ ] 3.8 Red: `tests/patch_file_integration_test.rs` — a diff file and stdin text over a temp folder that is not a git repository (paths from the current folder, no git call), and a diff naming a missing file; verify it fails
- [ ] 3.9 Green: implement `PatchDiffSource`; verify the test passes
- [ ] 3.10 Update `docs/modules/diff-reader/overview.page.yaml` (the reader returns file text and picks the revision) and the "reads file text" link of `docs/architecture/smartsa-cli.page.yaml`; run `kit page check` on both
- [ ] 3.11 Commit the group (`kit ship`)

## 4. Settings view for the dry run

Files: smartsa/smartsa/components/config-loader/src/adapters/primary/settings/gateway/
Needs: none

- [ ] 4.1 Red: gateway integration tests for `MergedSettings::exclude_paths()`, `lines()` and `rules()` (each rule's id, name, enabled, scope, lines, votes and language sets) over the example settings file; verify they fail
- [ ] 4.2 Green: add the methods and the public `RuleView` / `LanguageSetView` types, re-exported from `config_loader`; verify the tests pass
- [ ] 4.3 Commit the group (`kit ship`)

## 5. Dry run in the command line

Files: smartsa/smartsa/components/command-line/, smartsa/smartsa/apps/smartsa/src/main.rs
Needs: 1, 2, 3, 4

- [ ] 5.1 Red: unit tests for `DryRunListing` (order: path, first line, scope order diff-method-class-file, rule order; counts with votes; a one-line piece shows one number) and for `RunCheck` with `dry_run` over mocked `ChangedCode`, `CodeCutting` and `RuleSelection` ports (mode from the command, else the base; errors become a failed run); verify they fail
- [ ] 5.2 Green: implement the domain types, the ports and the dry run in `RunCheck`; verify the unit tests pass
- [ ] 5.3 Red: `tests/{diff,cut,select}_gateway_integration_test.rs` — each secondary gateway adapter against the real component gateway; verify they fail
- [ ] 5.4 Green: implement the three secondary gateway adapters and their mappers; extend `SettingsView` with exclude paths, lines and rules; verify the tests pass
- [ ] 5.5 Red: slice scenarios "The pairs and the call count are listed" and "Nothing changed" in `tests/features/slice/code_pieces.feature` with `cli_slice` and fake gateways; verify they fail
- [ ] 5.6 Green: implement `dry_run_output.rs` (the agreed mock's layout) and read stdin in the stdin mode; verify both pass
- [ ] 5.7 Red: slice scenarios "Piped dry run output has no colour" and "Dry run colour can be forced"; verify they fail
- [ ] 5.8 Green: add `stdout_is_terminal` to `CliIo`, apply the colour policy to stdout and the mock's colours; verify both pass
- [ ] 5.9 Wire the three component configs into `apps/smartsa/src/main.rs`; verify `cargo build` of the app passes
- [ ] 5.10 Commit the group (`kit ship`)

## 6. End-to-end

Files: smartsa/e2e/
Needs: 5

- [ ] 6.1 Red: E2E steps that build a temp git repository (`git init`, invented files in the five languages, commits, staged and unstaged edits) and `smartsa/e2e/tests/features/code_pieces.feature` with the E2E scenarios of the design's level table; verify they fail with `just e2e`
- [ ] 6.2 Green: fix what the E2E scenarios find until all pass with `just e2e`
- [ ] 6.3 Commit the group (`kit ship`)

## 7. Release

Files: smartsa/smartsa/Cargo.toml, AGENTS.md, smartsa/smartsa/components/command-line/tests/, smartsa/e2e/tests/
Needs: 1, 2, 3, 4, 5, 6

- [ ] 7.1 Red: change the "Version is printed" scenario in the command-line slice and E2E features to "the version of the release" with steps that read the version from `smartsa/smartsa/Cargo.toml`; verify they pass on 0.1.0 and fail on a wrong expected value
- [ ] 7.2 Bump `[workspace.package] version` in `smartsa/smartsa/Cargo.toml` to 0.2.0 (0.3.0 when `text-report` merged first) and the version line of `AGENTS.md` § Release; verify `kit version-check code-pieces` passes
- [ ] 7.3 Commit the group (`kit ship`)

## Manual checks

- none
