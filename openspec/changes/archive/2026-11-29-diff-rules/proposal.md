## Why

Some bugs show only in the change itself: the code before and after, and the commit message. Diff rules (group X of `docs/rule-catalog.md`) were postponed in `docs/smartsa-spec.md` § 6, because they need a second prompt template with "before", "after" and the commit message. Today the `diff` scope only gives the changed lines, with no old code and no message.

## What Changes

- A new rule scope `change`, beside the four scopes: one piece per changed outermost method that has a version before the change. The piece's code is the method after the change; it also carries the method before the change and, when there is one, the commit message. The `diff` scope stays as it is.
- The code before the change comes from git in the git modes: the merge base for the branch, the first ref for a range, the parent of the last commit, the last commit for uncommitted and staged changes, the index for unstaged changes. For a ready diff (a file or standard input) it is rebuilt from the diff itself.
- The method before is found by name in the old file. A new method, a method in a new or untracked file and a renamed method get no `change` piece, so a change rule does not run on them. The every-file mode makes no `change` pieces.
- The commit message is every message of the mode's commits that touch the piece's file, oldest first: the branch since its base, the range, the last commit. The working-tree modes and a ready diff have none.
- A new rule field `needs_message`: a rule with it set is paired only with a piece that has a commit message. Every rule file now holds this field.
- A second prompt template, built in and replaceable in the settings file as `change_prompt_template`, with the placeholders `{before}`, `{after}` and `{message}` beside the shared ones. The quote and line of an answer come from the code after the change.
- A start rule X01 "The commit message does not match the change", built in, with a language set for all five languages; the example settings file turns it on.
- **BREAKING** for rule files: a rule file with no `needs_message` field fails the run, like any missing field.

Current stage: PoC. Target stage: PoC.
Scope: the `change` scope, its before code and commit message, the `needs_message` field, the change prompt template, the start rule X01.
Acceptance bar: in each of the five languages a commit whose message contradicts its code change is reported by X01; X01 does not run on a new method or with no commit message; a ready diff gets its before code; the tests prove each case.
Out of scope: rules on two files at once; several findings per piece; rules on a whole commit (X02, X13); a quote from the code before the change.
Interface: CLI.

## Capabilities

### New Capabilities

### Modified Capabilities

- `code-pieces`: the `change` scope, its before code and commit message per mode, the `needs_message` filter.
- `rule-check`: the change prompt template and its placeholders.
- `settings`: the `needs_message` rule field and the built-in `change_prompt_template`.
- `start-rules`: the start rule X01.

## Impact

- `components/diff-reader` (before text and commit messages per mode, old lines of a ready diff), `components/code-cutter` (`change` pieces), `components/config-loader` (rule field, template, built-in X01), `components/rule-selector` (`needs_message`), `components/rule-checker` (change prompt, cache key), `components/command-line` (wiring, dry run).
- Every rule file and rule fixture gains `needs_message: false`; `docs/smartsa.example.yaml` turns X01 on; E2E samples for X01 in five languages.

## Release

SemVer: MINOR — a new rule scope and a new start rule.
Target version: 0.12.0.
