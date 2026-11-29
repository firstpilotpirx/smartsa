## Context

See proposal.md for the why. A run goes settings → changed files → pieces (code-cutter, tree-sitter per code language) → pairs of a piece and a rule (rule-selector) → check items → one prompt per pair (rule-checker) → report. The rule fit already runs five cheap filters per language set (languages, paths, name, body and skip regexes) plus scope, size and commit message. Measured on the Java start-rule samples with the example settings: 68 pairs, 72 model calls, 32 pieces, 5 files; C06 gives 25 pairs (no filter) and C01 gives 22 (a regex that matches any two-argument call).

## Goals / Non-Goals

**Goals:**
- Fewer pairs from two new deterministic filters, with no planted sample or near miss lost in any of the five languages.
- The user sees what the filters cut.
- A per-change set and a nightly set in one settings file.

**Non-Goals:**
- Smaller pieces (an if, a loop, a block) as the unit the model sees: more pieces mean more calls and less context.
- Narrowing the other start rules' regexes; tuning prompts (the peer change `start-rules-near-miss-precision` owns the C01 and L01 prompts).
- A model-based pre-filter.

## Decisions

| Question | Chosen | Why | Rejected |
|---|---|---|---|
| Where node kinds come from | code-cutter walks each parsed file once and lists `(NodeKind, line)` for every matching node outside comments and strings; a piece takes the kinds whose node starts within its line range; config pieces get none | one walk per file; one rule for method, class, file, change and diff pieces | a walk per piece; a regex over the text (sees comments and strings) |
| Node kind names | `branch`, `loop`, `throw`, `catch`, `call_with_two_names` (`NodeKind` enum in code-cutter, sent as strings) | the kinds the start rules and catalog rules need; neutral across five languages | grammar node names in rule files (five spellings per idea) |
| Grammar mapping | a new `Grammar` field `node_kinds: &[(&str, NodeKind)]` for plain node kinds, plus `call_kind: fn(Node, &[u8]) -> Option<NodeKind>` for calls (Go `panic` → throw, `recover` → catch; Rust `panic!` macro → throw; any call or object creation with ≥ 2 identifier arguments → call_with_two_names) | the grammar files already hold all per-language knowledge | a central match on language ids |
| Per-language plain kinds | Java: `if_statement`, `switch_expression`, `ternary_expression` → branch; `for_statement`, `enhanced_for_statement`, `while_statement`, `do_statement` → loop; `throw_statement` → throw; `catch_clause` → catch. Go: `if_statement`, `expression_switch_statement`, `type_switch_statement`, `select_statement` → branch; `for_statement` → loop. Python: `if_statement`, `conditional_expression`, `match_statement` → branch; `for_statement`, `while_statement` → loop; `raise_statement` → throw; `except_clause` → catch. TypeScript: `if_statement`, `switch_statement`, `ternary_expression` → branch; `for_statement`, `for_in_statement`, `while_statement`, `do_statement` → loop; `throw_statement` → throw; `catch_clause` → catch. Rust: `if_expression`, `match_expression` → branch; `for_expression`, `while_expression`, `loop_expression` → loop | the grammar node names of the pinned tree-sitter crates; each is checked by a unit test per language | |
| Call nodes | Java `method_invocation`, `object_creation_expression`; Go `call_expression`; Python `call`; TypeScript `call_expression`, `new_expression`; Rust `call_expression`, `macro_invocation` (for `panic!`); arguments = the named children of the arguments node that are `identifier` (Python, TS, Go, Rust, Java) | covers calls and `new X(a, b)`; a declaration's parameter list is no call node | counting all arguments (a literal cannot be swapped by meaning) |
| Repeated lines | rule-selector, from the piece text: each line trimmed, names → `a`, numbers → `0`, string and char literals → `"`, inner blanks dropped; a line with < 2 names or < 6 signs counts for nothing; repeated when two lines share a shape and differ in text | language-neutral, no tree needed, pure function of the text | in code-cutter (it needs no grammar) |
| Rule file fields | language set fields `repeated_lines: bool` and `node_kinds: null \| [kind, …]`, both required like every field; an unknown kind fails with the list of kinds | the rule file names every field (settings spec) | defaults for missing fields (the format has none) |
| Fit order | the new filters run after the regexes, so the cheap checks go first; `node_kinds` = any of the listed kinds | "one of them" is what a rule needs (L05: a log call or a throw) | all listed kinds |
| Skipped pairs | `SelectRules` returns pairs and a per-rule skipped count: a piece where `applies` (scope and language) holds but `fits` does not; the dry-run listing prints `skipped by filters` lines `  C06  23` in rule order after the file blocks, and adds `· N skipped` to the summary | spec; shows the cost a filter saved | a line per skipped pair (floods the output) |
| Rule sets | settings keys `rule_sets: {name: [entry, …]}` (default `{}`) and `rule_set: null \| name`; option `--rule-set <NAME>`, env `SMARTSA_RULE_SET`; config-loader resolves the turned-on rules from `rule_sets[rule_set]` when set, else `rules`; `--rule`/`--skip-rule` keep working on top | one file; the four layers as for every key; the merged view shows where `rule_set` came from | two settings files (`--config` replaces the whole file, every setting copied) |
| Start rule filters | C06: `repeated_lines: true` in every set; C01: `body_regex: null`, `node_kinds: [call_with_two_names]` in every set; L01 Java/TS/Python: `body_regex: null`, `node_kinds: [throw]`; Go and Rust L01 keep their regexes (error values are calls, not nodes); every other set gets `repeated_lines: false`, `node_kinds: null` | each picks every planted sample and near miss (checked by the start-rules E2E) | |
| Release | MINOR, 0.14.0 | new fields, key and option | |

### Test level per scenario

Unit tests also cover the repeated-lines shape, each grammar's node kinds, the skipped count and the rule-set resolution.

| Requirement | Scenario | Level |
|---|---|---|
| A rule fits a piece only when every filter passes | A disabled rule is not paired | E2E (existing, unchanged) |
| A rule fits a piece only when every filter passes | A rule of another language set is not paired | existing level, unchanged |
| A rule fits a piece only when every filter passes | A rule outside its paths is not paired | existing level, unchanged |
| A rule fits a piece only when every filter passes | A piece outside the size limit is not paired | existing level, unchanged |
| A rule fits a piece only when every filter passes | The name regex picks the method | existing level, unchanged |
| A rule fits a piece only when every filter passes | The body regex picks the method | rule-selector slice (existing, unchanged) |
| A rule fits a piece only when every filter passes | A rule that needs a message is not paired without one | existing level, unchanged |
| A rule fits a piece only when every filter passes | A node kind picks the method | E2E (`code_pieces.feature`) |
| Repeated lines of a piece | Repeated lines pick the method | rule-selector slice |
| Repeated lines of a piece | Two equal lines are not repeated lines | rule-selector slice |
| Repeated lines of a piece | Short lines are not repeated lines | rule-selector slice |
| Node kinds of a piece | Each language gives each node kind | E2E (`code_pieces.feature`) |
| Branch, loop, throw and catch nodes | A word in a comment is no node | code-cutter component |
| Calls with two plain names | A call with one plain name is not a call with two names | code-cutter component |
| Dry run output | The pairs and the call count are listed | command-line slice + E2E (existing, summary text updated) |
| Dry run output | Nothing changed | command-line slice + E2E (existing, summary text updated) |
| Dry run output | The skipped pairs are counted per rule | command-line slice |
| Rules chosen for the run | Only the named rule runs | E2E (existing, unchanged) |
| Rules chosen for the run | A skipped rule does not run | existing level, unchanged |
| Rules chosen for the run | A named prefix runs its group | E2E (existing, unchanged) |
| Rules chosen for the run | A chosen rule set runs its rules | E2E (`code_pieces.feature`) |
| Rule file format | A missing rule field fails | config-loader slice + component (existing, unchanged) |
| Rule file format | A bad rule value fails | config-loader slice + component (existing, unchanged) |
| Rule file format | A language in two sets fails | config-loader slice + component (existing, unchanged) |
| Rule file format | A two-file rule of another scope fails | existing level, unchanged |
| Rule file format | Pair paths in a one-piece rule fail | existing level, unchanged |
| Rule file format | A rule file with no needs-message field fails | config-loader component (existing, unchanged) |
| Rule file format | A rule file with no repeated-lines field fails | config-loader component |
| Rule file format | An unknown node kind fails | config-loader component |
| Turning rules on | A built-in rule is turned on by its id | config-loader component + E2E (existing, unchanged) |
| Turning rules on | A prefix turns on a group | config-loader component (existing, unchanged) |
| Turning rules on | An unknown entry fails | config-loader slice + component (existing, unchanged) |
| Turning rules on | A chosen rule set turns on its rules | config-loader component |
| Turning rules on | An unknown rule set fails | config-loader component |
| Each rule reaches its pieces | Each language's samples reach the model with their rules | E2E (`start_rules.feature`, existing, run with the new filters) |
| Each rule reaches its pieces | The Java samples need at most 40 calls | E2E (`start_rules.feature`) |

Measured goal on the Java samples: C06 25 → 2 pairs (palletFootprint, shelfFootprint), C01 22 → about 8, total model calls 72 → at most 40 (the start-rules E2E checks the dry run summary).

## Interface mock

[mock/rule-prefilters.page.yaml](mock/rule-prefilters.page.yaml) — the dry run with the skipped lines and summary, the rule set in the settings file and the merged view, and the new language set fields.

## Risks / Trade-offs

- [A node or shape filter drops a real violation outside the samples] → only C06, C01 and L01 change; the dry run shows the skipped count so a user sees what is cut; the old regex stays for Go and Rust L01.
- [Grammar node names differ in the pinned crate versions] → one unit test per language and kind on a real parse.
- [Every user rule file breaks on the two new required fields] → the error names the missing field and the file, as for `needs_message`; all fixtures and built-in files are updated here.
- [Merge overlap with `start-rules-near-miss-precision` in `C01.yaml` and `L01.yaml`] → that change edits prompts and examples only; this one edits the filter lines of each language set; the later merge keeps both.

## Migration Plan

User rule files add `repeated_lines: false` and `node_kinds: null` to each language set. No settings change is needed; `rule_sets` and `rule_set` are optional with defaults.

## Open Questions

None.
