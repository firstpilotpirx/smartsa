## Why

A new file that is not yet added to git is never checked: the modes read `git diff`, and `git diff` does not show untracked files (non-goal of the archived `code-pieces` change). A developer who runs smartsa before `git add` gets no findings on the newest code, which is the code most worth checking.

## What Changes

- The modes that look at the working tree (`--uncommitted`, `--unstaged`) also check untracked files; every line of such a file counts as changed.
- Files ignored by `.gitignore` and by `exclude_paths` stay unchecked.
- `--dry-run` lists untracked files like any other changed file.

Current stage: PoC. Target stage: PoC.
Scope: untracked files in the working-tree modes.
Acceptance bar: a new untracked file with a planted violation is reported by `--uncommitted` and `--unstaged`, an ignored one is not, `--staged` and the commit modes do not see it; the tests prove each case.
Out of scope: other modes; changes to rules.
Interface: CLI.

## Capabilities

### Modified Capabilities

- `code-pieces`: the working-tree modes include untracked files, all lines changed.

## Impact

- `components/diff-reader` (git adapter: `git ls-files --others --exclude-standard`), its tests, E2E samples.

## Open points

- Does the default mode (the branch against `settings.base`) also include untracked files? Proposed: no, it compares commits.
- Does `--all` include untracked files? Proposed: yes, all code of the working tree that git does not ignore.
- A large untracked file (a generated one): skip by a size limit or rely on `.gitignore`? Proposed: rely on `.gitignore` and `exclude_paths`.

## Release

SemVer: MINOR — new files are checked.
Target version: 0.7.0.
