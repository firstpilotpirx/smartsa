## Context

See proposal.md for the why. Today a run goes settings → changed files → pieces (code-cutter) → pairs of a piece and a rule (rule-selector) → check items → one prompt per pair (rule-checker) → report. Every pair holds one piece. This change builds on `piece-context` (now on main): `{code}` lines carry file line numbers, the answer's `line` is a file line, and a piece carries `package`, `class`, `function`, `signature` and `place`.

## Goals / Non-Goals

**Goals:**
- A pair of a two-file rule holds a second piece, found by code only.
- One code path for one-piece and two-file rules up to the prompt; the second piece is optional data, not a second pipeline.

**Non-Goals:**
- Pairs of kinds other than `tested_code`; the field leaves room for them.
- Two findings per pair: one finding per pair stays.
- Cutting the pair file's classes or whole file as the pair: the pair is always one method.

## Decisions

| Question | Chosen | Why | Rejected |
|---|---|---|---|
| Rule file field | rule field `pair: null \| tested_code`; language set field `pair_paths: null \| [pattern, …]`; both required like every rule field; `pair` needs `scope: method`; `pair_paths` as a list needs `pair` | the rule file format names every field; an enum leaves room for paired operations later | a boolean `two_file`; a new scope |
| Who owns the conventions | code-cutter: `Language` gets the test marks and the built-in candidate list; the cut gateway gets `pair_candidates(path, language, patterns) -> Vec<String>` and `tested_piece(test: &PieceView, file: &SourceFile) -> Option<PieceView>` | the cutter already owns languages and units | command-line knowing file names per language |
| Built-in candidates | as the `code-pieces` spec table, in that order; candidates leaving the repository (`..` past the root) are dropped | spec | |
| Pair path patterns | `{dir}` the test file's folder (empty at the root), `{stem}` its name without extension and without the language's test marks, `{ext}` its extension; `.` and `..` segments are folded; a doubled `/` is folded | three placeholders cover a sibling folder, a parallel tree and another extension | regex captures (hard to write in YAML); globs (several matches) |
| Test marks (for `{stem}`) | Java suffix `Test`, `Tests`, `IT`; Go suffix `_test`; Python prefix `test_` or suffix `_test`; TypeScript suffix `.test` or `.spec`; Rust suffix `_test` | the common forms of each ecosystem | |
| Which method is a test (left out as a pair) | Java: the piece text holds `@Test` (or `@ParameterizedTest`) above its header; Go: name starts with `Test`; Python: name starts with `test`; Rust: text holds `#[test]` (or `#[tokio::test]`) above its header; TypeScript: a test callback unit | the same file may hold both (Rust), and a helper test must not be picked | the rule's name regex (couples the cutter to rules) |
| Called names | a scan of the test text for an identifier followed by optional spaces and `(`, with no identifier char before it; a name the test also defines is still a call | no parser call needed; works in all five languages | the tree-sitter call nodes (five query sets for the same result) |
| Pick among called methods | spec: name held by the test name (lowercased, `_` and spaces removed), else longest name, else first in file | the test name usually names its method | the first call (often a setup call) |
| TypeScript test callbacks | the TypeScript grammar's `unit` also takes a `call_expression` whose function is `it` or `test` (also `it.only`, `test.each(...)(...)` left out) and whose last argument is an `arrow_function` or `function_expression`; name = the first argument's string text; kind `Method` | `it(...)` is how TS tests are written; without it a TS test is no piece | `describe` blocks as classes (not needed for the pair) |
| Reading the pair file | command-line asks its changed files first; else a new secondary port `PairFiles::read(cwd, path) -> Option<String>`; its adapter calls a new diff-reader gateway function `worktree_file(cwd, path, git: bool)`: in a git mode the file under `git rev-parse --show-toplevel`; with a ready diff (`--diff-file`, stdin) the file under the run folder, running no git, as the diff-reader page says; a missing or non-UTF-8 file is `None` | diff-reader already owns git and the file system | reading files in command-line core |
| Where pairing runs | command-line, right after rule selection: each pair whose rule has `pair` gets `pair_piece: Option<Piece>` or a `no_pair: NoPair` reason (`NoPairFile`, `NoTestedMethod`); results are memoised per (piece, rule's pair paths) | selection stays pure; the dry run and the check see the same result | inside rule-selector (it has no file access) |
| A pair with no pair piece | kept in the dry run listing with the mark, left out of check items and of the pair and call counts; in verbose mode a note on stderr per such pair: `note: T17 skipped <path>:<line> <name>: no pair file` / `no tested method` | spec | an unchecked count in the summary (it is not a failed call) |
| Dry run line | after the pair's line, an indented line `↳ pair <path>  <range>  <name>`; with no pair, the pair line ends with `  (no pair: no pair file)` (dim with colour) | one look shows what the model will get | a separate section |
| Pair template | built-in `components/config-loader/rules/pair_prompt_template.txt`; settings key `pair_prompt_template` with the same layers, env key and merged-view row as `prompt_template` | same mechanism the user already knows | one template with optional sections (no conditionals in the template language) |
| Pair placeholders | `{pair_path}`, `{pair_lines}`, `{pair_function}`, `{pair_signature}`, `{pair_code}` (numbered like `{code}`, no changed marks when read from the working tree); one pass as today | spec; names mirror piece-context's | `{tested_*}` (ties the template to one pair kind) |
| Template text | two sections `PIECE 1 — THE TEST ({path}, lines {lines})` and `PIECE 2 — THE TESTED METHOD ({pair_path}, lines {pair_lines})`, then the answer format `{"violation": …, "piece": 1\|2, "line": …, "quote": …, "reason": …}` with "line: the file line shown before the quoted line of that piece" | numbers are easy for a small model | piece names in the answer |
| Examples of a two-file rule | one `code` block per example that holds the tested method, a blank line and the test; the sample answer gives no `piece` field | keeps the example format | a second `pair_code` field in examples |
| Answer | `Answer` gains `piece: Option<u32>`; the answer reader takes a number or a numeric string; any other value is `None`, read as 1 | spec | failing the answer on a bad piece |
| Quote check | `verify` tries the named piece, then the other; the found piece gives path, line and column; the changed-line check uses the main piece's changed lines only when the quote is in it; without a required quote the finding goes to the named piece at its line | spec | dropping a quote found in the other piece |
| Finding | rule-checker, command-line and report-writer `Finding` gain `pair: Option<PairPlace>` (`path`, `line`, `name`) = the other piece of the pair | spec: both places | two findings |
| Report line | after the reason line, at the detail indent, `↔ <path>:<line>  <name>`, role `Dim` | short; keeps the three lines of a one-piece finding as they are | repeating the quote of the pair |
| Cache | no change: the key hashes the prompt, which holds both pieces | | |
| Start rule | `T17` "Test does not check its method's result" in `docs/rule-catalog.md` group T (context `M+M · A`); one language set per language with filters that pick tests: Java `body_regex: '@Test'`, Go `name_regex: '^Test'`, Python `name_regex: '^test'`, Rust `body_regex: '#\[(tokio::)?test\]'`, TypeScript `paths: ['**/*.test.ts', '**/*.spec.ts', …]`; two examples each | each language's own test form | one set for all |
| E2E samples | per language a source file, a test file with a planted test (calls the method, asserts nothing about its result) and a near miss (asserts the result), plus a Go test with no source file; the stub server answers the planted test with a quote from the test | acceptance bar | |
| Version | MINOR, 0.13.0, above every version the changes in flight name; `kit version-check` confirms; bump in the last group | | |

### Test level per scenario

| Requirement | Scenario | Level |
|---|---|---|
| The pair file of a test | The pair file is found in each language | E2E (`two_file_rules.feature`, dry run) + unit per language (`pair_candidates`) |
| Pair files of Java and Go tests | A Java test under the test sources finds the main sources | unit (`pair_candidates`) |
| Pair files of Python and TypeScript tests | A Python test in a tests folder finds its parent folder | unit (`pair_candidates`) |
| Pair files of Rust tests | A Rust test in a tests module pairs with its own file | unit (`pair_candidates`, `tested_piece`) |
| The tested method of a test | The called method is the pair | unit (`tested_piece`) |
| The tested method of a test | The test name picks among called methods | unit (`tested_piece`) |
| A test is never the pair | A called test is not the pair | unit (`tested_piece`) |
| A test with no pair is not checked | A test whose source file is missing | slice (command-line dry run) |
| Pair paths of a project | A project's own layout | unit (`pair_candidates`) + slice (dry run with a rule file) |
| The pair file is read from the working tree | A changed test with an unchanged source file | E2E (dry run of the last commit) |
| Dry run shows the pair | The pair line follows the pair | unit (dry run output) |
| A TypeScript test callback is a method piece | Test callbacks are method pieces | unit (TypeScript grammar) |
| Prompt from the template | Both pieces are in the prompt | unit (`prompt_builder`) |
| Prompt from the template | Placeholders are filled | unit (kept) |
| Prompt from the template | Other braces stay | unit (kept) |
| Quote and changed-line check | A made-up quote is dropped | unit (kept) |
| Quote and changed-line check | The quote sets the line and column | unit (kept) |
| Quote and changed-line check | A copied number prefix is stripped | unit (kept) |
| Quote and changed-line check | A finding on an unchanged line is dropped | unit (kept) |
| Dry run output | The pairs and the call count are listed | slice (kept) |
| Dry run output | Nothing changed | slice (kept) |
| The answer names the piece of its quote | A quote from the tested method | unit (`verify`) + unit (answer reader) |
| The answer names the piece of its quote | No piece field | unit (`verify`) |
| Quote and changed-line check | A quote in the other piece is kept | unit (`verify`) |
| Quote and changed-line check | A made-up quote in neither piece is dropped | unit (`verify`) |
| Quote and changed-line check | A quote is not checked when the rule does not require one | unit (kept) |
| The settings file holds settings only | An unknown key fails | component (kept) |
| The settings file holds settings only | A bad value fails | component (kept) |
| The settings file holds settings only | Rules inside the settings file fail | component (kept) |
| The settings file holds settings only | The example file passes the check | E2E (kept) |
| Rule file format | A missing rule field fails, A bad rule value fails, A language in two sets fails | component (kept) |
| Rule file format | A two-file rule of another scope fails | component (`settings.feature`) |
| Rule file format | Pair paths in a one-piece rule fail | component (`settings.feature`) |
| Rule file format | A rule file with no needs-message field fails | component (`settings.feature`), kept from diff-rules |
| Built-in pair prompt template | The built-in pair prompt template is used | component (`settings.feature`) |
| Built-in pair prompt template | The settings file replaces the pair prompt template | component (`settings.feature`) |
| A two-file finding shows its pair | A finding in the test shows the tested method | unit (`layout`) |
| A two-file finding shows its pair | A one-piece finding has no pair line | unit (`layout`, kept tests) |
| A test with no pair is noted in verbose mode | Verbose notes the missing pair | E2E (`two_file_rules.feature`) |
| A test with no pair is noted in verbose mode | No note out of verbose mode | slice (command-line) |
| The start rules are built in | A start rule runs with no rule path | E2E (kept) |
| The start rules are built in | A config start rule runs with no rule path | E2E (kept) |
| The start two-file rule reports in each language | A test that does not check its method is reported in each language | E2E (`start_rules.feature`, one example row per language) |
| The start two-file rule reports in each language | Both tests reach the model with their pair | E2E (`start_rules.feature`, stub server log) |

## Dependencies

- `rule-sets`: rule files and ids come from it (landed).
- `piece-context`: the two-piece prompt and the quote check build on its numbered code lines, file-line answers and piece facts (landed).

## Recorded decisions this change updates

- `docs/smartsa-spec.md` § 2 decision 1 (one piece per call): two-file rules get two pieces; the owner's decision is in the proposal.
- `docs/smartsa-spec.md` § 2 decision 9 and decision 3's count: 15 built-in rules with T17 and X01.
- `docs/smartsa-spec.md` § 2 decision 3 and § 3: the settings file may also hold `pair_prompt_template`; rule files gain `pair` and `pair_paths`.
- `docs/rule-catalog.md` entry condition ("one piece of code"): a rule may also take a piece and its pair; legend gains `M+M` (a method and its pair method).
- Main specs changed as MODIFIED: settings "The settings file holds settings only", rule-check "Prompt from the template" and "Quote and changed-line check" (on piece-context's wording), code-pieces "Dry run output".

## Interface mock

[mock/two-file-rules.page.yaml](mock/two-file-rules.page.yaml) — the report's pair line, the dry run's pair and no-pair lines, the verbose note and the pair prompt.

## Risks / Trade-offs

- [The called-name scan picks a setup call, not the tested method] → the test-name preference first; the dry run shows the pair so a user sees a wrong pick.
- [TypeScript test callbacks become method pieces for every method rule] → method rules for TypeScript now also see tests; the start rules' name regexes do not match test titles, so their pairs do not change (checked by the start-rules E2E).
- [Merge overlap with `piece-context` (prompt builder, verify, Finding) and `diff-rules` (a second template key)] → `piece-context` has landed; the pair template key is `pair_prompt_template`, distinct from any diff template key.
- [A small model ignores the `piece` field] → the quote check searches both pieces.

## Migration Plan

Every built-in and test rule file gains `pair: null` and `pair_paths: null` in each language set; an external rule file without them fails with the missing-field error that names the field, as for any field. The release notes say so.
