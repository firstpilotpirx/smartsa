# Design

## Context

The diff reader (`components/diff-reader`) gets the changes of a mode from the `DiffSource` port: `GitDiffSource` answers with a unified diff (`DiffContent::Patch`) for the diff modes or a path list whose every line counts (`DiffContent::Tracked`, from `git ls-files -z`) for `--all`. `ReadChanges` turns the answer into candidates, drops excluded paths, reads each text through `TextSource` and drops binary files. `git diff` never names untracked files, so no mode sees them today. See proposal.md for the why and specs/code-pieces/spec.md for the behavior.

## Goals / Non-Goals

**Goals:**
- `--uncommitted` adds every untracked file git does not ignore, every line changed, with method, class, file and diff pieces.
- `--all` lists every file git does not ignore, tracked or untracked.
- A path git lists but the working tree lacks no longer fails `--all`.

**Non-Goals:**
- `--unstaged`, `--staged`, `--last-commit`, `--range`, the branch mode and the ready-diff modes: unchanged.
- A size limit for untracked files.
- Any change outside the diff reader: the command line, the cutter and the selector already take a `ChangedFileView` with explicit changed lines.

## Decisions

### The answer carries the untracked paths beside the patch

`DiffContent::Patch(String)` becomes `DiffContent::Patch { text: String, untracked: Vec<String> }`; `DiffContent::Tracked(Vec<String>)` keeps its shape and is renamed `DiffContent::WholeFiles` (it now holds untracked paths too). Only `GitDiffSource` fills `untracked`, and only for `DiffMode::Uncommitted`; `PatchDiffSource` and every other mode give an empty list.

| Question | Chosen | Why | Rejected |
|---|---|---|---|
| Where untracked paths travel | a field of the patch answer | one port call per mode, as now; the use case stays the one place that builds candidates | a second port method `untracked(cwd)`: the use case would need to know which modes take it, which is git knowledge |
| How git lists them | `git ls-files -z --others --exclude-standard` at the repository root | git applies `.gitignore`, `.git/info/exclude` and the global exclude file itself; paths are root-relative with `/`, like the diff's | walking the folder and parsing `.gitignore` ourselves: a second, wrong copy of git's rules |
| `--all` listing | `git ls-files -z --cached --others --exclude-standard` | the same rule as `--uncommitted`: what git does not ignore | keep tracked only: the open point of the proposal chose yes |
| Changed lines of an untracked file | explicit lines `1..=line count`, `whole_file: false` | the spec gives it diff pieces like any changed file; `whole_file: true` would drop them, as `--all` does | `whole_file: true` |
| Untracked path that is a folder (`sub/`, a nested repository) | skipped by the use case: a path that ends in `/` is no file | `fs::read` on a folder fails the whole run | an error |
| Whole-file or untracked path missing from the working tree | skipped (no pieces), as a deleted file is | `--all` with a file deleted but not staged failed with "missing file" (`ls-files --cached` still names it); the spec drops deleted files | keep the error: a diff candidate missing from its revision still fails, since the diff named it as present |

Exclusion, binary detection and the five-language filter stay where they are: an untracked candidate passes the same `ExcludePaths::matches`, `file_text::decode` and the cutter's extension check.

### Test levels

| Spec scenario | Level | Where |
|---|---|---|
| An untracked file is checked with the uncommitted changes | E2E | `smartsa/e2e/tests/features/code_pieces.feature` |
| Every line of an untracked file is changed | E2E | `smartsa/e2e/tests/features/code_pieces.feature` |
| An ignored untracked file is not checked | adapter integration | `components/diff-reader/tests/git_command_integration_test.rs` (real git applies `.gitignore`) |
| An excluded untracked file is not checked | slice | `components/diff-reader/tests/features/slice/code_pieces.feature` |
| The unstaged mode does not check an untracked file | adapter integration | `git_command_integration_test.rs` |
| The staged mode does not check an untracked file | adapter integration | `git_command_integration_test.rs` |
| The last-commit mode does not check an untracked file | adapter integration | `git_command_integration_test.rs` |
| The branch mode does not check an untracked file | adapter integration | `git_command_integration_test.rs` |
| Every file includes an untracked file | E2E | `smartsa/e2e/tests/features/code_pieces.feature` |
| Every file skips a file deleted from the working tree | adapter integration | `git_command_integration_test.rs` |
| The branch is checked against its base | E2E (existing, unchanged) | `smartsa/e2e/tests/features/code_pieces.feature` |
| Two refs are checked | E2E (existing, unchanged) | `smartsa/e2e/tests/features/code_pieces.feature` |
| Uncommitted changes are checked | E2E (existing, unchanged) | `smartsa/e2e/tests/features/code_pieces.feature` |
| Staged changes are checked alone | E2E (existing, unchanged) | `smartsa/e2e/tests/features/code_pieces.feature` |
| Unstaged changes are checked alone | E2E (existing, unchanged) | `smartsa/e2e/tests/features/code_pieces.feature` |
| The last commit is checked | E2E (existing, unchanged) | `smartsa/e2e/tests/features/code_pieces.feature` |
| A ready diff file is checked | E2E (existing, unchanged) | `smartsa/e2e/tests/features/code_pieces.feature` |
| A diff from standard input is checked | E2E (existing, unchanged) | `smartsa/e2e/tests/features/code_pieces.feature` |
| Every file is checked | E2E (existing, unchanged) | `smartsa/e2e/tests/features/code_pieces.feature` |
| Every-file mode makes no diff pieces | E2E (existing, unchanged) | `smartsa/e2e/tests/features/code_pieces.feature` |

Unit tests in `read_changes_test.rs` cover the use case alone: untracked candidates get every line, a folder path is skipped, a missing whole-file path is skipped, a missing patch path still fails.

### Peers

`diff-rules` (planned) also touches `components/diff-reader` and the `code-pieces` spec: it gives diff pieces the code before the change. An untracked file has no before code; whichever change merges second makes an untracked file's before text empty. No shared function is reworked here beyond the `DiffContent` enum.

## Risks / Trade-offs

- A big generated untracked file not in `.gitignore` is now cut and sent to the model → the user adds it to `.gitignore` or `exclude_paths`; the proposal chose no size limit.
- `--all` now checks scratch files the developer has not added yet → the same answer; this is what "every file git does not ignore" means.
