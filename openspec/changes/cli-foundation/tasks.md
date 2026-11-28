## 1. Workspace and test harness

Files: Cargo.toml, Cargo.lock, clippy.toml, justfile, .gitignore, smartsa/, e2e/
Needs: none

- [ ] 1.1 Create the root workspace `Cargo.toml` (member `smartsa`, `exclude = ["e2e"]`, the tech matrix's workspace lints, version `0.0.0`), `clippy.toml`, `.gitignore` (`target/`), and the `smartsa` package (lib + bin) with the module folders of design § Layout; dependencies pinned to exact versions
- [ ] 1.2 Create the `e2e/` workspace: cucumber `=0.23.0` harness `tests/cucumber_e2e.rs` (`harness = false`), a World that runs `SUT_BIN` in a fresh temp folder with a cleared environment (only `PATH`), writes fixture files, sets env variables and stdin, and keeps exit code, stdout and stderr; shared Then steps for exit code, stdout and stderr; invented fixture files under `tests/fixtures/`
- [ ] 1.3 Write the `justfile` recipes of design § Commands (`test`, `e2e [filter]`, `lint`, `fmt-check`, `check`), each public recipe through `~/.claude/bin/with-machine-lock` when that file exists
- [ ] 1.4 Commit the group

## 2. Command line without settings

Files: smartsa/src/main.rs, smartsa/src/lib.rs, smartsa/src/command_line/, e2e/tests/features/lint_cli.feature, e2e/tests/steps/
Needs: 1

- [ ] 2.1 Red: E2E scenario "Help lists the options"
- [ ] 2.2 Green: clap `Cli` with every flag of `docs/architecture/cli-io.page.yaml` and the mock's help text, clap colour off; help to stdout, exit 0, before any settings are read
- [ ] 2.3 Red: E2E scenario "Version is printed"
- [ ] 2.4 Green: version output `smartsa <version>` from the package version, exit 0 (the scenario expects 0.1.0; it turns green after task 5.4, mark it `@wip` until then)
- [ ] 2.5 Red: E2E scenario "An unknown option fails"
- [ ] 2.6 Green: error output `error:` / `hint:` on stderr, stdout empty, exit 2, built from clap's error kind (design § Command line)
- [ ] 2.7 Red: E2E scenario "A bad option value fails"
- [ ] 2.8 Green: `FailOn` and `ColorChoice` value enums; the hint lists clap's possible values
- [ ] 2.9 Red: E2E scenario "Two modes at once are refused"
- [ ] 2.10 Green: the mode `ArgGroup` with `multiple(false)` and the `Mode` enum; the conflict hint
- [ ] 2.11 Red: E2E scenario "A range needs two refs"
- [ ] 2.12 Green: the `<a>..<b>` value parser and its error text
- [ ] 2.13 Red: unit tests for the hint chosen per clap error kind and for parsing `--diff-file -` as `Mode::Stdin`
- [ ] 2.14 Green: make them pass
- [ ] 2.15 Commit the group

## 3. Settings layers, file and check

Files: smartsa/src/config_loader/, smartsa/src/command_line/, smartsa/src/main.rs, e2e/tests/features/settings.feature, e2e/tests/features/lint_cli.feature, e2e/tests/steps/, e2e/tests/fixtures/
Needs: 2

- [ ] 3.1 Red: unit tests for the domain `Value`/`KeyPath` flattening (maps, rules by id in file order, indexed lists of maps, scalar lists as one leaf) and for the merge order of layers, key by key
- [ ] 3.2 Green: domain `Value`, `KeyPath`, `Origin`; application `ConfigLayer` port and `ConfigLoader` merge
- [ ] 3.3 Red: E2E scenario "The file beats the default"
- [ ] 3.4 Green: defaults layer, YAML file layer, `ConfigDecoder` port with its serde adapter (`deny_unknown_fields`, `serde_path_to_error`) and the domain `Config`, `Settings`, `Rule`, `LanguageSet`; a minimal `--print-config` that prints `key: value  # from <origin>`
- [ ] 3.5 Red: E2E scenarios "Another settings file is used" and "A missing settings file fails"
- [ ] 3.6 Green: file path order `-c` > `SMARTSA_CONFIG` > `./smartsa.yaml`; `NotFound` error with its hint
- [ ] 3.7 Red: E2E scenarios "An unknown key fails", "A missing rule field fails" and "A bad value fails"
- [ ] 3.8 Green: decode errors mapped to `ConfigError` with the key path and its layer; the allowed values in the hint
- [ ] 3.9 Red: unit tests for the domain checks: language in two sets, `votes` ≥ 1, `lines.min` ≤ `lines.max`; E2E scenarios "A language in two sets fails" and "A duplicate rule id fails"
- [ ] 3.10 Green: the domain checks; duplicate id found by the file layer
- [ ] 3.11 Red: E2E scenario "The example file passes the check" (reads `docs/smartsa.example.yaml`)
- [ ] 3.12 Green: make it pass; fix the decoder or the example file, whichever breaks the format the board agreed
- [ ] 3.13 Red: E2E scenarios "No mode checks the branch against the base", "A diff from standard input is a mode" and "An unknown rule id fails"
- [ ] 3.14 Green: the `mode:` line of `--print-config` with the origin of `settings.base`; `--rule`/`--skip-rule` ids checked against the merged rules
- [ ] 3.15 Red: E2E scenarios "Piped error output has no colour" and "Colour can be forced"; unit tests for the colour choice (`--color`, `--no-color`, `SMARTSA_COLOR`, `NO_COLOR`, `TERM=dumb`, `FORCE_COLOR=1`, terminal or not)
- [ ] 3.16 Green: owo-colors error output, colour decided as design § Command line says
- [ ] 3.17 Commit the group

## 4. Environment, flags, API key and the merged view

Files: smartsa/src/config_loader/, smartsa/src/command_line/, e2e/tests/features/settings.feature, e2e/tests/steps/, e2e/tests/fixtures/
Needs: 3

- [ ] 4.1 Red: unit tests for the env key mapping (`SMARTSA_LLM_URL`, `SMARTSA_LINES__MAX`, `SMARTSA_RULES__N01__ENABLED`, skipped variables, `NO_COLOR`) and the `--set` key parsing
- [ ] 4.2 Green: env layer and flags layer (named flags, then `--set` in order), values parsed as YAML
- [ ] 4.3 Red: E2E scenarios "The environment beats the file", "A named option beats the environment" and "A generic set option reaches any key"
- [ ] 4.4 Green: make them pass
- [ ] 4.5 Red: E2E scenarios "A rule is changed by its id", "A list is set as YAML" and "An unknown environment key fails"
- [ ] 4.6 Green: make them pass; an unknown env key names `env <VAR>` as its layer
- [ ] 4.7 Red: E2E scenarios "A key in the file fails" and "The key value is never shown"; unit test that `Secret` never prints its value
- [ ] 4.8 Green: `Secret`, `ApiKeyInFile`, the `llm_api_key: set|not set` line
- [ ] 4.9 Red: E2E scenario "Each value shows its layer"; unit tests for value printing (multi-line as `<N lines>`, quoting, flow lists, column padding, key order)
- [ ] 4.10 Green: the full `--print-config` output of design § `--print-config` output and the mock
- [ ] 4.11 Commit the group

## 5. Project values, docs and version

Files: AGENTS.md, .claude/kit.yaml, docs/architecture/cli-io.page.yaml, docs/modules/config-loader/overview.page.yaml, Cargo.toml, Cargo.lock, e2e/tests/features/lint_cli.feature
Needs: 4

- [ ] 5.1 Write `AGENTS.md` § Gherkin (Gherkin only at E2E, in `e2e/tests/features/`, cucumber-rs) and § How to verify a change (Red/Green: `cargo test -p smartsa <test name>`, `just e2e "<scenario name>"`; once per change: `kit verify`; before merge: `just check`); § Release names `Cargo.toml` as the version file
- [ ] 5.2 Set `.claude/kit.yaml` `checks.before_merge: just check` and `checks.build_inputs` (Cargo.toml, Cargo.lock, clippy.toml, justfile, smartsa, e2e)
- [ ] 5.3 Update `docs/architecture/cli-io.page.yaml` (merge library line: own merge code, no figment) and `docs/modules/config-loader/overview.page.yaml` (`ConfigDecoder` port; `ConfigError` gains `MissingKey`, `DuplicateRuleId`, `ApiKeyInFile`); `kit page check` both
- [ ] 5.4 Bump the version in `Cargo.toml` to 0.1.0 and drop `@wip` from "Version is printed"
- [ ] 5.5 Commit the group

Manual checks: none.
