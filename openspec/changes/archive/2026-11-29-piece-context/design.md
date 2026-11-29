# Design

## Context

The cutter (`components/code-cutter`) finds method and class units with tree-sitter and builds `Piece { path, language, scope, name, text, first_line, last_line, changed_lines }`; the gateway hands it out as `PieceView`. command-line maps a `PieceView` to rule-checker's `PieceInput { path, language, text, first_line, changed_lines }`. `PromptBuilder` fills seven placeholders; `verify` reads the model's `line` as a piece line. report-writer's `Finding` has path, line, column, severity, rule, quote and reason; the finding's first report line is `line:column  severity  RULE-ID  rule name`. See proposal.md for why.

## Goals / Non-Goals

**Goals:**
- All language knowledge (package, class chain, signature, separator, place) stays in code-cutter; the other crates only carry strings.
- The model names a file line; no piece-line offset math is left in the prompt.

**Non-Goals:**
- No new fact in the dry-run listing.
- No unnumbered-code placeholder: the old behaviour is the previous release's binary, which is enough to compare.

## Decisions

| Question | Chosen | Why | Rejected |
|---|---|---|---|
| Extra facts (imports, doc comment, annotations, visibility) | none | the piece text already starts at its doc comment and annotations | imports now (out of scope), visibility (it is in the signature) |
| Package per language | Java `package_declaration` name; Go `package_clause` name; Rust: path segments after the last `src/` (whole path when none), `.rs` dropped, a last segment `mod`, `lib` or `main` dropped, joined by `::`, `crate` when nothing is left; Python: a leading `src/` dropped, `.py` dropped, a last `__init__` dropped, joined by `.`; TypeScript: path without `.ts`/`.tsx` | each language's own idea of a module, read from the parser or the path only | asking the model; one rule for all |
| Class | the chain of class units whose node holds the piece's unit, outermost first; a Go method's chain is its receiver type (`*` and type arguments stripped); a class piece's chain ends with itself | the full chain names a nested type with no guess | the nearest type only |
| Signature | per grammar: the text of the unit node from its start to the start of its `body` child, with annotation, attribute and decorator nodes left out, a trailing `:` (Python) or `{` dropped, white space collapsed to one space, trimmed; for a TypeScript variable holding a function, the declaration up to the function's body | the header is what a reviewer reads first | the whole first line (breaks on multi-line headers) |
| Separator | `::` for Rust, `.` for the rest; `Language::separator()` in code-cutter | one owner of the rule | a separator in each crate |
| Where facts travel | `Piece` and `PieceView` gain `package`, `class` (the chain joined), `function`, `signature`, `place`; `place` = package (left out for TypeScript), class and function, the non-empty ones joined by the separator; command-line's piece and `PieceInput` gain the same plus `scope` and `last_line`; rule-checker's `Finding` and command-line's run finding gain `place`; report-writer's `Finding` gains `place` | report-writer only prints a string; the cutter owns the language rules | report-writer joining parts by language |
| Diff piece facts | the innermost kept unit holding its first line (the unit `diff_name` already picks): a method gives class, function, signature; a class gives its chain; none gives none | same rule as the diff piece's name | a diff piece with no facts |
| Placeholders | `{path}` `{package}` `{class}` `{function}` `{signature}` `{scope}` `{lines}` (`first-last`) `{changed_lines}` (runs as `42-44, 50`, empty when none); the one-pass replacement stays | plain names; a filled value is never searched again | prefixed names (`{piece_path}`) |
| Code line prefix | `{code}`: per line a mark (`>` changed, space else), a space, the file line right-aligned to the digits of the piece's last line, ` | `, the text: `  42 | `, `> 43 | ` | short, easy to strip | numbers without a change mark |
| Example lines | numbered from 1 with the same layout and no marks; the sample answer's `line` is the example line of the quote | the examples show the model the same layout it must read | unnumbered examples |
| Answer line | the file line; `verify` turns it into the piece line when `first_line ≤ line ≤ last_line`, else no line (then the quote's first place, or the piece's first line without a quote) | spec | clamping a file line as a piece line |
| Number prefix in a quote | before the quote check, each quote line loses a leading `[> ]* <digits> | ` (spaces around allowed), written by hand in core | small models copy the prefix | a regex crate in core |
| Report place | the first finding line ends with `  in <place>` (dim) when the place is not empty | keeps line:column and severity aligned; tools that read the first columns keep working | a fourth line; the place before the rule id |
| Example settings file | `docs/smartsa.example.yaml` gets a block of facts above `{code}` (file, package, class, function, signature, scope and lines, changed lines) and tells the model to give the file line shown before the code line and to quote without the prefix | the user's main template | facts below the code |
| Cache | no change: the key hashes the prompt, which changes; since the prompt marks changed lines, a new diff that changes other lines of a piece asks again, so "A cached answer is checked again" now keeps the diff and changes only the changed-lines setting | old entries age out in 30 days | a cache version bump |
| Real-model check | at verify, when LM Studio answers, run the start-rules samples with this build and with v0.4.1 and note the found/missed counts in the PR; no gate | the project lists no manual run area | a user manual run |
| Version | MINOR, 0.11.0 (0.6.0 was passed by main at 0.7.0; 0.8.0–0.10.0 are held) (other in-flight changes hold the other numbers); bump in the last group | proposal | |

### Test level per scenario

| Requirement | Scenario | Level |
|---|---|---|
| A piece knows where it stands | A method's facts in each language | E2E (`code_pieces.feature`, the stub server logs the prompt) |
| A piece knows where it stands | A nested class gives the full chain | unit (Java grammar + `cut_pieces`) |
| The package of a piece per language | Package per language | unit (one test per language) |
| Class and function per scope | A diff piece takes its method's facts | unit (`cut_pieces`) |
| Class and function per scope | A Go method's class is its receiver | unit (Go grammar) |
| Class and function per scope | A file piece has no class or function | unit (`cut_pieces`) |
| Prompt from the template | Placeholders are filled | unit (kept) |
| Prompt from the template | Piece facts are filled | unit |
| Prompt from the template | A missing fact is empty | unit |
| Prompt from the template | Other braces stay | unit (kept) |
| Examples in the prompt | Examples carry sample answers | unit (kept) |
| Examples in the prompt | Example lines are numbered | unit |
| Code lines carry file line numbers | File lines and changed marks | unit |
| Reading the answer with file lines | A fenced answer is read | integration (kept) |
| Reading the answer with file lines | The line is the file line | unit |
| Reading the answer with file lines | A line outside the piece is the piece's first line | unit |
| Reading the answer with file lines | An unreadable answer leaves the pair unchecked | component (kept) |
| Quote and changed-line check | A made-up quote is dropped | unit (kept) |
| Quote and changed-line check | The quote sets the line and column | unit (moved to file lines) |
| Quote and changed-line check | A copied number prefix is stripped | unit |
| Quote and changed-line check | A finding on an unchanged line is dropped | unit (kept) |
| Quote and changed-line check | A quote is not checked when the rule does not require one | unit (kept) |
| Result cache | A second run answers from the cache | E2E (kept) |
| Result cache | A changed rule is asked again | component (kept) |
| Result cache | A cached answer is checked again | component (same diff, changed-lines setting only) |
| Findings grouped by file | Findings in two files | component (kept) |
| Findings grouped by file | Positions are aligned | unit (kept) |
| Findings grouped by file | A finding shows its place | unit (`layout`) |
| Findings grouped by file | A file finding shows its package only | unit (`layout`) |

## Risks / Trade-offs

- [The number prefix may confuse a small model] → the real-model check at verify compares with v0.4.1; a drop is reported in the PR.
- [A user template that tells the model to count lines inside the piece now gets wrong lines] → the REMOVED requirement's migration note; the quote check still fixes the line when a quote is required.
- [Signature extraction differs per grammar] → one unit test per language on a real parse.
- [`docs/smartsa.example.yaml` is also changed by start-rules-near-miss-precision] → the change merged second resolves the conflict; the facts block does not touch the rules part.

## Interface mock

[mock/piece-context.page.yaml](mock/piece-context.page.yaml) — the report's finding line before and after, and the prompt's facts block with numbered code lines.
