# Spec: Smart Static Analyzer (SmartSA)

Date: 2026-11-28. Status: a draft after the first discussion; no code yet.

Project name: **Smart Static Analyzer**; short name and command: `smartsa`. The short form `ssa` is not used, because it already means Static Single Assignment.

Related files:

- [smartsa.example.yaml](smartsa.example.yaml) — an example settings file that turns on the 35 base rules and names the chosen model.
- [config-loader rules](../smartsa/smartsa/components/config-loader/rules/) — the 35 built-in base rules, one rule file each, and the built-in prompt, change prompt and pair prompt templates.
- [rule-catalog.md](rule-catalog.md) — the catalog of candidate rules (short statements, not ready prompts).

## 1. Goal

A linter that checks code against rules that cannot be described formally: whether a name matches the behavior, docs match the code, a message matches its condition, what the arguments mean, units of measurement and the like. It adds to regular linters and static analyzers; it does not replace them.

A local reasoning model of about 30B parameters (3B active) does the check.

## 2. Decisions taken

1. **One rule and one piece of code per model call.** A whole PR with a set of rules is never sent in one request. A two-file rule (`pair: tested_code`) gets two pieces in one call: the test and the method it tests. Code finds the tested method, never the model (the owner's decision, 2026-11-29).
2. **Everything in English**: the prompt template, the rule texts, the examples, the model's answers.
3. **Settings and rules live in different files** (2026-11-29). `smartsa.yaml` holds `settings` and, when wanted, its own `prompt_template`, `change_prompt_template` and `pair_prompt_template`. Each rule lives in its own rule file. The 35 base rules and the three prompt templates are built into the binary; `settings.rule_paths` adds more rule files; `settings.rules` turns rules on by id or prefix.
4. **Every rule has the same set of fields.** An unused field is `null`.
5. **Regular expressions on the name and on the text of the piece decide whether a rule applies.** The rule format has no AST queries.
6. **Language differences go into `language_sets`**: the meaning of a rule is written once; the regexes, paths and examples are given per set of languages. Within one rule, a language belongs to one set only.
7. **No external reference.** Glossary, invariants and project conventions are written straight into the rule text.
8. **No `confidence` field.** A rule's reliability is not stored in its description.
9. **Start with the 35 Java base rules** agreed on the board [Базовый набор правил](discussions/2026-11-29-java-base-rules/board.yaml) (2026-11-29): each holds only what deterministic linters (SonarQube, PMD, SpotBugs, Error Prone, Checkstyle) miss. Naming N01, N03, N04, N06, N12, N14, N13, N09, N19; docs D01; messages L05, L06; calls C06, C01; errors E03; units U02, U03; security S01, S03, S10; order P08, P03; Spring and JPA J12, J13, J16; tests T17 (two-file), T01; change X01, X05, X08; config K14, K01; DDD DD04, DD01, DD03. The broad rules N04, N13, C01, P03, X05, S03, DD01, DD03 and X01 are warnings. N01, D01, L05, C01, C06, U02, S01, S03, T17 and X01 keep their Go, Rust, Python and TypeScript sets; the other rules are Java only. The former start rules L01 (merged into L05), T02 (merged into T17), K06 and K09 (covered by Maven Enforcer, cargo-deny, hadolint and Sonar) are removed.
10. **The chosen model is `qwen3-30b-a3b-thinking-2507-mlx` in LM Studio** (`http://127.0.0.1:1234/v1`, 2026-11-29): slow, about 68 s per call, but it finds the most violations. The 14B coder and 7B models are kept for comparison only. [smartsa.example.yaml](smartsa.example.yaml) names it.

## 3. Config format

Two kinds of files:

- **The settings file** `smartsa.yaml` holds `settings` (§ 3.1) and may hold `prompt_template`, `change_prompt_template` and `pair_prompt_template` (§ 3.2). It holds no rule bodies: a top-level `rules` list, the form of earlier versions, fails the run with a hint. The reference is [smartsa.example.yaml](smartsa.example.yaml).
- **A rule file** holds one rule (§ 3.3). Its name is the rule id plus `.yaml` or `.yml`. The built-in rule files are in [config-loader/rules](../smartsa/smartsa/components/config-loader/rules/).

The available rules are the built-in ones and the rule files under every path of `settings.rule_paths`. A path is a folder or a file; a relative path is taken from the folder of the run; a folder is read with its subfolders, and only `*.yaml` and `*.yml` files are read. A missing path fails the run. Two rule files with one id fail the run.

No rule is on by default. Each entry of `settings.rules` is a full id, which turns on that rule, or a prefix, which turns on every available rule whose id starts with it: `rules: [N, S01, P]`. An entry that matches no rule fails the run. `--rule` replaces the list for one run, `--rule-path` replaces `settings.rule_paths`, and `--skip-rule` turns matching rules off for one run. A run with no rule on exits 0 with a note.

### 3.1. settings

| Field | Purpose |
| --- | --- |
| `model` | Name of the local model |
| `temperature` | Temperature, 0 by default |
| `exclude_paths` | Glob patterns of files that are never checked |
| `lines` | Shared size limit of a piece: `{min, max}` lines |
| `only_changed_lines` | `true` — report a finding only if its quote falls on changed lines; a rule with `report_unchanged_lines: true` keeps its findings on unchanged lines too |
| `stats` | `true` (default) — a check run appends one JSON Lines record per fitting piece and rule to `<stats_dir>/YYYY-MM.jsonl`; `--no-stats` turns it off |
| `stats_dir` | Folder of the stats files; default `.smartsa/stats`, relative to the folder of the run |
| `rule_paths` | Folders or files of rule files, besides the built-in rules; default `[]` |
| `rules` | Rule ids or prefixes to turn on; default `[]` |

### 3.2. prompt_template

The prompt text shared by all rules. It is built into the binary; a top-level `prompt_template` in `smartsa.yaml` replaces it. The linter replaces only the known placeholders and leaves other curly braces (the JSON sample) as they are.

| Placeholder | Source |
| --- | --- |
| `{name}` | the rule's `name` |
| `{question}` | `prompt.question` |
| `{violation_if}` | the list `prompt.violation_if`, one line per item |
| `{not_violation}` | the list `prompt.not_violation`, one line per item |
| `{examples}` | the examples of the language set that holds the file's language |
| `{language}` | the language of the checked file |
| `{code}` | the checked piece of code, each line prefixed with its file line number and ` \| `; a changed line starts with `>` (`  42 \| `, `> 43 \| `). A short form keeps each line's own file line number; a package piece numbers its lines from 1 |
| `{path}` | the file path of the piece; for a package piece, its folder with a trailing `/` |
| `{package}` | the package or module of the piece (Java package, Go package, Rust module path, Python module, TypeScript file path); for a package piece, its folder's package |
| `{class}` | the chain of types holding the piece, joined by `::` for Rust and `.` for the rest |
| `{function}` | the method or function name |
| `{signature}` | the declaration without its body, annotations or decorators |
| `{scope}` | the scope of the piece: `diff`, `method`, `change`, `class`, `class_change`, `file` or `package` |
| `{lines}` | the piece's lines as `first-last` |
| `{changed_lines}` | the changed lines as runs, such as `42-44, 50` |

A fact the piece does not have is filled with an empty text.

A change piece (`scope: change`) and a class change piece (`scope: class_change`) are built from `change_prompt_template` instead. It is built into the binary too; a top-level `change_prompt_template` in `smartsa.yaml` replaces it. It takes the placeholders above, where `{code}` is the same as `{after}`, and three more:

| Placeholder | Source |
| --- | --- |
| `{before}` | the method or class before the change, written like `{code}`, with the old file's line numbers |
| `{after}` | the method or class after the change, the checked piece |
| `{message}` | the full messages of the commits that touch the file, oldest first, joined by a blank line |

A two-file rule uses the pair prompt template instead. It is also built in; a top-level `pair_prompt_template` replaces it. It takes every placeholder above for the test, and `{pair_path}`, `{pair_lines}`, `{pair_function}`, `{pair_signature}` and `{pair_code}` for the tested method. The answer may hold `"piece": 1` (the quote is from the test) or `2` (from the tested method); a missing value is 1.

The linter turns the examples into text itself: the example code with its lines numbered from 1, and under it a sample answer in the same JSON the model must return. For `verdict: violation` the answer is built from `reason` (first) and `quote`; for `verdict: ok` it is `{"violation": false}`.

### 3.3. Rule

One rule file holds one rule with every field below; an unused field is `null`. A missing or unknown field fails the run. A rule is on only when `settings.rules` turns it on.

| Field | Type | Purpose |
| --- | --- | --- |
| `id` | string | Identifier: one or more capital letters, then two or more digits (`N01`, `TEAM12`); equals the file name without its extension. The built-in groups are N, D, L, C, E, U, S, P, J, T, X, K and DD; a team picks other letters |
| `name` | string | Short name; goes into the prompt and the finding |
| `severity` | `error`, `warning`, `hint` | How important a finding is |
| `scope` | `method`, `class`, `file`, `diff`, `change`, `class_change`, `package` | Which piece of code the model gets; `change` is a changed method with its text before the change and the commit messages; `class_change` is the same for a changed outermost class; `package` is one piece per folder and code language with a changed, added, deleted or renamed file: per file, its name, then the declaration line of each outermost class and function |
| `lines` | `{min, max}` or `null` | Own size limit; `null` — the shared one from `settings` |
| `votes` | number | How many times to run the rule; the result is the majority |
| `quote_required` | bool | Whether the answer must hold a quote |
| `callee_signatures` | bool | Whether to put the signatures of called methods before the code |
| `needs_message` | bool | Whether the rule needs a commit message; with no message it does not run |
| `report_unchanged_lines` | bool | `true` keeps a finding on an unchanged line, such as a name line, when `settings.only_changed_lines` is `true`; every built-in rule has `false` |
| `pair` | `tested_code` or `null` | `tested_code` makes a two-file rule: the model gets a test and the method it tests. Needs `scope: method`; `null` — a one-piece rule |
| `prompt.question` | text | The question to the model |
| `prompt.violation_if` | list | Concrete signs of a violation |
| `prompt.not_violation` | list | Similar cases that are allowed |
| `language_sets` | list | Sets of languages, see below |

### 3.4. Language set

| Field | Purpose |
| --- | --- |
| `languages` | Languages of the set, by id: the five code languages `java`, `go`, `rust`, `python`, `typescript`, and the eight config languages `toml`, `yaml`, `json`, `xml`, `gradle`, `gomod`, `dockerfile`, `sql` |
| `paths` | Glob patterns of files; `null` — any file of these languages |
| `name_regex` | The rule runs if the method, class or package name matches |
| `body_regex` | The rule runs if the text of the piece has a match |
| `skip_if_regex` | The rule does not run if the text of the piece has a match |
| `pair_paths` | Only in a two-file rule: candidate pair files as patterns with `{dir}`, `{stem}` and `{ext}`; they replace the built-in file name conventions. `null` — the built-in ones |
| `examples` | Examples: `verdict`, `code`, `quote`, `reason` |

`body_regex` and `skip_if_regex` apply to the text of the piece together with its doc comment and annotations. If the file's language is in no set, the rule does not run for that file.

## 4. How the linter works

1. Get the diff (a PR or uncommitted changes).
2. Drop the files in `exclude_paths`; detect each file's language by its extension, or by its name when no extension names one (`Dockerfile`, `Containerfile`, `go.mod`). A config file gives only file and diff pieces.
3. Use the diff to find the changed methods and classes and cut them out whole. The model gets a whole method, not pieces of the diff.
4. For each piece, pick the rules: turned on by `settings.rules`, a matching `scope`, the language in one of the `language_sets`, `paths` match, the `lines` limit holds (a class or class change piece over it is paired in its short form — the declaration line and the first line of each direct member — when that form fits), `name_regex` and `body_regex` match, `skip_if_regex` does not, and a commit message exists when `needs_message: true`.
5. For each "piece + rule" pair, build the prompt from the template and call the model. If `votes` is above 1, call it that many times and take the majority.
6. Parse the JSON answer. Invalid JSON counts as no finding.
7. Post-check: if `quote_required: true`, the quote must appear word for word in the piece, else the finding is dropped. If `only_changed_lines: true`, the quote must fall on changed lines, unless the rule has `report_unchanged_lines: true`.
8. Report the findings: file, line, `id`, `name`, `severity`, `reason`.
9. After the report, a check run (not a dry run) appends its stats records (§ 3.1 `stats`); a write error is only a warning.

The model's answer format:

```json
{"reason": "...", "violation": true, "line": 42, "quote": "..."}
```

The reason comes first: the model checks the code against the rule, then sets `violation` from that check.

`line` is the file line number shown before the code line; a line outside the piece counts as no line, and so does a line that is not one of a short form's lines. A line-number prefix the model copies into the quote is stripped before the quote check.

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

- **More diff rules** (group X of the catalog). X01, X05 and X08 are built in with `scope: change`; the other X rules wait.
- **More kinds of two-file rules**: comparing config profiles, the second half of a paired operation (open and close, encode and decode). A test and the method it tests are done (`pair: tested_code`, T17); the field leaves room for these kinds.
- **Several violations in one piece.** The answer holds one violation now; `scope: class` and `file` will need a list.
- **More config rules** (group K of the catalog). The config rules K14 and K01 are built in; the others, a secret in any config (K03) and checks across two config files among them, wait.

## 7. Known difficulties

- **`callee_signatures`.** To add the signatures of called methods, the linter must find their declarations, which means reading imports and types. Of the 35 base rules, only one needs it (C01). An allowed simplification for the first version: look for declarations only in the same file and in the files of the diff.
- **Number of calls.** 20 changed methods and 14 rules give up to 280 requests. The main savings are the applicability regexes and the cache.
- **Examples in another language.** In shared sets the examples are written in Java, although the set includes other languages. How much this lowers the quality on a small model is not checked.

## 8. Open questions

1. Which language is the linter itself written in?
2. ~~What runs the model, and which model exactly?~~ Settled by decision 10: LM Studio with `qwen3-30b-a3b-thinking-2507-mlx`.
3. Where does the linter run: pre-commit, CI, by hand from a terminal?
4. In what form are the findings reported: text in the terminal, JSON, SARIF, PR comments?
5. Does `severity: error` block a commit or a build?
6. Which `scope` values does the first version support? The base rules use `method`, `class`, `file` (K14, K01) and `change` (X01, X05, X08).

## 9. State now

- The config format is agreed; the 35 base rules are built in, and [smartsa.example.yaml](smartsa.example.yaml) turns them on.
- The example is checked for form only: the YAML parses, the fields are uniform, the regexes compile, the example quotes are in their code.
- No rule has run on a model yet. Rule texts and the `not_violation` bounds will need tuning after the first runs.

## 10. Proposed order of work

1. Config loader with a strict schema check.
2. Build the prompt from the template and the rule; call the model; parse the answer and post-check the quote.
3. Self-check of the rules on their examples — the first quality measurement without real code.
4. Cut methods out of a file, then out of a diff.
5. Pick rules by regular expressions and paths.
6. Run the 14 rules on a real repository, label 50–100 findings by hand, tune the rule texts.
7. Cache, suppression in code, output format.
8. Grow the rule set; then the postponed items of section 6.
