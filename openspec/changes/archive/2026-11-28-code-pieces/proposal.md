## Why

smartsa checks pieces of code, not whole repositories. Before the LLM is asked, the CLI must know what changed, cut it into pieces and pick the rules that fit each piece, cheaply and without a model.

## What Changes

- The Diff reader (`docs/modules/diff-reader/`): the changed files and line ranges for every mode: the branch against its base (git merge-base), two refs (commits, branches, tags), uncommitted, staged, unstaged, the last commit, a ready unified diff from a file or stdin, every file. Files matching `exclude_paths` are dropped.
- The Code cutter (`docs/modules/code-cutter/`): the language from the file extension (Java, Go, Rust, Python, TypeScript); tree-sitter parses the file; pieces are cut at four scopes: a fragment of changed lines inside a method, a whole method or function, a class, a file. A piece keeps its first line number and its changed lines.
- The Rule selector (`docs/modules/rule-selector/`): for each piece, the rules whose checks all pass: enabled, scope, language set, paths, size in lines, name regex, body regex, skip regex. `--rule` and `--skip-rule` narrow the list. Regexes and globs are compiled once.
- `--dry-run` prints the piece + rule pairs grouped by file and a summary line with the number of pairs, model calls (votes counted), pieces and files, and asks nothing. A run without `--dry-run` stays as it is: it checks the settings and exits 0; the `llm-check` change gives it its effect.

Current stage: PoC. Target stage: PoC.
Scope: diff reading for every mode, code cutting at four scopes for five languages, rule selection, `--dry-run`.
Acceptance bar: on a test git repository with invented code in each of the five languages, `--dry-run` lists the expected pieces and rules for each mode; the tests prove it.
Out of scope: asking the LLM, the cache, the report.
Interface: CLI.

## Capabilities

### New Capabilities

- `code-pieces`: what is checked in each mode, how code is cut and how rules are picked for a piece.

### Modified Capabilities

- `lint-cli`: the version scenario names the version of the release instead of 0.1.0, so a version bump no longer changes the spec.

## Impact

- Three new component crates: `diff-reader`, `code-cutter`, `rule-selector`; the command line runs them for `--dry-run`; tree-sitter grammars for five languages; `git` on the PATH at run time.
- `docs/modules/{diff-reader,code-cutter,rule-selector}/overview.page.yaml` follow the code.

## Open points

- None. The git repository is read through the `git` command (decided at explore; see design.md).

## Owner decisions

- 2026-11-28, design gate: the owner answered "Yes, build it" to "Build this design and the mock?" with the design row "Who reads file text: the diff reader, with the diff — git and revisions stay in one crate (board pages updated); rejected: the cutter reads it itself". This replaces the accepted L4 board of the Code cutter (`SourceReader` port, `GitSourceReader` adapter) and the L3 link "Code cutter → Git repository: reads file text" in `docs/architecture/smartsa-cli.page.yaml`; both pages are updated in this change.
- The diff-file and stdin modes keep the recorded decision "no git needed for the diff" (`docs/architecture/cli-io.page.yaml`).

## Release

SemVer: MINOR — a new feature: smartsa lists what it would check.
Target version: 0.2.0.
