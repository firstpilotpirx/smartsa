## Why

In v1 every rule lives in the project's `smartsa.yaml`, copied from `docs/smartsa.example.yaml` (option A of `docs/architecture/rule-sources.page.yaml`), a PoC simplification. The file is large, settings and rules are mixed, a new smartsa version does not improve a project's old copy of a rule, and a team cannot share its rules. The user wants the usual linter scheme (as in Ruff and Semgrep): say where to find rules, then which rules to turn on.

## What Changes

Every flag, config key and name below is a draft; the change settles them at its explore and design stages (§ Open points).

- Settings and rules live in different files: `smartsa.yaml` holds settings only; rule texts live in rule files.
- Available rules: the built-in rules inside the binary, plus rules from many folders and files named by `rule_paths` in the config or a repeatable `--rule-path` flag.
- One rule, one file, with a stable id.
- No rule is on by default. The config turns rules on one by one by id, or by group prefix like Ruff's `select`: `rules: [N, S01, P01]`.
- A flag turns rules on or off for one run: `--rule`, `--skip-rule`.
- An unknown id or prefix fails the run. The same id in two places (built-in and external, or two external files) fails the run with an error that names both files.
- `--print-config` shows each turned-on rule with the file it came from.

Current stage: PoC. Target stage: PoC.
Scope: built-in rules, rule paths, turning rules on by id and prefix, the split of settings from rule files, the checks, the rule source in `--print-config`.
Acceptance bar: `rules: [N01]` with no rule path runs the built-in N01; `rules: [N]` runs every N rule; a rule from a `--rule-path` folder runs when named; an unknown id and a duplicate id each exit 2 with a clear error; `--print-config` names each rule's file; the tests prove each case.
Out of scope: new rules; named rule sets; a personal file in `~/.config/smartsa/`; rule files from a URL.
Interface: CLI.

## Capabilities

### Modified Capabilities

- `settings`: `smartsa.yaml` holds settings only; new keys `rule_paths` and `rules`; the checks on ids.
- `start-rules`: the 10 start rules become built-in rule files.
- `lint-cli`: `--rule-path`; `--rule` and `--skip-rule` take ids and prefixes; `--print-config` shows each rule's file.

## Impact

- `components/config-loader`, `components/command-line`, the binary's embedded rules.
- `docs/smartsa.example.yaml` splits into a settings example and rule files.
- `docs/architecture/rule-sources.page.yaml`, E2E samples and their settings files.

## Open points

To settle in this change, at explore and design:

- Every new or changed flag: names, short forms, values, repeat rules (draft: `--rule-path`, `--rule`, `--skip-rule`).
- Every config key and its environment variable: names, types, defaults (draft: `rule_paths`, `rules`).
- The format of a rule file: its fields, what moves out of today's rule entry, what the file name must be.
- Rule naming: the id form (letter group + number, as today's `N01`), the group letters, how a project or team names its own rules so they do not clash with built-in ones, and whether a prefix selects a group.
- The layout of rule folders: one file per rule, subfolders or not, which files are read.
- The settings files: the built-in defaults in the binary, `smartsa.yaml` in the folder of the run, or another file by `-c/--config` (today `-c` > `SMARTSA_CONFIG` > `./smartsa.yaml`, one file is read, over the defaults). Does a file named by `-c` replace `./smartsa.yaml` or lie over it, key by key? Is a list key such as `rule_paths` or `rules` replaced or joined across layers? Proposed: `-c` replaces `./smartsa.yaml`, the defaults always stay below; a list is replaced, as Ruff does, with an `extend_` key to add to it.
- How the built-in rules are stored in the binary and shown to the user (a command that lists the available rules or not).
- Where `prompt_template` lives: in the settings or as a built-in file a path can replace. Proposed: built-in, replaceable by a setting.
- Rule folders: top level only, or subfolders too. Proposed: subfolders too.
- Is the old form, with rules inside `smartsa.yaml`, still read? Proposed: no, with an error that says where rules go now.
- A run with no rules on: exit 0 and a note on stderr that names `rules`. Proposed: yes.

## Release

SemVer: MINOR — new behavior; the 0.x line allows moving rules out of `smartsa.yaml`.
Target version: 0.5.0.
