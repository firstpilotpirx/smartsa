## 1. The use case takes untracked and missing whole files

Files: `smartsa/smartsa/components/diff-reader/src/core/` (source_diff.rs, read_changes.rs, read_changes_test.rs), `smartsa/smartsa/components/diff-reader/src/adapters/secondary/` (the `DiffContent` users), `smartsa/smartsa/components/diff-reader/tests/` (steps/world.rs, steps/code_pieces.rs, features/slice/code_pieces.feature)
Needs: none

- [x] 1.1 Red: unit tests in `read_changes_test.rs` — an untracked path of the patch answer becomes a candidate with every line changed and `whole_file: false`; a path ending in `/` is skipped; a whole-file or untracked path with no text is skipped; a patch path with no text still fails
- [x] 1.2 Green: `DiffContent::Patch { text, untracked }` and `DiffContent::WholeFiles`; `ReadChanges` builds the candidates and skips as tested; every adapter and test builds the new shape
- [x] 1.3 Red: slice scenario "An excluded untracked file is not checked" in `features/slice/code_pieces.feature` with its steps (a fake source that answers untracked paths)
- [x] 1.4 Green: make "An excluded untracked file is not checked" pass
- [ ] 1.5 Commit the group

## 2. Git lists untracked files for the uncommitted and every-file modes

Files: `smartsa/smartsa/components/diff-reader/src/adapters/secondary/git/command/git_diff_source.rs`, `smartsa/smartsa/components/diff-reader/tests/git_command_integration_test.rs`
Needs: 1

- [x] 2.1 Red: integration tests "An untracked file is read with the uncommitted changes" and "An ignored untracked file is not checked" (a real repository with `.gitignore`)
- [x] 2.2 Green: `GitDiffSource` runs `git ls-files -z --others --exclude-standard` for `DiffMode::Uncommitted` and puts the paths in `untracked`
- [x] 2.3 Red: integration tests "The unstaged mode does not check an untracked file", "The staged mode does not check an untracked file", "The last-commit mode does not check an untracked file" and "The branch mode does not check an untracked file"
- [x] 2.4 Green: make the four mode tests pass (every other mode gives an empty `untracked`)
- [x] 2.5 Red: integration tests "Every file includes an untracked file" and "Every file skips a file deleted from the working tree"
- [x] 2.6 Green: `--all` runs `git ls-files -z --cached --others --exclude-standard`
- [ ] 2.7 Commit the group

## 3. E2E: the binary checks untracked files

Files: `smartsa/e2e/tests/features/code_pieces.feature`, `smartsa/e2e/tests/steps/`, `docs/architecture/cli-io.page.yaml`
Needs: 2

- [ ] 3.1 Red: E2E scenarios "An untracked file is checked with the uncommitted changes", "Every line of an untracked file is changed" and "Every file includes an untracked file" with their steps
- [ ] 3.2 Green: make the three E2E scenarios pass against the built binary
- [ ] 3.3 Say in `docs/architecture/cli-io.page.yaml` that `--uncommitted` and `--all` include untracked files git does not ignore
- [ ] 3.4 Commit the group

## 4. Release

Files: `smartsa/smartsa/Cargo.toml`, `CLAUDE.md`
Needs: 1, 2, 3

- [ ] 4.1 Bump `[workspace.package] version` in `smartsa/smartsa/Cargo.toml` to 0.7.0 and the version line of `CLAUDE.md` § Release to 0.7.0
- [ ] 4.2 Commit the group
