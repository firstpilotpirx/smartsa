## Why

Some bugs show only in the change itself: the code before and after, and the commit message. Diff rules (`scope: diff` with before and after, group X of the catalog) were postponed in `docs/smartsa-spec.md` § 6, because they need a second prompt template with "before", "after" and the commit message. Today the `diff` scope only gives the changed lines inside a method.

## What Changes

- A new rule scope for diff rules: the model gets the code before the change, the code after it and, when there is one, the commit message.
- A second prompt template for diff rules, with its own placeholders for before, after and the message.
- The commit message comes from git for the commit modes (`--last-commit`, `--range`, the branch against its base); the working-tree modes and `--diff-file` have none.
- At least one start diff rule in the example rules, with a language set for all five languages.
- Diff rules work with the rule files and ids of the `rule-sets` change.

Current stage: PoC. Target stage: PoC.
Scope: the diff rule scope, its prompt template, before/after code and the commit message, one or more start diff rules.
Acceptance bar: a planted change whose message contradicts the code is reported by a diff rule in each of the five languages; a diff rule does not run where it has no before code; the tests prove each case.
Out of scope: rules on two files at once; several findings per piece.
Interface: CLI.

## Capabilities

### Modified Capabilities

- `code-pieces`: a piece of the diff scope carries before code, after code and the commit message.
- `rule-check`: the diff prompt template and its placeholders.
- `start-rules`: the start diff rules.

## Impact

- `components/diff-reader`, `components/code-cutter`, `components/rule-checker`, the example rules, E2E samples.

## Open points

- The unit of before and after: the whole changed method, or only the changed lines with some context. Proposed: the whole method, before and after.
- Several commits in `--range` or a branch: one message per commit or all messages joined. Proposed: all messages of the commits that touch the piece.
- Which start diff rules. Proposed: chosen at design from group X of `docs/rule-catalog.md`.
- A new or a deleted method (no before or no after). Proposed: the rule does not run.

## Release

SemVer: MINOR — a new rule scope.
Target version: 0.8.0.
