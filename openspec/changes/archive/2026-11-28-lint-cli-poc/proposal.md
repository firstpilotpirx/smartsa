## Why

Rule-based linters check syntax and fixed patterns. They cannot tell whether a name, a comment or a message matches what the code does: that is about the meaning of words and intent. A person sees such a bug in 10–30 seconds when looking at one piece of code; a local LLM of 7–14B parameters can do the same check when it gets a narrow yes/no question and a small piece of code.

smartsa is that linter. This change is its specification (the product brief): what the tool is, which rules it checks, which languages it covers and how a rule is proven useful. Research is not finished: the change stays proposal-only, is extended during research, and code starts only after the research ends and the user approves the proposal.

## What Changes

- smartsa is a console tool (CLI) with no GUI, written in Rust.
- It asks an LLM through an OpenAI-compatible API: a local server (7–14B parameters) by default, or a cloud provider the user chooses.
- It covers the languages of the project's tech stack: Java, Go, Rust, Python and TypeScript. C++ is out.
- A rule is one yes/no question to the model about one piece of code; a "yes" answer comes with a quote from the code that shows the violation.
- A rule enters the catalog only when all three hold:
  - a deterministic algorithm cannot check it, or only at a high cost, because it is about the meaning of words and intent;
  - it can be checked on one piece of code with little context;
  - a person decides it in 10–30 seconds looking at that piece.
- Every rule has six fields: id, question, context level, pre-filter, examples (violation / not a violation), severity.
- A pre-filter is a cheap deterministic check that decides whether the rule runs at all; for example, log rules run only on methods that call a logger. It cuts model calls several times.
- Context levels say what the model gets:
  - M: one method or function;
  - M+S: the method plus the signatures and docs of what it calls;
  - C: the whole class;
  - F: the whole file;
  - D: a diff, with the commit message when needed;
  - +G: a project reference on top (glossary, layer description, invariants).
- Reliability levels say how far a rule can be trusted:
  - A: a local 7–14B model handles it with confidence; it may block a commit;
  - B: it works but is noisy; it needs examples in the prompt and a vote of 2–3 runs;
  - C: a hint only; a larger model is better.
- The rule catalog has general groups and language groups:
  - general: N names and behavior, D comments and docs, L messages, logs and exceptions, C calls and arguments, A contracts and API, E error handling, U values, units and domain model, R responsibility and layers, S security and privacy, T tests, P state, resources and concurrency, G configuration, flags and data, I readability and intent, X diff and commit rules;
  - language: J Java (Spring, JPA, Lombok), W TypeScript (React), Y Python, and new sections for Go and Rust;
  - K config and infrastructure files, with the formats of this stack (`Cargo.toml`, `go.mod`, `pyproject.toml`, `package.json`, Maven and Gradle, Dockerfile, CI pipelines, SQL migrations and others).
- Project rules: a user can add the team's own rules in the form "in such code X is forbidden or required, because …", with two examples.
- The first version starts with the ten rules of `docs/smartsa.example.yaml`, each with a language set for all five languages, whose violation almost always means a bug:
  - N01 a query method has a side effect;
  - D01 a doc comment contradicts the code;
  - L01 a message contradicts its condition;
  - L05 a message names the wrong entity or operation;
  - C01 arguments of the same type are swapped;
  - C06 copy-paste with an incomplete replacement;
  - U02 different units of measurement are mixed;
  - S01 sensitive data goes into a log;
  - S03 a resource is changed without an owner or permission check;
  - T02 a test has no meaningful checks.
- The first version cuts code at every scope: a fragment of changed lines inside a method (D), a method or function (M), a class (C) and a file (F).
- Verdicts are cached in a local SQLite file, keyed by a hash of the prompt, the model, the temperature and the votes; the file never leaves the machine.
- Settings come from `smartsa.yaml`, an environment variable `SMARTSA_<KEY>` overrides the file, and a command-line flag overrides both.
- Precision is measured: run the rules on real code, label 50–100 results by hand, keep the rules above 70 % precision, rewrite the examples or the pre-filter of the rest. Groups are added one at a time, each with the same measurement; reliability-B rules start as warnings.
- The repository is public from its first commit: no secrets, no personal data and no code or results from work or private projects go into it; examples and test fixtures use invented code and fake values only. Labeled results from private code stay outside the repository.

Current stage: idea. Target stage: PoC.
Scope: the product brief of smartsa v1 — the CLI, the target languages, the rule model, the rule catalog and the precision measurement.
Acceptance bar: the research is finished, the open points are settled, the user approved the proposal; then the CLI runs the ten start rules on a Java, Go, Rust, Python and TypeScript sample and reports each violation with its rule id and code quote.
Out of scope: a GUI, IDE plugins, C++, auto-fixing the code.
Interface: CLI.

## Capabilities

### New Capabilities

- `rule-catalog`: the rules, their six fields, context and reliability levels.
- `lint-cli`: the console command that runs the rules on code and reports violations.

## Impact

- A new Rust workspace (no code yet).
- `openspec/specs/` gets the `rule-catalog` and `lint-cli` specs after the research.

## Open points

- Which model and size by default; proposed: decided by the precision measurement on the ten start rules.
- Which rules go into the new Go and Rust sections; proposed: written during the research, in the same form as the other language sections.
- Which public open-source code the precision is measured on, so the labeled results can be public; proposed: well-known open-source repositories in each of the five languages.
- How a user adds project rules (a file in their repository); proposed: decided at design.
- Whether the whole rule catalog lives in the specs or in a data file the specs point to; proposed: a data file in the repository, with the specs stating its required fields.

## Release

SemVer: MINOR — the first feature release of a new tool.
Target version: 0.1.0.

## Absorbed by

`cli-foundation`, `code-pieces`, `text-report`, `llm-check` and `five-language-e2e`. The design on the board under `docs/` settled the open points, and the user split the work into these five changes, so this brief closes without its own implementation.
