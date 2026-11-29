## Why

In v1 every rule lives in the project's `smartsa.yaml`, copied from `docs/smartsa.example.yaml` (option A of `docs/architecture/rule-sources.page.yaml`), a PoC simplification. The file is large, settings and rules are mixed, a new smartsa version does not improve a project's old copy of a rule, and a team cannot share its rules. The user wants the usual linter scheme (as in Ruff and Semgrep): say where to find rules, then which rules to turn on.

Owner's decision, 2026-11-29: the owner approved this scheme at the change start («Без остановок» on the start brief that listed every choice below) and approved its CLI mock («Да, делай»). It replaces the decision of 2026-11-28 "Rules in v1: every rule lives in the project's smartsa.yaml … no built-in catalog, no rule layers" (`docs/design-progress.md`, option A of `docs/architecture/rule-sources.page.yaml`), decision 3 of `docs/smartsa-spec.md` ("One YAML config of three parts: settings, prompt_template, rules") and the rule field `enabled`.

## What Changes

- Settings and rules live in different files: `smartsa.yaml` holds settings only (and, when wanted, its own `prompt_template`); each rule lives in its own rule file.
- Available rules: the 10 start rules built into the binary, plus the rule files found under every folder or file that `settings.rule_paths` names (a list, default empty; env `SMARTSA_RULE_PATHS`; a repeatable `--rule-path <PATH>` flag that replaces the list for the run). A folder is read with its subfolders; every `*.yaml` and `*.yml` file in it is one rule. A relative path is taken from the folder of the run.
- One rule, one file: the file holds today's rule fields without `enabled`; its `id` must equal the file name without the extension.
- Rule ids: one or more capital letters (the group) and two or more digits (`N01`, `P01`, `TEAM12`). A team picks letters no built-in group uses; the built-in groups are N, D, L, C, U, S and T.
- No rule is on by default. `settings.rules` (a list, default empty; env `SMARTSA_RULES`) turns rules on one by one by id or by prefix: `rules: [N, S01, P]` turns on every rule whose id starts with `N`, the rule `S01` and every rule whose id starts with `P`.
- `--rule <ID>` (repeat; an id or a prefix) replaces `settings.rules` for one run; `--skip-rule <ID>` (repeat; an id or a prefix) turns matching rules off for one run.
- Checks, each exit 2 with an error and a hint: an id or prefix in `rules`, `--rule` or `--skip-rule` that matches no available rule; one id in two rule files (built-in and external, or two external ones), naming both files; a rule file whose id and file name differ, or whose fields are missing, unknown or bad; a rule path that does not exist; the old form, a list of rule bodies under the top-level `rules` key, with a hint that rules now go into rule files and are turned on by `settings.rules`.
- A run with no rule turned on exits 0 and adds one note on the error stream that names `settings.rules`; the check run still writes its report with no findings and the dry run its header and summary.
- The prompt template is built in; a top-level `prompt_template` in `smartsa.yaml` replaces it.
- `--print-config` shows `settings.rules` and `settings.rule_paths` with their layer, then each turned-on rule with the file it came from (`built-in N01.yaml` or the path of the external file); rule fields are no longer changed by `--set` or environment variables.
- `smartsa.yaml` is still required in the folder of the run unless `-c`/`SMARTSA_CONFIG` names another one, which replaces it; the built-in defaults always stay below; a list value from a higher layer replaces the lower one whole.
- `docs/smartsa.example.yaml` becomes a short settings example that turns on all 10 start rules; the rule texts move to the built-in rule files.

Current stage: PoC. Target stage: PoC.
Scope: built-in rules, rule paths, turning rules on by id and prefix, the split of settings from rule files, the checks, the rule source in `--print-config`.
Acceptance bar: `rules: [N01]` with no rule path runs the built-in N01; `rules: [N]` runs every N rule; a rule from a `--rule-path` folder runs when named; an unknown id and a duplicate id each exit 2 with a clear error; `--print-config` names each rule's file; the tests prove each case.
Out of scope: new rules; named rule sets; a personal file in `~/.config/smartsa/`; rule files from a URL; `extend_` keys that add to a lower layer's list; a command that lists the available rules; changing one field of a built-in rule from the project.
Interface: CLI.

## Capabilities

### Modified Capabilities

- `settings`: `smartsa.yaml` holds settings only; new keys `settings.rule_paths` and `settings.rules`; the built-in prompt template; rule files, their checks and the checks on ids; the merged view names each rule's file.
- `start-rules`: the 10 start rules are built in; the example settings file turns them on.
- `lint-cli`: `--rule-path`; `--rule` and `--skip-rule` take ids and prefixes; the note for a run with no rule on.
- `code-pieces`: a rule is paired only when it is turned on; the `enabled` field is gone.

## Impact

- `components/config-loader` (rule files, built-in rules, rule ids), `components/command-line` (flags, the no-rule note), `components/rule-selector` (no `enabled`, no id filter of its own).
- `docs/smartsa.example.yaml` splits into a settings example and built-in rule files.
- `docs/design-progress.md`, `docs/smartsa-spec.md`, `docs/architecture/rule-sources.page.yaml`, `docs/architecture/cli-io.page.yaml`, `docs/architecture/smartsa-cli.page.yaml`, `docs/modules/{config-loader,rule-selector,command-line}/overview.page.yaml`, the settings fixtures of every test level, E2E samples and their settings files.

## Settled points

Every open point of the filed proposal, settled at explore with no gate picked:

- Flags: `--rule-path <PATH>`, `--rule <ID>`, `--skip-rule <ID>` (each takes an id or a prefix), each repeatable, no short form.
- Keys: `settings.rule_paths` and `settings.rules`, lists of strings, default empty; env `SMARTSA_RULE_PATHS` and `SMARTSA_RULES` read as YAML.
- Rule file: one YAML file per rule, today's rule fields without `enabled`, named `<id>.yaml` or `<id>.yml`.
- Ids: capital letters + digits; a prefix selects every id that starts with it; teams pick letters no built-in group uses.
- Folders: subfolders too; only `*.yaml` and `*.yml` files are read.
- Settings files: `-c` replaces `./smartsa.yaml`; the defaults stay below; a list is replaced whole; no `extend_` key now.
- Built-in rules are embedded in the binary; no list command now: `--print-config` shows the turned-on rules and their files.
- `prompt_template`: built in, replaced by a top-level key in `smartsa.yaml`.
- The old form with rule bodies in `smartsa.yaml` is refused with a hint.
- No rule on: exit 0, the usual empty report or dry-run header and summary, and a note on the error stream.

## Release

SemVer: MINOR — new behavior; the 0.x line allows moving rules out of `smartsa.yaml`.
Target version: 0.8.0 (main moved to 0.7.0 while this change ran).
