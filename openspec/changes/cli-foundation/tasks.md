## 1. Workspaces, recipes and test harness

Files: rust-toolchain.toml, .gitignore, justfile, _typos.toml, .jscpd.json, metrics/, smartsa/smartsa/Cargo.toml, smartsa/smartsa/Cargo.lock, smartsa/smartsa/clippy.toml, smartsa/smartsa/deny.toml, smartsa/smartsa/apps/, smartsa/smartsa/components/, smartsa/e2e/
Needs: none

- [ ] 1.1 Create `rust-toolchain.toml` (`1.99.0`), `.gitignore` (`target/`), the code workspace `smartsa/smartsa/` (members, the tech matrix's workspace lints, every dependency of design.md pinned exactly under `[workspace.dependencies]`, version `0.0.0`), `clippy.toml`, `deny.toml`, and empty crates `apps/smartsa`, `components/command-line` (feature `test-bins`), `components/config-loader` with the folders of design § Layout and `license = "MIT OR Apache-2.0"`
- [ ] 1.2 Red: `arch_test.rs` in each component crate that fails on a `src/core/` file importing `serde`, `clap`, `yaml_serde`, `owo_colors`, `std::fs`, `std::env` or `std::process` (prove it red with a throwaway import, then remove it)
- [ ] 1.3 Green: the arch tests pass on the empty crates
- [ ] 1.4 Create the E2E workspace `smartsa/e2e/` (cucumber `=0.23.0`, `harness = false`, license field): a World that runs `SUT_BIN` in a fresh temp folder with a cleared environment (only `PATH`), writes fixture files, sets env variables and stdin, keeps exit code, stdout and stderr; shared Then steps; invented fixtures under `tests/fixtures/`
- [ ] 1.5 Write the `justfile` recipes of design § Commands, each public recipe through `~/.claude/bin/with-machine-lock` when that file exists, each analyzer behind its `_require-<tool>` recipe, with `_typos.toml`, `.jscpd.json` and `metrics/unsafe.tsv` per `enforcement-spec.md` R-139–R-151
- [ ] 1.6 Commit the group

## 2. Config loader component

Files: smartsa/smartsa/components/config-loader/, smartsa/smartsa/Cargo.lock
Needs: 1

- [ ] 2.1 Red: unit tests (sibling `*_test.rs` files) for `Origin` (its text: `default`, the file path, `env <VAR>`, `flag <--flag>`), `ConfigError` (each variant's key, origin, text and hint), `FailOn` and `ColorChoice`, `Value`/`KeyPath` flattening (maps, rules by id in file order, indexed lists of maps, scalar lists as one leaf), the merge order of layers key by key, and the `ConfigLoader` use case with mocked `ConfigLayer` and `ConfigDecoder` ports (errors mapped to the layer of the key, unknown `--rule` id)
- [ ] 2.2 Green: domain `Value`, `KeyPath`, `Origin`, `ConfigError`, `FailOn`, `ColorChoice`; application `ConfigLayer` and `ConfigDecoder` ports, `ConfigLoader`, `Loaded`
- [ ] 2.3 Red: `defaults_integration_test.rs` and `yaml_file_integration_test.rs` (real temp files: valid file, missing file, duplicate rule id, API key in the file)
- [ ] 2.4 Green: defaults layer and YAML file layer (`yaml_serde`), file path order `-c` > `SMARTSA_CONFIG` > `./smartsa.yaml`
- [ ] 2.5 Red: `serde_decoder_integration_test.rs` (unknown key, missing rule field, bad value with the allowed values, `docs/smartsa.example.yaml` decodes); unit tests for the domain checks (language in two sets, `votes` ≥ 1, `lines.min` ≤ `lines.max`)
- [ ] 2.6 Green: serde decoder with `deny_unknown_fields` and `serde_path_to_error`; domain `Config`, `Settings`, `Rule`, `LanguageSet` and their checks
- [ ] 2.7 Red: `env_integration_test.rs` and `flags_integration_test.rs` (`SMARTSA_LLM_URL`, `SMARTSA_LINES__MAX`, `SMARTSA_RULES__N01__ENABLED`, skipped variables, `NO_COLOR`, unknown env key, named flags then `--set` in order, YAML values)
- [ ] 2.8 Green: env layer and flags layer
- [ ] 2.9 Red: unit tests for `Secret` (never prints its value) and the merged view printer (the `llm_api_key` line, multi-line as `<N lines>`, quoting, flow lists, column padding, key order)
- [ ] 2.10 Green: `Secret`, the printer of design § `--print-config` output
- [ ] 2.11 Red: `settings_gateway_integration_test.rs` for the primary gateway with a mocked `ConfigLoader`
- [ ] 2.12 Green: the primary `settings/gateway` adapter
- [ ] 2.13 Red: slice `tests/features/slice/settings.feature` (gateway → loader → decoder, layers over in-memory file text and an env map) and component `tests/features/component/settings.feature` (real layers over a temp folder and an env map), with the Config loader scenarios of design § Tests
- [ ] 2.14 Green: make them pass
- [ ] 2.15 Commit the group

## 3. Command line component

Files: smartsa/smartsa/components/command-line/, smartsa/smartsa/Cargo.lock
Needs: 2

- [ ] 3.1 Red: unit tests (sibling `*_test.rs` files) for `Mode` text, `ExitCode`, the mapping of clap value enums to the gateway's `FailOn` and `ColorChoice`, the `<a>..<b>` parser, the hint per clap error kind and the colour choice (`--color`, `--no-color`, `SMARTSA_COLOR`, `NO_COLOR`, `TERM=dumb`, `FORCE_COLOR=1`, terminal or not)
- [ ] 3.2 Green: domain `Mode`, `ExitCode`; the value enum mapping; the range parser; the colour choice
- [ ] 3.3 Red: unit tests for `RunCheck` with a mocked `SettingsSource`: the mode line from the origin of `settings.base`, an `UnknownRuleId` from the source printed with its hint, `--print-config` output, exit 0 on a passing run, exit 2 on a settings error
- [ ] 3.4 Green: `RunCheck` use case and `SettingsSource` port
- [ ] 3.5 Red: `cli_integration_test.rs` running the `cli_it` binary with `assert_cmd` (mocked `RunCheck`): help and version on stdout with exit 0, unknown option, bad value, two modes, bad range, `--diff-file -` as stdin mode, error and hint lines on stderr with exit 2 and empty stdout
- [ ] 3.6 Green: clap `Cli` with every flag of `docs/architecture/cli-io.page.yaml` and the mock's help text, clap colour and `env` off, `run(cli) -> ExitCode`, owo-colors error output; the `cli_it` test binary
- [ ] 3.7 Red: `settings_gateway_integration_test.rs` for the secondary gateway against the real config-loader gateway over a temp folder
- [ ] 3.8 Green: the secondary `settings/gateway` adapter
- [ ] 3.9 Red: slice `tests/features/slice/lint_cli.feature` on the `cli_slice` binary (fake `SettingsSource` from a fixture) and component `tests/features/component/lint_cli.feature`, with the Command line scenarios of design § Tests except "Version is printed"
- [ ] 3.10 Green: the `cli_slice` test binary; make them pass
- [ ] 3.11 Commit the group

## 4. App wiring and E2E

Files: smartsa/smartsa/apps/smartsa/, smartsa/smartsa/Cargo.lock, smartsa/e2e/
Needs: 3

- [ ] 4.1 Red: E2E scenarios of design § Tests in `smartsa/e2e/tests/features/lint_cli.feature` and `settings.feature`, except "Version is printed"
- [ ] 4.2 Green: `main.rs` wiring the clap adapter, `RunCheck`, the two gateways and the real env, files, stdin, stdout and stderr
- [ ] 4.3 Commit the group

## 5. Version, project values and docs

Files: smartsa/smartsa/Cargo.toml, smartsa/smartsa/Cargo.lock, smartsa/smartsa/components/command-line/tests/features/slice/lint_cli.feature, smartsa/e2e/tests/features/lint_cli.feature, AGENTS.md, .claude/kit.yaml, docs/architecture/cli-io.page.yaml, docs/modules/config-loader/overview.page.yaml, docs/modules/command-line/overview.page.yaml
Needs: 4

- [ ] 5.1 Red: slice and E2E scenario "Version is printed" (fails: the version is 0.0.0)
- [ ] 5.2 Green: bump the workspace version in `smartsa/smartsa/Cargo.toml` to 0.1.0
- [ ] 5.3 Write `AGENTS.md` § Gherkin (the level split of design § Tests, where each `.feature` lives, cucumber-rs) and § How to verify a change (Red/Green: `just test <name>`, `just features "<scenario>"`, `just e2e "<scenario>"`; once per change: `kit verify`; before merge: `just check`); § Release names `smartsa/smartsa/Cargo.toml` as the version file
- [ ] 5.4 Set `.claude/kit.yaml` `checks.before_merge: just check` and `checks.build_inputs` (rust-toolchain.toml, justfile, _typos.toml, .jscpd.json, metrics, smartsa)
- [ ] 5.5 Update `docs/architecture/cli-io.page.yaml` (merge line: own merge code, owner's choice), `docs/modules/config-loader/overview.page.yaml` (`ConfigDecoder` port, primary gateway, `Secret`, `ConfigError` gains `MissingKey`, `DuplicateRuleId`, `ApiKeyInFile`) and `docs/modules/command-line/overview.page.yaml` (`RunCheck`, `SettingsSource`, secondary gateway; `FailOn` moves to Config loader); `kit page check` all three
- [ ] 5.6 Commit the group

Manual checks: none.
