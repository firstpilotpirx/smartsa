## 1. Code cutter: package, class chain, function and signature

Files: `smartsa/smartsa/components/code-cutter/src/` (domain `piece.rs`, `code_unit.rs`, `language.rs`; `core/application/cut_pieces.rs`; `adapters/secondary/parser/tree_sitter/*.rs`; `adapters/primary/cut/gateway/piece_view.rs`, `cut_gateway.rs`)
Needs: none

- [x] 1.1 Red: unit tests for "Package per language" (one per language: Java package declaration, Go package clause, Rust `src/billing/order.rs` → `billing::order` and `src/lib.rs` → `crate`, Python `src/acme/billing/order.py` → `acme.billing.order`, TypeScript `src/billing/order.ts` → `src/billing/order`)
- [x] 1.2 Green: the parser returns the file's package (Java, Go) and core builds it from the path (Rust, Python, TypeScript); `Language::separator()`
- [x] 1.3 Red: unit tests for each grammar's signature (Java with an annotation, Go method, Rust fn in an impl with an attribute, Python with a decorator and a return type, TypeScript method and arrow-function variable)
- [x] 1.4 Green: `CodeUnit` gains `signature` (header without body, annotations, attributes or decorators, white space collapsed) and `receiver` (Go)
- [x] 1.5 Red: unit test for "A nested class gives the full chain" (Java `Outer.Inner.total`)
- [x] 1.6 Green: `Piece` gains `package`, `class` (chain joined by the separator), `function`, `signature`, `place`; a method piece takes the chain of the class units that hold it
- [x] 1.7 Red: unit test for "A Go method's class is its receiver"
- [x] 1.8 Green: a Go method's chain is its receiver type with `*` and type arguments stripped
- [x] 1.9 Red: unit test for "A diff piece takes its method's facts"
- [x] 1.10 Green: a diff piece takes the facts of the innermost kept unit holding its first line
- [x] 1.11 Red: unit test for "A file piece has no class or function" (and a class piece's chain ends with itself, no function)
- [x] 1.12 Green: file and class pieces fill only their facts; `place` leaves out empty parts and, for TypeScript, the package
- [x] 1.13 `PieceView` gains `package`, `class`, `function`, `signature`, `place`; the gateway maps them
- [x] 1.14 Commit the group

## 2. Rule checker: placeholders and numbered code

Files: `smartsa/smartsa/components/rule-checker/src/core/domain/piece_input.rs`, `smartsa/smartsa/components/rule-checker/src/core/domain/finding.rs`, `smartsa/smartsa/components/rule-checker/src/core/application/prompt_builder.rs`
Needs: none

- [x] 2.1 `PieceInput` gains `package`, `class`, `function`, `signature`, `scope`, `last_line`, `place`; `Finding` gains `place`; fix every constructor in tests
- [x] 2.2 Red: unit test for "Piece facts are filled" (lines `40-52`, changed lines `42-43, 50`)
- [x] 2.3 Green: `PromptBuilder` fills `{path}` `{package}` `{class}` `{function}` `{signature}` `{scope}` `{lines}` `{changed_lines}`
- [x] 2.4 Red: unit test for "A missing fact is empty"
- [x] 2.5 Green: an empty fact fills an empty text
- [x] 2.6 Red: unit test for "File lines and changed marks" (`   9 | `, `> 10 | `, `  11 | `)
- [x] 2.7 Green: `{code}` writes each line with its mark and right-aligned file line
- [x] 2.8 Red: unit test for "Example lines are numbered" (sample answer names line 2)
- [x] 2.9 Green: examples are numbered from 1 with no marks
- [x] 2.10 Keep "Placeholders are filled", "Other braces stay" and "Examples carry sample answers" green against the new layout
- [x] 2.11 Commit the group

## 3. Rule checker: answers name file lines

Files: `smartsa/smartsa/components/rule-checker/src/core/application/verify.rs`, `verify_test.rs`, rule-checker component features if a line moves
Needs: 2

- [x] 3.1 Red: unit test for "The line is the file line"
- [x] 3.2 Green: `verify` turns a file line inside the piece into the piece line
- [x] 3.3 Red: unit test for "A line outside the piece is the piece's first line"
- [x] 3.4 Green: a line outside the piece counts as no line
- [x] 3.5 Red: unit test "The quote sets the line and column" moved to file lines (quote at file line 44, a wrong line named)
- [x] 3.6 Green: the model's file line picks among several quote places
- [x] 3.7 Red: unit test for "A copied number prefix is stripped" (`> 43 | return total;`)
- [x] 3.8 Green: each quote line loses a leading `[> ]* <digits> | ` before the check
- [x] 3.9 Keep "A made-up quote is dropped", "A finding on an unchanged line is dropped", "A quote is not checked when the rule does not require one", "A fenced answer is read" and "An unreadable answer leaves the pair unchecked" green with file lines
- [x] 3.10 Red: unit test in `verify_test.rs`: a kept finding carries the piece's `place`
- [x] 3.11 Green: `verify` copies the piece's `place` into the finding
- [x] 3.12 Commit the group

## 4. Report: the place of a finding

Files: `smartsa/smartsa/components/report-writer/src/core/domain/finding.rs`, `smartsa/smartsa/components/report-writer/src/core/application/layout.rs`
Needs: none

- [x] 4.1 Red: unit test for "A finding shows its place" (Java `com.acme.billing.Order.total`, Rust `billing::order::Order::total`)
- [x] 4.2 Green: report `Finding` gains `place`; the first finding line ends with `  in <place>` (dim) when it is not empty
- [x] 4.3 Red: unit test for "A file finding shows its package only"
- [x] 4.4 Green: a place of the package alone is shown as it is; no place shows nothing
- [x] 4.5 Keep "Findings in two files" and "Positions are aligned" green
- [x] 4.6 Commit the group

## 5. Run wiring, example settings and E2E

Files: `smartsa/smartsa/components/command-line/src/` (piece and finding domain, `adapters/secondary/check/gateway/gateway_pair_checking.rs`, `adapters/secondary/report/gateway/gateway_reporting.rs`, the cut adapter), `docs/smartsa.example.yaml`, `smartsa/e2e/tests/features/code_pieces.feature`, `smartsa/e2e/tests/steps/code_pieces.rs`, `docs/smartsa-spec.md`
Needs: 1, 2, 3, 4

- [x] 5.1 Red: E2E scenario "A method's facts in each language" (five files, each a method of a type; a template naming the facts; the stub server's logged prompts hold path, package, class, function and signature; the stub reports a violation in each method and the report shows `in <place>` for each finding); it fails because the facts do not reach the prompt or the report
- [x] 5.2 Green: command-line carries the piece facts from `PieceView` to `PieceInput` and `place` from the checker's finding to the report's finding; the scenario passes end to end
- [x] 5.3 `docs/smartsa.example.yaml`: the facts block above `{code}`, the line rule "the file line number shown before the line", the quote rule "without the line number prefix"
- [x] 5.4 `docs/smartsa-spec.md`: the answer `line` is the file line, the placeholder list names the new facts
- [x] 5.5 Keep the start-rules E2E scenarios green with the new template
- [x] 5.6 Commit the group

## 6. Release

Files: `smartsa/smartsa/Cargo.toml`, version scenarios that name the version
Needs: 1, 2, 3, 4, 5

- [ ] 6.1 Bump `[workspace.package] version` to 0.11.0 and the version scenarios to match
- [ ] 6.2 Commit the group
