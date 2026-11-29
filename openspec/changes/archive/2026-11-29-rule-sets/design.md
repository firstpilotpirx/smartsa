## Context

The owner approved this scheme on 2026-11-29 (start brief and CLI mock); it replaces the 2026-11-28 decision "Rules in v1" of `docs/design-progress.md`, decision 3 of `docs/smartsa-spec.md` and the rule field `enabled` shown on the accepted L3/L4 pages; group 5 updates those documents.


Today every rule body lives in `smartsa.yaml` (option A of `docs/architecture/rule-sources.page.yaml`). The config loader merges four layers key by key; the top-level `rules` list is keyed by rule id, so the environment (`SMARTSA_RULES__<ID>__<FIELD>`) and `--set rules.<ID>.<field>` reach any rule field. Each rule has `enabled`; the rule selector drops disabled rules and applies `--rule`/`--skip-rule` by exact id.

This change moves rule bodies into one file per rule: ten built-in files inside the binary plus files under the folders `settings.rule_paths` names. `settings.rules` turns rules on by id or prefix. The settings layers stay as they are for settings; rules no longer take part in them.

## Goals / Non-Goals

**Goals:**
- Settings and rule texts in different files; the ten start rules built in.
- Rules turned on by id or prefix, from settings, environment and `--rule`; turned off for a run by `--skip-rule`.
- Clear exit-2 errors for an unknown id or prefix, a duplicate id, a bad rule file, a missing rule path and the old form.
- `--print-config` names each turned-on rule's file.

**Non-Goals:**
- New rules, named rule sets, a personal settings file, rule files from a URL, `extend_` keys, a rule list command, changing one field of a built-in rule from the project.

## Decisions

| Question | Chosen | Why | Rejected |
|---|---|---|---|
| Where `rules` and `rule_paths` live | under `settings:` as `settings.rules` and `settings.rule_paths`, lists of strings, default `[]` | they reuse the settings layers as they are: env `SMARTSA_RULES` / `SMARTSA_RULE_PATHS`, `--set`, the view with its origin, and a list replaced whole | top-level keys, which need a special case in every layer |
| `--rule` | a named flag of the flags layer that sets `settings.rules` to the list of its values, as `--exclude` does for `settings.exclude_paths` | one mechanism; the view shows `from --rule`; "replaces the settings list for the run" falls out of the layer order | a separate `only_rules` filter |
| `--rule-path` | a named flag that sets `settings.rule_paths` the same way | as above | a list joined with the file's |
| `--skip-rule` | stays a request field; the loader removes the rules it matches from the turned-on set | it is a filter, not a value of a key | a `settings.skip_rules` key nobody asked for |
| Where the on set is resolved | in the config loader: available rules → match each `settings.rules` entry → remove `--skip-rule` matches → `Config.rules` holds only turned-on rules | the loader alone knows every id and the origin of each entry, so unknown-entry errors name their layer | prefix matching in the rule selector |
| The rule selector | loses `enabled` and its own `only_rules`/`skip_rules` filter; it pairs every rule it is given | the loader hands it only turned-on rules; two filters would drift | keeping `enabled: true` as dead data |
| Id form and prefix | `^[A-Z]+[0-9]{2,}$`; an entry is a full id when it equals one, else a prefix that must match ≥ 1 available id by `starts_with` | as Ruff's `select`; `N` and `N0` both work | a separate prefix syntax like `N*` |
| Rule file format | the rule entry of today minus `enabled`, `id` included; file stem must equal `id` | short, and the file name finds the rule | many rules per file |
| Folder reading | recursive walk with `std::fs`, files ending in `.yaml`/`.yml`, sorted by path; a path to a file reads that file | no new dependency; a stable order | `walkdir` or `glob` crates |
| Built-in rules | ten files under `components/config-loader/rules/<ID>.yaml`, embedded with `include_str!`; origin shown as `built-in <ID>.yaml` | the binary carries them; one source for the text | generated Rust |
| Order of `Config.rules` | built-in rules in the start-rule order (N01, D01, L01, L05, C01, C06, U02, S01, S03, T02), then external rules in path order | keeps today's order for the start rules, so reports and dry runs do not reorder | sort by id |
| Duplicate id | error naming the id and both files; checked over all available rules, on or not | the user learns of a clash before turning the rule on | checking only turned-on rules |
| Prompt template | `components/config-loader/rules/prompt_template.txt` embedded; the defaults layer gives `prompt_template` from it; a top-level `prompt_template` in the file beats it | as for any setting: view shows `from default` or the file | required in every file |
| Old form | a top-level `rules` key in the settings file is refused with `OldRulesForm` and a hint naming `settings.rule_paths` and `settings.rules` | one format; a clear way out | reading both |
| Rule fields from env and `--set` | gone: `SMARTSA_RULES__…` and `rules.<id>.…` are unknown keys; this replaces the rows of `docs/architecture/cli-io.page.yaml` that show `SMARTSA_RULES__N01__ENABLED`, `--set rules.N01.enabled=false`, "--set for any key, rules too" and "a rule in --set and in the environment is found by its id", which group 5 rewrites | a rule's text lives in one file; the value's origin stays one file | keeping them as a fourth layer over rule files |
| No rule on | the run goes on as usual with no pair (the report with no findings, or the dry-run header and summary, as "The full run" and "Dry run output" say), plus `note: no rule is on; turn rules on with settings.rules, e.g. rules: [N01] or rules: [N]` on stderr; exit 0 | a fresh project is not broken | exit 2 |
| Missing `smartsa.yaml` | still exit 2 | not asked to change | running on defaults |
| `-c` | replaces `./smartsa.yaml` (today's behavior, now in the spec) | as Ruff | layering both files |

### Load flow

```
defaults ─┐
file ─────┼─ merge key by key ─► decode settings ─► rule_paths ─► read rule files ─► decode + check each rule
env ──────┤                                                     (built-in + external)      │
flags ────┘                                                                               ▼
                                     settings.rules ─► match ids/prefixes ─► minus --skip-rule ─► Config.rules
```

- A new core port `RuleFiles` returns the rule files of the built-in set and of the given paths: `(origin, text)` pairs. Adapters: `adapters/secondary/rule_files/built_in/` (embedded) and `adapters/secondary/rule_files/fs/` (folder walk).
- `Origin` gains `BuiltInRule(String)` (shown `built-in N01.yaml`) and `RuleFile(String)` (shown as the path as the user wrote it, joined with the file's path inside it).
- Each rule file is parsed with the existing YAML parser, flattened under `rules.<id>` with its rule-file origin, and decoded with the existing rule decoder; decode errors map to the rule file as their origin, as layer errors do today.
- `Loaded.entries` holds the settings entries and the entries of turned-on rules, so `print_merged` prints rule fields with their file origin unchanged except for dropping `enabled` from `RULE_ORDER`.
- `ConfigError` gains `RuleIdClash { id, first, second }`, `RuleIdMismatch { file, id, stem }`, `BadRuleId { file, id }`, `RulePathNotFound { path, origin }`, `OldRulesForm { origin }`; `UnknownRuleId` gains the entry's origin and lists the available ids.
- `Value::flatten`/`unflatten` lose the top-level `rules` special case: the settings tree has no rules; rule files are flattened under their own prefix.
- `EnvLayer` loses the `RULES__<ID>` branch: `SMARTSA_RULES` is now the settings key `rules`.

## Test levels

| Spec scenario | Level |
|---|---|
| settings · A list is set as YAML | slice, component (config-loader), as today |
| settings · The turned-on rules come from the environment | slice, component (config-loader) |
| settings · An unknown environment key fails | slice, component (config-loader), as today |
| settings · A rule field cannot be set from the environment | slice, component (config-loader) |
| settings · Another settings file is used | component (config-loader), E2E, as today |
| settings · A named settings file replaces the one in the folder | component (config-loader) |
| settings · A missing settings file fails | component (config-loader), E2E, as today |
| settings · An unknown key fails | slice, component (config-loader), as today |
| settings · A bad value fails | slice, component (config-loader) |
| settings · Rules inside the settings file fail | slice, component (config-loader) |
| settings · The example file passes the check | component (config-loader), E2E, as today |
| settings · Each value shows its layer | slice, component (config-loader), E2E, as today |
| settings · Each rule shows its file | component (config-loader), E2E |
| settings · A rule from a rule path folder runs | component (config-loader) |
| settings · A missing rule path fails | component (config-loader) |
| settings · A missing rule field fails | slice, component (config-loader) |
| settings · A bad rule value fails | slice, component (config-loader) |
| settings · A language in two sets fails | slice, component (config-loader) |
| settings · An id that differs from the file name fails | component (config-loader) |
| settings · An external rule with a built-in id fails | component (config-loader) |
| settings · Two external rules with one id fail | component (config-loader) |
| settings · A built-in rule is turned on by its id | component (config-loader), E2E |
| settings · A prefix turns on a group | component (config-loader) |
| settings · An unknown entry fails | slice, component (config-loader) |
| settings · The built-in prompt template is used | slice, component (config-loader) |
| settings · The settings file replaces the prompt template | slice, component (config-loader) |
| lint-cli · An unknown option fails / A bad option value fails | slice, component (command-line), E2E, as today |
| lint-cli · An unknown rule id fails | slice, component (command-line) |
| lint-cli · An unknown skipped rule fails | slice, component (command-line) |
| lint-cli · A rule path from the command line is used | E2E |
| lint-cli · No rule on is not an error | component (command-line), E2E |
| code-pieces · A disabled rule is not paired (a rule the settings do not turn on) | E2E |
| code-pieces · A rule of another language set is not paired | slice (rule-selector), as today |
| code-pieces · A rule outside its paths is not paired | slice (rule-selector), as today |
| code-pieces · A piece outside the size limit is not paired | slice (rule-selector), as today |
| code-pieces · The name regex picks the method | slice (rule-selector), as today |
| code-pieces · The body regex picks the method | slice (rule-selector), as today |
| code-pieces · Only the named rule runs / A skipped rule does not run | E2E (moved from the rule-selector slice, which no longer filters by id) |
| code-pieces · A named prefix runs its group | E2E |
| start-rules · Each language's samples are reported | E2E, as today, with the example settings file that turns on the built-in rules |
| start-rules · Each language's samples reach the model with their rules | E2E, as today |
| start-rules · A start rule runs with no rule path | E2E |

The slice level of config-loader fakes the rule files with an in-memory `RuleFiles` (built-in set plus named files); the component level writes real folders in a temp dir. Unit tests cover id matching, prefix resolution, the order of `Config.rules`, the folder walk and every new `ConfigError` text.

## Interface mock

[rule-sets.page.yaml](mock/rule-sets.page.yaml) — the settings file, a rule file, `--print-config`, every new error, the no-rule note and the help's Rules section.

## Risks / Trade-offs

- [Every test fixture with rule bodies breaks at once] → one task group moves every fixture to rule files before the code switches; fixtures use invented rules with ids like `P01`, `Q01`.
- [Peers edit `docs/smartsa.example.yaml` (piece-context, start-rules-near-miss-precision)] → the one merged second moves their edits: a rule prompt edit goes into `components/config-loader/rules/<ID>.yaml`, a prompt-template edit into `rules/prompt_template.txt`; peers are told.
- [Teams pick a built-in group letter by mistake] → the duplicate-id error names both files and the hint lists the built-in groups.
- [Changing a field of a built-in rule is no longer possible] → copy the file under a new id; out of scope to do better now.

## Migration Plan

A project moves each rule body of its old `smartsa.yaml` into `<rule path>/<ID>.yaml` (dropping `enabled`), keeps the start rules it used as ids in `settings.rules`, and adds `settings.rule_paths`. The old-form error says so. Version 0.8.0.

## Open Questions

None.
