## 1. Rule fields and the pair prompt template

Files: `smartsa/smartsa/components/config-loader/` (rule decoding, validation, `rules/*.yaml`, new `rules/pair_prompt_template.txt`, settings view), every test fixture and E2E rule file under `smartsa/smartsa/` and `smartsa/e2e/`, `docs/smartsa.example.yaml` comments if it names rule fields
Needs: none

- [x] 1.1 Text: add `pair: null` to every rule file and `pair_paths: null` to each of its language sets (built-in rules, test fixtures, E2E rule files)
- [x] 1.2 Red: component scenarios "A two-file rule of another scope fails" and "Pair paths in a one-piece rule fail" in `settings.feature`; keep "A missing rule field fails", "A bad rule value fails", "A language in two sets fails" green
- [x] 1.3 Green: decode `pair` (`null | tested_code`) and `pair_paths` (`null | [string]`), require both, fail a `pair` rule whose scope is not method and `pair_paths` without `pair`, with the file and field named
- [x] 1.4 Red: component scenarios "The built-in pair prompt template is used" and "The settings file replaces the pair prompt template"
- [x] 1.5 Green: embed `rules/pair_prompt_template.txt` (two pieces, answer with `"piece": 1|2`), add the `pair_prompt_template` setting with the same layers and merged-view row as `prompt_template`; pass `pair`, `pair_paths` and the pair template to command-line's settings view
- [x] 1.6 Commit the group

## 2. Finding the pair in code-cutter

Files: `smartsa/smartsa/components/code-cutter/`
Needs: 1

- [x] 2.1 Red: unit test "Test callbacks are method pieces" for the TypeScript grammar
- [x] 2.2 Green: an `it`/`test` call whose last argument is a function is a method unit named by its first string argument
- [x] 2.3 Red: unit tests of `pair_candidates` for each language ("The pair file is found in each language"), "A Java test under the test sources finds the main sources", "A Python test in a tests folder finds its parent folder", "A Rust test in a tests module pairs with its own file" and "A project's own layout" (`{dir}`, `{stem}`, `{ext}`, folded `..`, a path above the root dropped)
- [x] 2.4 Green: test marks and built-in candidates on `Language`; `CutGateway::pair_candidates(path, language, patterns)`
- [x] 2.5 Red: unit tests of `tested_piece`: "The called method is the pair", "The test name picks among called methods", "A called test is not the pair", no called method gives none
- [x] 2.6 Green: `CutGateway::tested_piece(test, file)`: called-name scan, test exclusion per language, the pick order of the spec
- [x] 2.7 Commit the group

## 3. The two-piece check in rule-checker

Files: `smartsa/smartsa/components/rule-checker/`
Needs: 1

- [x] 3.1 Red: unit test "Both pieces are in the prompt" (`{pair_path}`, `{pair_lines}`, `{pair_function}`, `{pair_signature}`, numbered `{pair_code}`)
- [x] 3.2 Green: `CheckPair` gains `pair: Option<PieceInput>`; the request carries the pair template; `PromptBuilder` fills the pair placeholders with the pair template for a pair with a pair piece
- [x] 3.3 Red: unit tests of the answer reader for `piece` (number, numeric string, other) and of `verify` for "A quote from the tested method" and "No piece field"
- [x] 3.4 Green: `Answer.piece`; `verify` reads the line and quote in the named piece; `Finding.pair` holds the other piece's path, first line and name
- [x] 3.5 Red: unit tests of `verify` for "A quote in the other piece is kept" and "A made-up quote in neither piece is dropped"
- [x] 3.6 Green: search the named piece, then the other; the changed-line check only for the main piece
- [x] 3.7 Commit the group

## 4. The pair line in the report

Files: `smartsa/smartsa/components/report-writer/`
Needs: 1

- [x] 4.1 Red: unit tests in `layout_test.rs`: "A finding in the test shows the tested method" and "A one-piece finding has no pair line"
- [x] 4.2 Green: report-writer `Finding.pair`; a fourth dim line `↔ <path>:<line>  <name>` at the detail indent
- [x] 4.3 Commit the group

## 5. Pairing in a run

Files: `smartsa/smartsa/components/diff-reader/` (gateway `worktree_file`), `smartsa/smartsa/components/command-line/` (port `PairFiles` and adapter, pairing after selection, check items, dry run listing and output, verbose notes, finding mapping)
Needs: 1, 2, 3, 4

- [x] 5.1 Red: adapter integration test of `worktree_file` (a git mode reads under the git top level, a ready diff reads under the run folder with no git, a missing file)
- [x] 5.2 Green: diff-reader `worktree_file(cwd, path, git)`; command-line `PairFiles` port and its gateway adapter
- [x] 5.3 Red: unit test of the dry run output "The pair line follows the pair", and the no-pair mark
- [x] 5.4 Green: pair each pair of a `pair` rule after selection (changed files first, then `PairFiles`), memoised per piece and pair paths; the listing line `↳ pair <path>  <range>  <name>` or `(no pair: …)`; a pair without a pair piece is not counted
- [x] 5.5 Red: slice scenarios "A test whose source file is missing" and "A project's own layout" (dry run with a rule file's pair paths) and "No note out of verbose mode" (check run)
- [x] 5.6 Green: leave pairs without a pair piece out of the check items; in verbose mode add `note: <id> skipped <path>:<line> <name>: no pair file|no tested method`; map the pair piece into the check request and `Finding.pair` into the report
- [x] 5.7 Commit the group

## 6. End-to-end pairing

Files: `smartsa/e2e/tests/features/two_file_rules.feature`, its steps and samples under `smartsa/e2e/`
Needs: 5

- [x] 6.1 Red: E2E scenarios "The pair file is found in each language", "A changed test with an unchanged source file" and "Verbose notes the missing pair", with a test rule file of a two-file rule for all five languages
- [x] 6.2 Green: fix what the scenarios find in the wiring
- [x] 6.3 Commit the group

## 7. The start rule T17

Files: `smartsa/smartsa/components/config-loader/rules/T17.yaml`, `docs/rule-catalog.md`, `docs/smartsa-spec.md` (§ 2, § 3, § 6), `docs/modules/diff-reader/overview.page.yaml`, other docs that list the start rules, `smartsa/e2e/tests/features/start_rules.feature`, its steps and samples of the five languages
Needs: 6

- [x] 7.1 Text: in `docs/rule-catalog.md` add T17 to group T, widen the entry condition to a piece and its pair, add `M+M` to the context legend, update its rule count; in `docs/smartsa-spec.md` rewrite § 2 decision 1 (two pieces for two-file rules), decision 3 (`pair_prompt_template`, 15 built-in rules) and decision 9 (T17 among the start rules), add `pair` and `pair_paths` to § 3, move two-file rules out of § 6; in `docs/modules/diff-reader/overview.page.yaml` name `worktree_file`
- [x] 7.2 Red: E2E scenarios "A test that does not check its method is reported in each language" and "Both tests reach the model with their pair" (one row per language); keep "A start rule runs with no rule path" green
- [x] 7.3 Green: write `rules/T17.yaml` with one language set per language (test filters and two examples each) and the samples of the five languages
- [x] 7.4 Commit the group

## 8. Release

Files: `smartsa/smartsa/Cargo.toml`
Needs: 1, 2, 3, 4, 5, 6, 7

- [x] 8.1 Bump `[workspace.package] version` to 0.13.0
- [x] 8.2 Commit the group
