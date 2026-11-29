## Why

A new file that is not yet added to git is never checked: the modes read `git diff`, and `git diff` does not show untracked files (non-goal of the archived `code-pieces` change). A developer who runs smartsa before `git add` gets no findings on the newest code, which is the code most worth checking.

## What Changes

- `--uncommitted` also checks untracked files; every line of such a file counts as changed, so it gets method, class, file and diff pieces like any changed file.
- `--all` also checks untracked files: it checks every file of the working tree that git does not ignore.
- Files ignored by `.gitignore` (and the other git exclude files) and by `exclude_paths` stay unchecked.
- `--unstaged` keeps the git meaning: only the unstaged edits of tracked files, no untracked files.
- `--staged`, `--last-commit`, `--range` and the default mode (the branch against `settings.base`) do not see untracked files: they compare commits or the index.
- `--dry-run` lists untracked files like any other changed file.

Current stage: PoC. Target stage: PoC.
Scope: untracked files in `--uncommitted` and `--all`.
Acceptance bar: a new untracked file with a planted change is listed by `--uncommitted` and `--all`; an ignored one and an excluded one are not; `--unstaged`, `--staged`, `--last-commit` and the default mode do not list it; the tests prove each case.
Out of scope: other modes; changes to rules; a size limit for large untracked files (`.gitignore` and `exclude_paths` cover generated files).
Interface: none — no new flag and no new output; the existing modes read more files.

## Capabilities

### Modified Capabilities

- `code-pieces`: the uncommitted mode and the every-file mode include untracked files, all their lines changed.

## Impact

- `components/diff-reader`: the git adapter lists untracked files with `git ls-files --others --exclude-standard`; the use case adds them with all lines changed; its unit, integration and slice tests.
- `smartsa/e2e`: the `code_pieces.feature` scenarios for untracked files.

## Release

SemVer: MINOR — new files are checked.
Target version: 0.7.0.
