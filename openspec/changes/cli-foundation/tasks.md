## 1. Workspaces, recipes and test harness

Files: rust-toolchain.toml, .gitignore, justfile, smartsa/smartsa/Cargo.toml, smartsa/smartsa/Cargo.lock, smartsa/smartsa/clippy.toml, smartsa/smartsa/deny.toml, smartsa/smartsa/apps/, smartsa/smartsa/components/, smartsa/e2e/
Needs: none

- [ ] 1.1 Create `rust-toolchain.toml` (`1.99.0`), `.gitignore` (`target/`), the code workspace `smartsa/smartsa/` (members, the tech matrix's workspace lints, every dependency of design.md pinned exactly under `[workspace.dependencies]`, version `0.0.0`), `clippy.toml`, `deny.toml`, and empty crates `apps/smartsa`, `components/command-line`, `components/config-loader` with the folders of design § Layout and `license = "MIT OR Apache-2.0"`
- [ ] 1.2 Red: `arch_test.rs` in each component crate that fails on a `src/core/` file importing `serde`, `clap`, `yaml_serde`, `owo_colors`, `std::fs`, `std::env` or `std::process` (prove it red with a throwaway import, then remove it)
- [ ] 1.3 Green: the arch tests pass on the empty crates
- [ ] 1.4 Create the E2E workspace `smartsa/e2e/` (cucumber `=0.23.0`, `harness = false`, license field): a World that runs `SUT_BIN` in a fresh temp folder with a cleared environment (only `PATH`), writes fixture files, sets env variables and stdin, keeps exit code, stdout and stderr; shared Then steps; invented fixtures under `tests/fixtures/`
- [ ] 1.5 Write the `justfile` recipes of design § Commands, each public recipe through `~/.claude/bin/with-machine-lock` when that file exists, each analyzer behind its `_require-<tool>` recipe; thresholds and baselines per `enforcement-spec.md` R-139–R-151
- [ ] 1.6 Commit the group

## 2. Config loader component

Files: smartsa/smartsa/components/config-loader/, smartsa/smartsa/Cargo.lock
Needs: 1

- [ ] 2.1 Red: unit tests for `Value`/`KeyPath` flattening (maps, rules by id in file order, indexed lists of maps, scalar lists as one leaf) and the merge order of layers, key by key
- [ ] 2.2 Green: domain `Value`, `KeyPath`, `Origin`; application `ConfigLayer` port and `ConfigLoader` merge
- [ ] 2.3 Red: integration tests `defaults_integration_test.rs` and `yaml_file_integration_test.rs` (real temp files: valid file, missing file, duplicate rule id, API key in the file)
- [ ] 2.4 Green: defaults layer and YAML file layer (`yaml_serde`), file path order `-c` > `SMARTSA_CONFIG` > `./smartsa.yaml`
- [ ] 2.5 Red: `serde_decoder_integration_test.rs` (unknown key, missing rule field, bad value with the allowed values, the example file `docs/smartsa.example.yaml` decodes); unit tests for the domain checks (language in two sets, `votes` ≥ 1, `lines.min` ≤ `lines.max`)
- [ ] 2.6 Green: `ConfigDecoder` port, serde adapter with `deny_unknown_fields` and `serde_path_to_error`, domain `Config`, `Settings`, `Rule`, `LanguageSet`, the domain checks, `ConfigError` with key path and layer
- [ ] 2.7 Red: `env_integration_test.rs` and `flags_integration_test.rs` (`SMARTSA_LLM_URL`, `SMARTSA_LINES__MAX`, `SMARTSA_RULES__N01__ENABLED`, skipped variables, `NO_COLOR`, unknown env key, named flags then `--set` in order, YAML values)
- [ ] 2.8 Green: env layer and flags layer
- [ ] 2.9 Red: unit tests for `Secret` (never prints its value), the `llm_api_key` line and value printing (multi-line as `<N lines>`, quoting, flow lists, column padding, key order)
- [ ] 2.10 Green: `Secret`, `Loaded` with origins, the merged view printer of design § `--print-config` output
- [ ] 2.11 Red: component `.feature` `tests/features/component/settings.feature` with the Config loader scenarios of design § Tests
- [ ] 2.12 Green: make them pass
- [ ] 2.13 Commit the group

## 3. Command line component

Files: smartsa/smartsa/components/command-line/, smartsa/smartsa/Cargo.lock
Needs: 2

- [ ] 3.1 Red: unit tests for `Mode` text, `--diff-file -` as `Mode::Stdin`, the `<a>..<b>` parser, the hint per clap error kind and the colour choice (`--color`, `--no-color`, `SMARTSA_COLOR`, `NO_COLOR`, `TERM=dumb`, `FORCE_COLOR=1`, terminal or not)
- [ ] 3.2 Green: domain `Mode`, `FailOn`, `ExitCode`; the colour choice; the range parser
- [ ] 3.3 Red: `cli_integration_test.rs` with a mocked `RunCheck` (mockall): help and version on stdout with exit 0, unknown option, bad value, two modes, bad range, error and hint lines on stderr with exit 2 and empty stdout
- [ ] 3.4 Green: clap `Cli` with every flag of `docs/architecture/cli-io.page.yaml` and the mock's help text, clap colour and `env` off; owo-colors error output; the `RunCheck` use case and `SettingsSource` port (mode line, `--rule`/`--skip-rule` id check, `--print-config`)
- [ ] 3.5 Red: component `.feature` `tests/features/component/lint_cli.feature` with the Command line scenarios of design § Tests, against a fake settings source
- [ ] 3.6 Green: make them pass
- [ ] 3.7 Commit the group

## 4. App wiring, slice and E2E

Files: smartsa/smartsa/apps/smartsa/, smartsa/smartsa/components/command-line/src/adapters/secondary/, smartsa/smartsa/Cargo.lock, smartsa/e2e/
Needs: 3

- [ ] 4.1 Red: slice `.feature` files `apps/smartsa/tests/features/slice/lint_cli.feature` and `settings.feature` with the slice scenarios of design § Tests
- [ ] 4.2 Green: the config-loader gateway adapter for `SettingsSource`; `main.rs` wiring the real env, files, stdin, stdout and stderr
- [ ] 4.3 Red: E2E scenarios of design § Tests in `smartsa/e2e/tests/features/lint_cli.feature` and `settings.feature` ("Version is printed" tagged `@wip` until task 5.4)
- [ ] 4.4 Green: make them pass
- [ ] 4.5 Commit the group

## 5. Project values, docs and version

Files: AGENTS.md, .claude/kit.yaml, docs/architecture/cli-io.page.yaml, docs/modules/config-loader/overview.page.yaml, smartsa/smartsa/Cargo.toml, smartsa/smartsa/Cargo.lock, smartsa/e2e/tests/features/lint_cli.feature
Needs: 4

- [ ] 5.1 Write `AGENTS.md` § Gherkin (the level split of design § Tests, where each `.feature` lives, cucumber-rs) and § How to verify a change (Red/Green: `cargo test -p <crate> <test name>`, `just e2e "<scenario name>"`; once per change: `kit verify`; before merge: `just check`); § Release names `smartsa/smartsa/Cargo.toml` as the version file
- [ ] 5.2 Set `.claude/kit.yaml` `checks.before_merge: just check` and `checks.build_inputs` (rust-toolchain.toml, justfile, smartsa)
- [ ] 5.3 Update `docs/architecture/cli-io.page.yaml` (merge line: own merge code, owner's choice) and `docs/modules/config-loader/overview.page.yaml` (`ConfigDecoder` port; `ConfigError` gains `MissingKey`, `DuplicateRuleId`, `ApiKeyInFile`); `kit page check` both
- [ ] 5.4 Bump the workspace version in `smartsa/smartsa/Cargo.toml` to 0.1.0 and drop `@wip` from "Version is printed"
- [ ] 5.5 Commit the group

Manual checks: none.
