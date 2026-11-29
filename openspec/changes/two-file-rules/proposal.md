## Why

Some bugs need two pieces of code at once: a test and the method it tests, the second half of a paired operation (open and close, encode and decode), two config profiles. They were postponed in `docs/smartsa-spec.md` § 6: they do not fit the one-piece format. The pair must be found by an algorithm, never by the LLM.

## What Changes

- A new rule kind that gets two pieces: the main piece and its pair.
- The pair is found by an algorithm: by file and name conventions per language (for example `FooTest` and `Foo`, `foo_test.go` and `foo.go`, `test_foo.py` and `foo.py`, `foo.test.ts` and `foo.ts`) and by the tested method's name.
- A second prompt layout with both pieces, each with its path and lines.
- The answer says which of the two pieces the quote is from; the quote check looks in that piece.
- At least one start two-file rule (a test that does not check what its method does).

Current stage: PoC. Target stage: PoC.
Scope: pairing a test with its tested code, the two-piece prompt and answer, one or more start rules.
Acceptance bar: in each of the five languages a test that does not check its method's result is reported with both paths; a test with no pair found is skipped with a note in `--verbose`; the tests prove each case.
Out of scope: pairs other than test and tested code (paired operations, config profiles) unless the design finds them cheap; diff rules.
Interface: CLI.

## Capabilities

### Modified Capabilities

- `code-pieces`: finding the pair of a piece.
- `rule-check`: the two-piece prompt and the answer with the piece of the quote.
- `start-rules`: the start two-file rules.

## Impact

- `components/code-cutter` (pairing), `components/rule-selector`, `components/rule-checker`, the example rules, E2E samples.

## Open points

- The pairing conventions per language and how a project changes them. Proposed: built-in conventions plus a rule field with path patterns.
- Only the tested method, or the whole tested class. Proposed: the method the test calls, found by name.
- The pair is not in the diff: is it read from the working tree? Proposed: yes.
- Paired operations and config profiles in this change or later. Proposed: later.

## Release

SemVer: MINOR — a new rule kind.
Target version: 0.9.0.
