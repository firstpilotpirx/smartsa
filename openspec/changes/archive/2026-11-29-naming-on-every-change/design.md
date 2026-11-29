## Context

See proposal.md for the why. Today a run goes settings → changed files (diff-reader; deleted and binary files dropped) → pieces (code-cutter: method, change, class, file, diff) → pairs (rule-selector: scope, language, paths, size, regexes) → check items → one prompt per pair (rule-checker: numbered `{code}` lines from `first_line`, quote and changed-line check in `verify`) → report. Pair files of two-file rules are read from the working tree through the command-line port `PairFiles`.

## Goals / Non-Goals

**Goals:**
- Every level a naming rule needs (method, class, file, package, before/after) gets a piece, with no new pipeline.
- Existing rules see the same pairs as today, except class rules that now also reach large classes in their short form.

**Non-Goals:**
- The naming rule set itself.
- Field pieces, or a short form of a method or a file.
- A package piece of a config language.

## Decisions

| Question | Chosen | Why | Rejected |
|---|---|---|---|
| Scope names | two new scopes `package` and `class_change`; rule-selector, config-loader validation, rule-checker `PieceInput.scope` and `docs/smartsa-spec.md` list them | a change rule keeps its method pieces; a naming rule picks its level by scope | class pieces under the `change` scope (every X01 run would get class pieces) |
| Class change pieces | code-cutter `change_pieces` gets a class twin: outermost classes of the new and old text matched by name, then by order among classes of that name; `before` and `message` set as for a method change piece | the same rule the spec gives methods | matching by line range (a move shifts lines) |
| Change template for `class_change` | rule-checker picks the change prompt template when the piece has `before` (method change and class change alike), not by the scope name `change` | one check, both scopes | a third template |
| Short form | code-cutter puts `short: Option<ShortForm>` on every class and class change piece: `lines: Vec<(u32, String)>` — the class's declaration line (the line that holds its name) and the first line of each direct named child of its body, past its own doc comments and annotations — and the same for the code before; the parser gives a class unit `header_line` and `member_lines` | real file lines keep the quote check and the report right | a new scope; joining signatures into a new text with lines 1..n (wrong report line) |
| Who picks the short form | rule-selector: when the size detector misses on the full piece and the piece has a short form whose line count holds, the rule is `Asked` with `form: Short`; `Pair` and `PairView` gain `short: bool`; `explain` reports the same decision | the limit is per rule, only the selector knows it | the cutter choosing (it does not know rule limits) |
| Line map in the check | rule-checker `PieceInput` gains `line_numbers: Option<Vec<u32>>` (the file line of each text line, also `before_line_numbers`); `numbered` and `verify` read a line's number from it when set, else `first_line + offset`; command-line fills it from the short form or the package piece | one path for every piece; `first_line`/`last_line` keep the range for `{lines}` | a second `numbered` for short forms |
| Package piece: where built | command-line, after cutting and before selection: a new use-case step `package_pieces(files, gone, cutting, tree)` groups the run's code files by (folder, language), lists each folder's files, reads the ones not in the run from the working tree, and asks code-cutter `CutGateway::package_piece(folder, files) -> Option<PieceView>` | file access stays in adapters, the cutter stays pure; same split as pairing | code-cutter reading folders |
| Listing a folder | the port `PairFiles` gains `list(cwd, mode, folder) -> Vec<String>` (the folder's files, not recursive, repository-relative); its adapter lists the folder under the root that `worktree_file` already uses; the port is renamed `WorkingTree` | one port for working-tree reads | a second port with the same root logic |
| Excluded and ignored files | a file matching `exclude_paths` neither starts a package piece (also when deleted) nor is listed; the folder listing keeps only files git does not ignore (`git ls-files --cached --others --exclude-standard -- <folder>` in a git mode, the plain folder with a ready diff) | `exclude_paths` means never checked; every-file mode already skips ignored files | listing every file on disk |
| Package piece text | per code file of the language in the folder, in path order: `// <file name>`, then each outermost class's declaration line and each outermost function's signature, one per line; lines numbered 1..n, all counted as changed; `path` = the folder with a trailing `/`, `name` = `package` fact = the package name | short, so a whole package fits a limit; the file-name line tells the model where each name lives | each class's short form (too long for big packages) |
| Package name | Java package declaration / Go package clause of the first file in path order; Rust: `package_from_path` of `<folder>/mod.rs`; Python: of `<folder>/__init__.py`; TypeScript: the folder path | reuses the existing path rules; a folder named like its module | a new per-language table |
| Deleted and renamed files | diff-reader `ChangedFileView` gains `old_path: Option<String>`; `DiffGateway::read` also returns the deleted code paths (`ChangedFiles { files, deleted }`); command-line keeps both in `Selected`; deleted files still give no piece and are not counted as files | a deleted file or the old side of a move must reach the package step | a deleted file with empty text in `files` (counts and file pieces change) |
| Moved class | the parser gives the line of the package declaration (Java) or package clause (Go); when a changed line is that line, `cut_file` counts every outermost class as changed for class and class change pieces | spec; Rust, Python and TypeScript have no such line | treating a rename as a full change of the file |
| Rule field | `report_unchanged_lines: bool`, required in every rule file like `needs_message`; config-loader → `RuleView` → command-line `RuleFilter` → rule-checker `CheckRule.report_unchanged_lines`; `verify` skips the changed-line drop when it is true | spec; the rule file names every field | a settings-level list of rule ids |
| Built-in rule files | every file under `components/config-loader/rules/` and every test or E2E rule file gets `report_unchanged_lines: false` | no behavior change for them | |
| A line missing from a short form | read as no line, so the finding goes to the short form's first line, as for a line outside a piece | spec | the nearest short-form line |
| Dry run | the package piece is listed under its folder path (trailing `/`), sorted with the file paths; a short-form pair line ends with a dim `(short form)` mark; scope column shows `package` and `class_change` | one look shows the new pieces | a separate package section |
| Run stats | records carry the new scope names as they are; no new field | run-stats spec takes the scope from the piece | |
| Piece counts in tests | every changed code file now adds one package piece per folder; summary counts in existing slice and E2E scenarios grow by that number (spec scenario "The pairs and the call count are listed": 5 pieces) | the counts are pieces, as the spec says | hiding package pieces from the count |
| Version | MINOR, 0.16.0; bump in the last group; `kit version-check` confirms | | |
| Group order | groups 1–6 run one after another; each of 1–5 fills its new fields in command-line's adapters with neutral values, so the workspace builds after every group | new struct fields break command-line's struct literals | parallel groups that leave the workspace broken |

### Test level per scenario

| Requirement | Scenario | Level |
|---|---|---|
| Package pieces | A changed class gives the package piece of its folder | E2E (`code_pieces.feature`, dry run) |
| Package pieces | A deleted file gives the package piece of its folder | E2E (`code_pieces.feature`) |
| Package pieces | A rename alone gives the package pieces of both folders | E2E (`code_pieces.feature`) |
| Package pieces | A config file gives no package piece | unit (`package_piece`) |
| Package pieces | An excluded file is left out of the package piece | E2E (Java sample, the prompt of the package rule) + slice (command-line dry run) |
| The name and text of a package piece | Package names per language | unit (`package_piece`) |
| Class change pieces | A changed class is a class change piece | slice (command-line dry run) + unit (`change_pieces`) |
| Class change pieces | A new class is not a class change piece | unit (`change_pieces`) |
| The short form of a large class | A large class is checked in its short form | E2E (Java sample) + slice (command-line dry run) + unit (short form, selector fallback) |
| The short form of a large class | A short form over the limit is not paired | unit (selector) |
| A moved class is a changed class | A class moved to another package is a class piece | E2E (`code_pieces.feature`) |
| Pieces at four scopes | A changed method is cut whole in each language | E2E (kept) |
| Pieces at four scopes | A changed class and file are pieces | E2E (kept) |
| Pieces at four scopes | Adjacent changed lines make one diff piece | component (kept) |
| Pieces at four scopes | A nested function belongs to its method | component (kept) |
| A rule fits a piece only when every filter passes | A disabled rule is not paired | slice / E2E (kept) |
| A rule fits a piece only when every filter passes | A rule of another language set is not paired | slice / E2E (kept) |
| A rule fits a piece only when every filter passes | A rule outside its paths is not paired | slice / E2E (kept) |
| A rule fits a piece only when every filter passes | A piece outside the size limit is not paired | slice / E2E (kept) |
| A rule fits a piece only when every filter passes | The name regex picks the method | slice / E2E (kept) |
| A rule fits a piece only when every filter passes | The body regex picks the method | slice / E2E (kept) |
| A rule fits a piece only when every filter passes | A rule that needs a message is not paired without one | slice / E2E (kept) |
| Class and function per scope | A diff piece takes its method's facts | unit (kept) |
| Class and function per scope | A Go method's class is its receiver | unit (kept) |
| Class and function per scope | A file piece has no class or function | unit (kept) |
| Class and function per scope | A package piece has only its package | unit (`package_piece`) |
| The package of a piece per language | Package per language | unit (kept) |
| Dry run output | The pairs and the call count are listed | slice (kept, count 5) |
| Dry run output | Nothing changed | slice (kept) |
| Dry run output | A short-form pair is marked | unit (dry run output) |
| Quote and changed-line check | A made-up quote is dropped | unit (kept) |
| Quote and changed-line check | The quote sets the line and column | unit (kept) |
| Quote and changed-line check | A copied number prefix is stripped | unit (kept) |
| Quote and changed-line check | A finding on an unchanged line is dropped | unit (kept) |
| Quote and changed-line check | A quote is not checked when the rule does not require one | unit (kept) |
| Quote and changed-line check | A quote in the other piece is kept | unit (kept) |
| Quote and changed-line check | A made-up quote in neither piece is dropped | unit (kept) |
| Quote and changed-line check | A rule that reports unchanged lines keeps the name line | unit (`verify`) + E2E (`rule_check.feature`, Java sample, stub server) |
| Code lines carry file line numbers | File lines and changed marks | unit (kept) |
| Code lines carry file line numbers | A short form keeps its file lines | unit (`prompt_builder`, `verify`) |
| Prompt from the template | Placeholders are filled | unit (kept) |
| Prompt from the template | Other braces stay | unit (kept) |
| Prompt from the template | Both pieces are in the prompt | unit (kept) |
| The answer quotes the code after the change | A quote from the old code is dropped | component (kept) |
| The answer quotes the code after the change | A quote from the old class code is dropped | unit (`verify`) |
| Reading the answer with file lines | A fenced answer is read | unit (kept) |
| Reading the answer with file lines | The line is the file line | unit (kept) |
| Reading the answer with file lines | A line outside the piece is the piece's first line | unit (kept) |
| Reading the answer with file lines | An unreadable answer leaves the pair unchecked | unit + component (kept) |
| Reading the answer with file lines | A line missing from a short form is its first line | unit (`verify`) |
| Prompt for a change piece | The change placeholders are filled | component (kept) |
| Prompt for a change piece | Other pieces keep the shared template | component (kept) |
| Prompt for a change piece | A class change piece uses the change template | unit (`prompt_builder`) |
| Rule file format | A missing rule field fails | component (kept) |
| Rule file format | A bad rule value fails | component (kept) |
| Rule file format | A language in two sets fails | component (kept) |
| Rule file format | A two-file rule of another scope fails | component (kept) |
| Rule file format | Pair paths in a one-piece rule fail | component (kept) |
| Rule file format | A rule file with no needs-message field fails | component (kept) |
| Rule file format | A rule file with no report-unchanged-lines field fails | component (`settings.feature`) |
| Rule file format | The new scopes are accepted | component (`settings.feature`) |

The acceptance bar's Java sample (changed method body, changed class, moved class, large class, changed package, finding on the name line) is the E2E fixture of the package, move, large-class and report-unchanged-lines scenarios.

## Recorded decisions this change updates

- `docs/smartsa-spec.md`: the `{scope}` row and the rule field table (scopes `class_change` and `package`, field `report_unchanged_lines`); the `{package}` row (a package piece's package is its folder's package); the change template paragraph and the `{before}` row (they also serve `class_change`, `{before}` is the method or class before the change); § 4 step 4 (the short-form fallback); § 4 step 7 and the § 3.1 `only_changed_lines` row (the per-rule `report_unchanged_lines` exception); the § 3.4 `name_regex` row (it also matches a package name); the answer-line note (a line missing from a short form counts as no line).
- L4 module pages under `docs/modules/`: code-cutter (Scope enum, `package_piece`, `Piece.short`), command-line (`WorkingTree` with `read` and `list`), diff-reader (`ChangedFiles`, `old_path`), config-loader (`Rule.report_unchanged_lines`), rule-checker (`verify` and the `PieceInput` line map), rule-selector (`PieceSpec.short_lines`, `Pair.short`).
- `CLAUDE.md` § Release: the current version line.
- Main specs changed as MODIFIED: code-pieces "Pieces at four scopes", "A rule fits a piece only when every filter passes", "The package of a piece per language", "Class and function per scope", "Dry run output"; rule-check "Prompt from the template", "Quote and changed-line check", "Code lines carry file line numbers", "Reading the answer with file lines", "Prompt for a change piece", "The answer quotes the code after the change"; settings "Rule file format".

## Interface mock

[mock/naming-on-every-change.page.yaml](mock/naming-on-every-change.page.yaml) — the dry run with a package piece, a class change piece and a short-form pair.

## Risks / Trade-offs

- [Every run now cuts one package piece per changed folder and reads the folder's other files] → reads are files of one folder; no model call unless a `package` rule is on.
- [A short form of a class with many members is still over the limit] → no pair, as the spec says; the dry run shows it unpaired.
- [The working tree differs from the checked commit in a git mode] → same trade-off as pair files; the package piece lists what is on disk.
- [Piece counts in many existing tests change] → the counts are updated in the group that adds package pieces.

## Migration Plan

Rule files written for 0.15.0 fail with a missing `report_unchanged_lines` field and need `report_unchanged_lines: false`; the error names the file and the field.
