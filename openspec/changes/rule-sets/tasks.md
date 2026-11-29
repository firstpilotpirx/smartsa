## 1. Built-in rules, the rules setting and the settings-only file

Files: smartsa/smartsa/components/config-loader, docs/smartsa.example.yaml
Needs: none

- [x] 1.1 Move the ten start rule bodies of `docs/smartsa.example.yaml` into `components/config-loader/rules/<ID>.yaml` (without `enabled`) and its prompt template into `components/config-loader/rules/prompt_template.txt`; rewrite `docs/smartsa.example.yaml` as settings only with `rule_paths: []` and `rules` turning on the ten start rules
- [x] 1.2 Move every config-loader test fixture with rule bodies to rule files with invented ids (`P01`, `Q01`); add the in-memory `RuleFiles` fake for the slice level
- [x] 1.3 Red: slice and component scenarios "A list is set as YAML", "The turned-on rules come from the environment", "An unknown environment key fails", "A rule field cannot be set from the environment"
- [x] 1.4 Green: `settings.rules` and `settings.rule_paths` with empty defaults; drop the `RULES__<ID>` env branch and the top-level `rules` special case of `Value::flatten`/`unflatten`
- [x] 1.5 Red: component scenarios "Another settings file is used", "A named settings file replaces the one in the folder", "A missing settings file fails"
- [x] 1.6 Green: make the settings file location scenarios pass
- [x] 1.7 Red: slice and component scenarios "An unknown key fails", "A bad value fails", "Rules inside the settings file fail", "The example file passes the check"
- [x] 1.8 Green: `OldRulesForm` error with its hint; the example file passes
- [x] 1.9 Red: slice and component scenarios "The built-in prompt template is used", "The settings file replaces the prompt template"
- [x] 1.10 Green: the defaults layer gives `prompt_template` from the embedded text
- [x] 1.11 Red: component scenario "A built-in rule is turned on by its id"; unit tests for the built-in order of `Config.rules`
- [x] 1.12 Green: the `RuleFiles` port with the built-in adapter; decode each rule file under `rules.<id>` with the `BuiltInRule` origin; `Config.rules` holds only the rules `settings.rules` names; drop `enabled` from the rule
- [x] 1.13 Commit the group (`kit ship`)

## 2. Rule paths, rule file checks and the rule view

Files: smartsa/smartsa/components/config-loader
Needs: 1

- [x] 2.1 Red: component scenarios "A rule from a rule path folder runs", "A missing rule path fails"; unit tests for the folder walk (subfolders, `.yaml`/`.yml` only, sorted)
- [x] 2.2 Green: the file-system `RuleFiles` adapter; `RuleFile` origin; `RulePathNotFound`
- [x] 2.3 Red: slice and component scenarios "A missing rule field fails", "A bad rule value fails", "A language in two sets fails"; component scenario "An id that differs from the file name fails"
- [x] 2.4 Green: map rule decode and check errors to the rule file; `BadRuleId` and `RuleIdMismatch`
- [x] 2.5 Red: component scenarios "An external rule with a built-in id fails", "Two external rules with one id fail"
- [x] 2.6 Green: `RuleIdClash` over all available rules, naming both files
- [x] 2.7 Red: component scenario "A prefix turns on a group"; slice and component scenario "An unknown entry fails"; unit tests for id and prefix matching and `--skip-rule` removal
- [x] 2.8 Green: prefix matching; `UnknownRuleId` with the entry's origin and the available ids; `--skip-rule` matches by id or prefix
- [x] 2.9 Red: slice, component scenario "Each value shows its layer" with rules on; component scenario "Each rule shows its file"
- [x] 2.10 Green: `print_merged` prints the turned-on rules' fields with their file origins, without `enabled`
- [x] 2.11 Commit the group (`kit ship`)

## 3. Rule selector and command line

Files: smartsa/smartsa/components/rule-selector, smartsa/smartsa/components/command-line
Needs: 2

- [x] 3.1 Move the rule-selector and command-line fixtures to the new settings form; drop `enabled`, `only_rules` and `skip_rules` from the selector's request and its slice scenarios that filter by id (they move to E2E in group 4)
- [x] 3.2 Red: slice and component scenarios "An unknown rule id fails", "An unknown skipped rule fails"
- [x] 3.3 Green: `--rule` sets `settings.rules` and `--rule-path` sets `settings.rule_paths` through the flags layer, as `--exclude` does; `--skip-rule` passes to the loader; the help text's Rules section as in the mock
- [x] 3.4 Red: component scenario "No rule on is not an error"
- [x] 3.5 Green: the `note:` line on stderr and exit 0 for a check run and a dry run with no rule on
- [x] 3.6 Keep "An unknown option fails" and "A bad option value fails" green with the new fixtures
- [x] 3.7 Commit the group (`kit ship`)

## 4. End-to-end scenarios

Files: smartsa/e2e
Needs: 3

- [ ] 4.1 Move the E2E settings fixtures to the new settings form and rule files
- [ ] 4.2 Red: E2E scenarios "A disabled rule is not paired", "Only the named rule runs", "A skipped rule does not run", "A named prefix runs its group"
- [ ] 4.3 Green: make the code-pieces E2E scenarios pass
- [ ] 4.4 Red: E2E scenarios "A rule path from the command line is used", "No rule on is not an error"
- [ ] 4.5 Green: make the lint-cli E2E scenarios pass
- [ ] 4.6 Red: E2E scenarios "Each rule shows its file", "A built-in rule is turned on by its id", "A start rule runs with no rule path"
- [ ] 4.7 Green: make the settings and start-rules E2E scenarios pass
- [ ] 4.8 Keep "Each language's samples are reported" and "Each language's samples reach the model with their rules" green with the example settings file and the built-in rules
- [ ] 4.9 Commit the group (`kit ship`)

## 5. Docs and version

Files: docs/design-progress.md, docs/smartsa-spec.md, docs/rule-catalog.md, docs/architecture/rule-sources.page.yaml, docs/architecture/cli-io.page.yaml, docs/architecture/smartsa-cli.page.yaml, docs/modules/config-loader/overview.page.yaml, docs/modules/rule-selector/overview.page.yaml, docs/modules/command-line/overview.page.yaml, smartsa/smartsa/Cargo.toml, CLAUDE.md
Needs: 4

- [ ] 5.1 Add a dated decision line to `docs/design-progress.md` that replaces "Rules in v1", and take the built-in rule catalog off its "Later, not now" list
- [ ] 5.2 Rewrite `docs/smartsa-spec.md` §2 item 3, §3 and §3.3 (settings file, rule files, no `enabled`) and fix `docs/rule-catalog.md` where it points at rule bodies in `docs/smartsa.example.yaml`
- [ ] 5.3 Update `docs/architecture/rule-sources.page.yaml` to the chosen scheme, and the rows of `docs/architecture/cli-io.page.yaml` that set rule fields from the environment or `--set` to the new keys and flags
- [ ] 5.4 Update `docs/architecture/smartsa-cli.page.yaml` (the loader reads rule files; the selector pairs turned-on rules) and the overview pages of config-loader (`RuleFiles` port, no `Rule.enabled`), rule-selector and command-line
- [ ] 5.5 Bump `[workspace.package] version` in `smartsa/smartsa/Cargo.toml` to 0.5.0 and the version line of `CLAUDE.md`
- [ ] 5.6 Commit the group (`kit ship`)

## Manual checks

None.
