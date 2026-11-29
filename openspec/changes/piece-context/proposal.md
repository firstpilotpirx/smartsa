## Why

The model gets too little about the piece it checks. Today `prompt_template` fills only `{language}` and `{code}` from the piece (`components/rule-checker/src/core/application/prompt_builder.rs`); the cutter already knows the file path, the scope, the name and the line range (`Piece` in `rule-selector`), but the model never sees them. A finding carries path, line, quote and reason, but not the method, class or package it is in. The user wants the most context for the model and in the answer, gathered by an algorithm (the parser and the diff), never by asking the LLM. One finding per piece stays, as decided.

## What Changes

- The cutter gathers, without the LLM, for each piece: the file path, the package or module, the enclosing class or type, the method or function name, its parameters and return type, the scope, the line range and the changed lines.
- Each fact gets its own placeholder in `prompt_template`, for example `{path}`, `{package}`, `{class}`, `{function}`, `{signature}`, `{scope}`, `{lines}`, `{changed_lines}`; a fact the language or the scope does not have is left empty.
- The example prompt template in `docs/smartsa.example.yaml` puts these facts above the code.
- A finding carries the same facts: the text report shows the package, class and method of each finding beside its path and line.
- The code in the prompt carries the real file line number on each line (for example `  42 | return total;`), and changed lines carry a mark (for example `> 43 | …`). Today the model counts lines inside the piece itself (`line: … the first line is 1`), which a small model does badly. The answer's `line` becomes the file line, so a finding needs no offset math, and the quote check strips the number prefix if the model copies it.
- Placeholder names, the report line and the exact list of facts are a draft, settled at design.

Current stage: PoC. Target stage: PoC.
Scope: the facts of a piece gathered by the cutter, their placeholders in the prompt, the facts in a finding and in the text report.
Acceptance bar: for one sample per language (Java, Go, Rust, Python, TypeScript) the prompt holds the path, package, class, method and signature of the checked method; the text report shows them for each finding; no LLM call is made to gather them; the tests prove each case.
Out of scope: signatures of called methods (`callee_signatures`); AST-based rule filters; a project reference file; several findings per piece.
Interface: CLI.

## Capabilities

### Modified Capabilities

- `code-pieces`: a piece carries package, class, function, signature and changed lines.
- `rule-check`: new prompt placeholders; a finding carries the piece facts.
- `report`: the text report shows the package, class and method of a finding.

## Impact

- `components/code-cutter` (tree-sitter queries per language), `components/rule-selector` (`Piece`), `components/rule-checker` (`prompt_builder.rs`, `Finding`), `components/report-writer`.
- `docs/smartsa.example.yaml` (prompt template), E2E samples and expected reports.
- The cache key changes, since the prompt text changes.

## Open points

- The list of facts: also imports, the doc comment, annotations or decorators, the visibility? Proposed: add the doc comment and annotations only if the piece text does not already hold them; imports later.
- How "package" reads per language: Java package, Go package, Rust module path from the file path, Python module from the file path, TypeScript file path. Proposed: as listed.
- A nested class or a closure: the full chain (`Outer.Inner.method`) or the nearest one? Proposed: the full chain.
- The line prefix format and the changed-line mark. Proposed: `  42 | ` and `> 43 | `.
- Does the number prefix lower the quality of a small model's answer? Proposed: check on the manual run with the real model, against the same samples without numbers.
- The report line format with the new facts. Proposed: `path:line  package.Class.method  RULE  reason`.
- Placeholder names. Proposed: as in What Changes.

## Release

SemVer: MINOR — new placeholders and report fields.
Target version: 0.6.0.
