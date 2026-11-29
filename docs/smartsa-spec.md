# Spec: Smart Static Analyzer (SmartSA)

Date: 2026-11-28. Status: a draft after the first discussion; no code yet.

Project name: **Smart Static Analyzer**; short name and command: `smartsa`. The short form `ssa` is not used, because it already means Static Single Assignment.

Related files:

- [smartsa.example.yaml](smartsa.example.yaml) — an example config with 10 rules in the agreed format.
- [rule-catalog.md](rule-catalog.md) — the catalog of candidate rules (short statements, not ready prompts).

## 1. Goal

A linter that checks code against rules that cannot be described formally: whether a name matches the behavior, docs match the code, a message matches its condition, what the arguments mean, units of measurement and the like. It adds to regular linters and static analyzers; it does not replace them.

A small local model (about 7–14B parameters) does the check.

## 2. Decisions taken

1. **One rule and one piece of code per model call.** A whole PR with a set of rules is never sent in one request.
2. **Everything in English**: the prompt template, the rule texts, the examples, the model's answers.
3. **One YAML config** of three parts: `settings`, `prompt_template`, `rules`.
4. **Every rule has the same set of fields.** An unused field is `null`.
5. **Regular expressions on the name and on the text of the piece decide whether a rule applies.** The rule format has no AST queries.
6. **Language differences go into `language_sets`**: the meaning of a rule is written once; the regexes, paths and examples are given per set of languages. Within one rule, a language belongs to one set only.
7. **No external reference.** Glossary, invariants and project conventions are written straight into the rule text.
8. **No `confidence` field.** A rule's reliability is not stored in its description.
9. **Start with the 10 rules** of [smartsa.example.yaml](smartsa.example.yaml); the rest are added later.

## 3. Config format

The reference for the format is [smartsa.example.yaml](smartsa.example.yaml). The fields are described below.

### 3.1. settings

| Field | Purpose |
| --- | --- |
| `model` | Name of the local model |
| `temperature` | Temperature, 0 by default |
| `exclude_paths` | Glob patterns of files that are never checked |
| `lines` | Shared size limit of a piece: `{min, max}` lines |
| `only_changed_lines` | `true` — report a finding only if its quote falls on changed lines |

### 3.2. prompt_template

The prompt text shared by all rules. The linter replaces only the known placeholders and leaves other curly braces (the JSON sample) as they are.

| Placeholder | Source |
| --- | --- |
| `{name}` | the rule's `name` |
| `{question}` | `prompt.question` |
| `{violation_if}` | the list `prompt.violation_if`, one line per item |
| `{not_violation}` | the list `prompt.not_violation`, one line per item |
| `{examples}` | the examples of the language set that holds the file's language |
| `{language}` | the language of the checked file |
| `{code}` | the checked piece of code, each line prefixed with its file line number and ` \| `; a changed line starts with `>` (`  42 \| `, `> 43 \| `) |
| `{path}` | the file path of the piece |
| `{package}` | the package or module of the piece (Java package, Go package, Rust module path, Python module, TypeScript file path) |
| `{class}` | the chain of types holding the piece, joined by `::` for Rust and `.` for the rest |
| `{function}` | the method or function name |
| `{signature}` | the declaration without its body, annotations or decorators |
| `{scope}` | the scope of the piece: `diff`, `method`, `class` or `file` |
| `{lines}` | the piece's lines as `first-last` |
| `{changed_lines}` | the changed lines as runs, such as `42-44, 50` |

A fact the piece does not have is filled with an empty text.

The linter turns the examples into text itself: the example code with its lines numbered from 1, and under it a sample answer in the same JSON the model must return. For `verdict: violation` the answer is built from `quote` and `reason`; for `verdict: ok` it is `{"violation": false}`.

### 3.3. Rule

| Field | Type | Purpose |
| --- | --- | --- |
| `id` | string | Identifier, for example `N01` |
| `name` | string | Short name; goes into the prompt and the finding |
| `enabled` | bool | Whether the rule is on |
| `severity` | `error`, `warning`, `hint` | How important a finding is |
| `scope` | `method`, `class`, `file`, `diff` | Which piece of code the model gets |
| `lines` | `{min, max}` or `null` | Own size limit; `null` — the shared one from `settings` |
| `votes` | number | How many times to run the rule; the result is the majority |
| `quote_required` | bool | Whether the answer must hold a quote |
| `callee_signatures` | bool | Whether to put the signatures of called methods before the code |
| `prompt.question` | text | The question to the model |
| `prompt.violation_if` | list | Concrete signs of a violation |
| `prompt.not_violation` | list | Similar cases that are allowed |
| `language_sets` | list | Sets of languages, see below |

### 3.4. Language set

| Field | Purpose |
| --- | --- |
| `languages` | Languages of the set |
| `paths` | Glob patterns of files; `null` — any file of these languages |
| `name_regex` | The rule runs if the method or class name matches |
| `body_regex` | The rule runs if the text of the piece has a match |
| `skip_if_regex` | The rule does not run if the text of the piece has a match |
| `examples` | Examples: `verdict`, `code`, `quote`, `reason` |

`body_regex` and `skip_if_regex` apply to the text of the piece together with its doc comment and annotations. If the file's language is in no set, the rule does not run for that file.

## 4. How the linter works

1. Get the diff (a PR or uncommitted changes).
2. Drop the files in `exclude_paths`; detect each file's language.
3. Use the diff to find the changed methods and classes and cut them out whole. The model gets a whole method, not pieces of the diff.
4. For each piece, pick the rules: `enabled`, a matching `scope`, the language in one of the `language_sets`, `paths` match, the `lines` limit holds, `name_regex` and `body_regex` match, `skip_if_regex` does not.
5. For each "piece + rule" pair, build the prompt from the template and call the model. If `votes` is above 1, call it that many times and take the majority.
6. Parse the JSON answer. Invalid JSON counts as no finding.
7. Post-check: if `quote_required: true`, the quote must appear word for word in the piece, else the finding is dropped. If `only_changed_lines: true`, the quote must fall on changed lines.
8. Report the findings: file, line, `id`, `name`, `severity`, `reason`.

The model's answer format:

```json
{"violation": true, "line": 42, "quote": "...", "reason": "..."}
```

`line` is the file line number shown before the code line; a line outside the piece counts as no line. A line-number prefix the model copies into the quote is stripped before the quote check.

## 5. Proposed, not agreed

These items came up as ideas. Each needs a decision before or during the implementation.

- **Cutting methods with tree-sitter.** A parser that finds a method's bounds from the diff, for each language.
- **A result cache** keyed by the hash of "piece text + rule + model", so unchanged code is not checked again.
- **Suppression in code** with a comment like `smartsa:ignore N01 <reason>`.
- **Rule self-check**: run each rule on its own examples, as a test of the config.
- **Strict schema check** at load: an unknown or missing field is an error; so is a language in two sets of one rule.
- **A quality report** as a separate file: precision per rule on labeled findings.
- **Rules split across files** (`rules/*.yaml`) once there are many.
- **Skipping methods that are too long**, with a separate mark in the report.

## 6. Postponed

- **Diff rules** (`scope: diff`, group X of the catalog). They need a second prompt template with "before", "after" and the commit message.
- **Rules on two files at once**: comparing config profiles, the second half of a paired operation, a test and the method it tests. They do not fit the current format.
- **Several violations in one piece.** The answer holds one violation now; `scope: class` and `file` will need a list.
- **Config rules** (group K of the catalog). The format allows them (`scope: file`, `paths`), but none is written yet.

## 7. Known difficulties

- **`callee_signatures`.** To add the signatures of called methods, the linter must find their declarations, which means reading imports and types. Of the 10 start rules, only one needs it (C01). An allowed simplification for the first version: look for declarations only in the same file and in the files of the diff.
- **Number of calls.** 20 changed methods and 10 rules give up to 200 requests. The main savings are the applicability regexes and the cache.
- **Examples in another language.** In shared sets the examples are written in Java, although the set includes other languages. How much this lowers the quality on a small model is not checked.

## 8. Open questions

1. Which language is the linter itself written in?
2. What runs the model (Ollama, llama.cpp, other), and which model exactly?
3. Where does the linter run: pre-commit, CI, by hand from a terminal?
4. In what form are the findings reported: text in the terminal, JSON, SARIF, PR comments?
5. Does `severity: error` block a commit or a build?
6. Which `scope` values does the first version support? All 10 start rules use `method`.

## 9. State now

- The config format is agreed; the example with 10 rules is in [smartsa.example.yaml](smartsa.example.yaml).
- The example is checked for form only: the YAML parses, the fields are uniform, the regexes compile, the example quotes are in their code.
- No rule has run on a model yet. Rule texts and the `not_violation` bounds will need tuning after the first runs.

## 10. Proposed order of work

1. Config loader with a strict schema check.
2. Build the prompt from the template and the rule; call the model; parse the answer and post-check the quote.
3. Self-check of the rules on their examples — the first quality measurement without real code.
4. Cut methods out of a file, then out of a diff.
5. Pick rules by regular expressions and paths.
6. Run the 10 rules on a real repository, label 50–100 findings by hand, tune the rule texts.
7. Cache, suppression in code, output format.
8. Grow the rule set; then the postponed items of section 6.
