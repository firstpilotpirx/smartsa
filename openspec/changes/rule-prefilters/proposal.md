## Why

smartsa sends every turned-on rule to the model for every piece that passes the rule's filters. With the reasoning model (`qwen3-30b-a3b-thinking-2507-mlx`) one call takes about 40–70 seconds. The fifteen start rules on the small Java sample set already take 72 calls; with about 100 rules, a commit that touches 5 methods would need hundreds of calls, many hours. The owner chose the slow reasoning model for precision, because a false finding is very bad for a linter; so the number of calls must drop, not the model's quality.

Each language set of a rule already holds cheap deterministic filters: languages, path globs, a name regex, a body regex and a skip regex. But two start rules pass almost every method: C06 (copy-paste with an incomplete replacement) has no filter at all, and the C01 body regex (swapped arguments) matches any call with two arguments, even one in a comment: a regex cannot tell code from a comment or a string. On the Java samples they give 47 of the 68 pairs. The user also cannot see what the filters cut, and has no named way to keep a small rule set for every change and the full set for a nightly run.

## What Changes

- A language set gets a new filter, repeated lines: when on, the rule fits only a piece that has two lines of the same shape (the same text once names, numbers and strings are blanked) that are not the same text. C06 turns it on.
- A language set gets a second new filter, node kinds: a list of syntax node kinds, read from the piece's syntax tree, of which the piece must hold one: `branch` (if, switch, match, conditional expression), `loop`, `throw` (throw, raise, panic), `catch` (try-catch, except, recover) and `call_with_two_names` (a call with at least two plain names among its arguments). Unlike a regex, it does not fire on a word in a comment or a string.
- C01 replaces its body regex with the node kind `call_with_two_names`; L01 for Java, TypeScript and Python replaces `\b(throw|raise)\b` with the node kind `throw`.
- The dry run ends with the number of pairs each rule's filters skipped: pieces of the rule's scope and language that a filter (size, message, paths, name, body, skip, repeated lines, node kinds) turned away.
- The settings file gets named rule sets (`settings.rule_sets`), and a run picks one with `--rule-set <name>` (or `settings.rule_set`) in place of `settings.rules`; the per-change and nightly sets live in one settings file.
- **BREAKING** for user rule files: every language set must hold the new `repeated_lines` and `node_kinds` fields (`false` and `null` keep the old behaviour); a rule file without them fails with an error naming the field, as other missing fields do.

Current stage: PoC. Target stage: PoC.
Scope: the repeated-lines filter, the node-kinds filter for the five code languages, the new C01, C06 and L01 filters, the dry-run count of skipped pairs, named rule sets with `--rule-set`.
Acceptance bar: on the sample sets of all five languages every planted sample and every near miss still reaches the model with its rule; on the Java sample set the model calls drop from 72 to at most 40; every automated test passes.
Out of scope: tuning rule prompts; new rules; a model-based pre-filter; narrowing the other start rules' filters.
Interface: CLI (dry-run output, `--rule-set` flag, settings and rule files).

## Capabilities

### Modified Capabilities

- `code-pieces`: the repeated-lines and node-kinds filters in the rule fit; the node kinds each piece holds; the dry run counts the skipped pairs per rule; a named rule set chooses the run's rules.
- `settings`: the rule file format holds the repeated-lines and node-kinds fields; the settings file holds named rule sets and the set to use.
- `start-rules`: C06 needs repeated lines, C01 a call with two plain names and L01 (Java, TypeScript, Python) a throw node, still reaching every planted sample and near miss.

## Impact

- Rule file format and loader, settings and the `--rule-set` flag (`components/config-loader`, `components/command-line`).
- Node kinds per piece from the syntax tree (`components/code-cutter`).
- Rule fit and skipped-pair count (`components/rule-selector`), the dry-run listing (`components/command-line`, `components/report-writer` if it writes the listing).
- Built-in rule files `C01.yaml`, `C06.yaml`, `L01.yaml` and every rule file (new fields), test fixtures with rule files.
- `docs/rule-catalog.md`, `docs/smartsa-spec.md`, `docs/smartsa.example.yaml`.

## Release

SemVer: MINOR — two new rule file fields, a new settings key and flag, fewer model calls.
Target version: 0.14.0.
