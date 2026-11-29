## Why

Some bugs need two pieces of code at once: a test and the method it tests, the second half of a paired operation (open and close, encode and decode), two config profiles. They were postponed in `docs/smartsa-spec.md` § 6: they do not fit the one-piece format. The pair must be found by an algorithm, never by the LLM.

## What Changes

- A new rule kind, the two-file rule: the rule field `pair: tested_code` makes the model get two pieces, the test method (the main piece) and the method it tests (its pair).
- The pair file is found by an algorithm, by built-in file name conventions per language: `FooTest.java` → `Foo.java` (also from `src/test/` to `src/main/`), `foo_test.go` → `foo.go`, `test_foo.py` and `foo_test.py` → `foo.py`, `foo.test.ts` and `foo.spec.ts` → `foo.ts`, `foo_test.rs` → `foo.rs`, and a Rust test outside a test file → its own file.
- A project with another layout names its own pair paths in the rule's language set.
- The tested method is the method of the pair file that the test calls; when the test calls several, the one whose name the test name holds.
- A pair file that is not in the diff is read from the working tree.
- A second built-in prompt template with both pieces, each with its path and lines; a settings file may replace it like the first one.
- The answer says which of the two pieces the quote is from; the quote check looks in that piece first, then in the other.
- The report shows both places of a two-file finding; a dry run shows the pair; `--verbose` notes each test whose pair was not found.
- A start two-file rule T17: a test that does not check what its method does, for all five languages.

Current stage: PoC. Target stage: PoC.
Scope: pairing a test with its tested method, the rule field and pair paths, the two-piece prompt and answer, the report, dry run and verbose output of a pair, the start rule T17.
Acceptance bar: in each of the five languages a test that does not check its method's result is reported with both paths; a test with no pair found is skipped with a note in `--verbose`; the tests prove each case.
Out of scope: pairs other than test and tested code (paired operations, config profiles); diff rules.
Interface: CLI.

## Capabilities

### Modified Capabilities

- `code-pieces`: finding the pair of a test piece; the dry run shows it.
- `rule-check`: the two-piece prompt and the answer with the piece of the quote.
- `settings`: the rule field `pair`, the pair paths of a language set and the pair prompt template.
- `report`: a two-file finding shows both places; the verbose note of a skipped test.
- `start-rules`: the start two-file rule T17.

## Impact

- `components/code-cutter` (test pairing), `components/config-loader` (rule fields, built-in rule files, pair template), `components/rule-selector`, `components/rule-checker` (pair prompt, answer, quote check), `components/report-writer`, `components/command-line` (wiring, reading the pair file), `components/diff-reader` (reading a working-tree file).
- `docs/smartsa-spec.md`, `docs/rule-catalog.md` (T17), E2E samples of the five languages.
- Builds on `piece-context`: the numbered code lines and file-line answers apply to both pieces.

## Owner's decisions

- 2026-11-29, the owner approved this scope and design at the design gate: for a two-file rule, one model call gets two pieces. This replaces `docs/smartsa-spec.md` § 2 decision 1 ("One rule and one piece of code per model call") for two-file rules only; one-piece rules keep it.

## Open points

- The pairing conventions per language and how a project changes them. Decided: the built-in conventions above, plus `pair_paths` in a language set.
- Only the tested method, or the whole tested class. Decided: the method the test calls, found by name.
- The pair is not in the diff: is it read from the working tree? Decided: yes.
- Paired operations and config profiles in this change or later. Decided: later.

## Release

SemVer: MINOR — a new rule kind.
Target version: 0.12.0.
