## Why

In v1 every rule lives in the project's `smartsa.yaml`: a project starts from a copy of `docs/smartsa.example.yaml` (option A of `docs/architecture/rule-sources.page.yaml`). This was a PoC simplification. Its costs: the file is large, settings and rules are mixed in one file, a new smartsa version does not improve a project's old copy of a rule, and a team cannot share its own rules between projects. The user wants built-in rules that a project can switch off, project rules added on top, and named rule sets turned on by a setting, with rule files kept apart from the app settings.

## What Changes

- A built-in rule catalog inside the binary, grouped into named built-in rule sets, for example:
  - `core`: the 10 start rules;
  - `noisy`: reliability-B rules, reported as warnings;
  - language sets such as `java-spring` and `react`.
- Built-in and external rules are turned on the same way: by set name, `rule_sets: [core, java-spring, my-team]`.
- External sets live in rule folders: `rule_paths: [./rules, ../team-rules]`. Each `<name>.yaml` in a folder is the set `<name>`. Built-in sets act as one more folder, searched first.
- An entry of `rule_sets` may also be a direct file path (`./extra/legacy.yaml`), for a set kept outside the rule folders.
- By default no rule is on: with no `rule_sets`, the run has no rules. The user turns sets on in the config.
- Any rule can be switched off by id (`skip_rules: [S01]`), and a set by leaving it out of `rule_sets`.
- Rules are split from app settings: `smartsa.yaml` holds settings only (which folders, which sets, which rules to skip); the rules themselves live in set files.
- Sets merge by rule id in the order of `rule_sets`; a later set wins. A project set can change a built-in rule by its id or add a new rule.
- Order, lowest first: the sets in `rule_sets` order, then the environment, then the flags (`--rule-set`, `--rule-path`, `--rule`, `--skip-rule`, `--set`).
- `--print-config` shows where every rule came from: which built-in set or which file.

Current stage: PoC. Target stage: PoC.
Scope: the built-in catalog and named sets, the split of set files from settings, rule folders and direct set files, the merge order, the rule source in `--print-config`.
Acceptance bar: a project with only `rule_sets: [core]` in `smartsa.yaml` runs the 10 start rules; `skip_rules` removes one rule from the run; a set from a rule folder, named in `rule_sets`, adds a project rule and changes one built-in rule; a direct file path in `rule_sets` works too; `--print-config` names the source of each rule; the tests prove each case.
Out of scope: new rules in the catalog; a personal file in `~/.config/smartsa/`; fetching rule files from a URL.
Interface: CLI.

## Capabilities

### Modified Capabilities

- `settings`: `smartsa.yaml` holds settings only; new keys for the built-in sets and the rule files; the merge order of rule layers.
- `start-rules`: the 10 start rules move into the built-in catalog as the set `core`.
- `lint-cli`: a repeatable flag for rule files; `--print-config` shows each rule's source.

## Impact

- `components/config-loader` (layers, merge, origin of each rule), `components/command-line` (new flag), the binary's embedded catalog.
- `docs/smartsa.example.yaml` splits into a settings example and a rule file example.
- `docs/architecture/rule-sources.page.yaml`: options B and C become the chosen design.
- E2E samples and their settings files.

## Open points

- When a newer smartsa version adds a built-in rule to a set that is on, does it turn on by itself? Proposed: yes, and `--print-config` shows it.
- What a run with no rules does: exit 0 with a note that no rule is on, or fail. Proposed: exit 0 and a note on stderr that names `rule_sets`.
- How sets are defined: one file per set (chosen, so built-in and external sets look the same); can one rule belong to two built-in sets? Proposed: no, a set may include another set by name instead.
- A set in a rule folder has the same name as a built-in set: error, or the folder wins? Proposed: error that names both; a project changes built-in rules by id in its own set.
- How a `rule_sets` entry is told apart as a file path: it holds `/` or ends in `.yaml`. Proposed: yes.
- Rule folders: only top-level `*.yaml`, or subfolders too (`java/spring` as a set name)? Proposed: top level only.
- The id prefix of project rules. Proposed: `P` (`P01`), checked at load.
- Is the old form, with rules inside `smartsa.yaml`, still read? Proposed: no; PoC, so the break is allowed, with a clear error that says where rules go now.

## Release

SemVer: MINOR — new behavior; the 0.x line allows the break of moving rules out of `smartsa.yaml`.
Target version: 0.5.0.
