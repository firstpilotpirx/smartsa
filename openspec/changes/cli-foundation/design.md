# Design

## Context

No code exists. The design board fixes the components (`docs/architecture/smartsa-cli.page.yaml`), the flags and settings (`docs/architecture/cli-io.page.yaml`), the file format (`docs/smartsa.example.yaml`) and the L4 types of Command line and Config loader (`docs/modules/command-line/`, `docs/modules/config-loader/`). See proposal.md for the why.

## Goals / Non-Goals

**Goals:**
- The Rust workspace in the kit's default shape: one library crate per L3 component, one binary crate for the app, an E2E workspace beside it.
- Settings merged key by key with the origin of every value kept, so `--print-config` and every error can name the layer.
- The project's test layout, analyzer recipes and check commands, so later changes only add code and tests.

**Non-Goals:**
- Any effect of the mode flags, `--dry-run`, `--quiet`, `--verbose`, `--format`, the cache and LLM flags beyond parsing and checking them: a run that passes the checks exits 0 and does nothing else yet.
- CI: a later change adds it.

## Decisions

### Layout

```
rust-toolchain.toml                  # channel = "1.99.0" (exact; covers both workspaces)
smartsa/                             # namespace folder, not a workspace
  smartsa/                           # code workspace
    Cargo.toml                       # members apps/*, components/*; workspace lints, deps pinned exactly
    clippy.toml, deny.toml
    apps/smartsa/                    # bin crate: main.rs is the composition root
    components/command-line/         # L3 Command line, lib crate
      src/core/domain/               #   Mode, FailOn, ExitCode
      src/core/application/          #   RunCheck use case, SettingsSource port
      src/adapters/primary/cli/clap/ #   Cli parser, error output, colour choice
      src/adapters/secondary/config_loader/gateway/  # SettingsSource over the config-loader crate
    components/config-loader/        # L3 Config loader, lib crate
      src/core/domain/               #   Value, KeyPath, Origin, Config, Settings, Rule, LanguageSet, Secret, ConfigError, checks
      src/core/application/          #   ConfigLoader, ConfigLayer port, ConfigDecoder port, Loaded, print
      src/adapters/secondary/        #   defaults/, yaml_file/, env/, flags/, serde_decoder/
  e2e/                               # E2E workspace, no path dependency on the code
    tests/cucumber_e2e.rs, tests/features/, tests/steps/, tests/fixtures/
justfile                             # at the repo root, runs both workspaces
```

- Layout per `architecture-rust.md` § 2 and § 14 and `testing-e2e-rust.md` § Layout: the service `smartsa` holds its code workspace and its E2E workspace side by side; later components (diff reader, code cutter, rule selector, rule checker, report writer) become crates under `components/`.
- Every crate gets an `arch_test.rs` that fails when a file under `src/core/` imports `serde`, `clap`, `yaml_serde`, `owo_colors`, `std::fs`, `std::env` or `std::process`; `cargo-modules` checks for module cycles.
- Every package manifest states `license = "MIT OR Apache-2.0"`.

### Settings merge: own code over key paths

- Each layer yields a list of `(KeyPath, Value, Origin)`; `ConfigLoader` merges them in order into one ordered map, a later entry replacing an earlier one for the same key path. Every error is mapped back to the layer of the key at fault.
- Key paths: maps are flattened (`settings.lines.max`); `rules` is keyed by rule id (`rules.N01.enabled`) and keeps file order; a list of maps is indexed (`rules.N01.language_sets[0].paths`); a list of scalars is one leaf, replaced whole.
- After the merge the tree is rebuilt and handed to the `ConfigDecoder` port; its serde adapter deserializes into DTOs with `deny_unknown_fields`, through `serde_path_to_error`, so an unknown key, a missing field or a bad variant comes back with its path, and maps the DTOs to the domain `Config`.
- The domain checks what serde cannot: a language in two sets of one rule, `votes` ≥ 1, `lines.min` ≤ `lines.max`. A duplicate rule id is found by the file layer while it keys rules by id. An unknown id in `--rule` or `--skip-rule` is checked by the loader against the merged rules.
- The owner chose own code at the plan review (2026-11-28), over the tech matrix's config-rs: config-rs 0.15.27 keeps an origin per value, but for env values it is only the text "the environment", not the variable name; it cannot address a rule in a list by its id; and it changes the case of keys. figment (the board's "proposed") needs the same rules-by-id transform and error mapping as own code, so it adds a dependency for little. The board line is updated.
- YAML: `yaml_serde` (the maintained successor of the deprecated serde_yaml), chosen by the owner; key paths in decode errors: `serde_path_to_error`, chosen by the owner.

### Layers

| Layer | Origin text | Notes |
|---|---|---|
| Defaults | `default` | every settings key but `model`; `prompt_template` and `rules` have none |
| File | the path as given, e.g. `smartsa.yaml` | path: `-c` > `SMARTSA_CONFIG` > `./smartsa.yaml`; missing file is `NotFound` |
| Env | `env <VAR>` | `SMARTSA_<KEY>`, `__` one level down, `RULES__<ID>__…` → `rules.<ID>.…` (id kept as written, the rest lower case), else `settings.<key>`; value parsed as YAML |
| Flags | `flag <--flag>` | named flags first, then each `--set <path>=<value>` in order, value parsed as YAML |

- The env layer reads an environment snapshot handed to it (the process environment in the app, a map in tests). It skips `SMARTSA_CONFIG`, `SMARTSA_LLM_API_KEY` and the variable that the file or flags name in `llm_api_key_env`; `SMARTSA_LLM_API_KEY_ENV` is an unknown key, as the board gives that key no env variable.
- `NO_COLOR` (non-empty) sets `settings.color = never` with origin `env NO_COLOR`, unless `SMARTSA_COLOR` is set.
- `--base <ref>` is both a mode and the flag of `settings.base`.

### API key

- `Loaded` holds `api_key: Option<Secret>`, read from the variable `llm_api_key_env` names; `Secret` has no `Display` and a `Debug` of `***`.
- A key `llm_api_key` or `api_key` anywhere in the file fails as `ApiKeyInFile` with the hint to put it in the variable `llm_api_key_env` names. clap has no key flag.
- `--print-config` prints `llm_api_key: set` or `not set`, with origin `env <VAR>`.

### Command line

- clap derive with `default-features = false` and `std, derive, help, usage, error-context, suggestions`: no clap colour, so owo-colors stays the one colour library (`terminal-output.md`); no clap `env` feature — `SMARTSA_CONFIG` is read by the file layer, and the help line names it in its text.
- The mode flags form one clap `ArgGroup` with `multiple(false)`; `--range` parses `<a>..<b>` with a value parser whose error says how a range is written; `--diff-file -` becomes `Mode::Stdin`. No mode flag → `Mode::Base { base: settings.base }`.
- A clap error is rendered by our own error output: the error line is clap's first message line, plain; the hint comes from its kind — conflict: "pick one mode; run smartsa --help to see them", invalid value: "use one of: …" from clap's possible values, else "run smartsa --help to see every option". Help and version go to stdout with exit 0, before any settings are read.
- The clap adapter calls the `RunCheck` use case, which asks the `SettingsSource` port for the merged settings, checks `--rule`/`--skip-rule` ids, prints the merged view for `--print-config` and otherwise exits 0 for now. The app wires the port to the config-loader gateway.
- The adapter takes its inputs as arguments (args, env snapshot, stdin, stdout, stderr, "stderr is a terminal"), so tests drive it in process.
- Every error goes to stderr as `error: <what>` and `hint: <what to do>`, exit 2, stdout empty. Error colour is decided from `--color`/`--no-color`, `SMARTSA_COLOR`, `NO_COLOR`, `TERM=dumb`, `FORCE_COLOR=1` (`terminal-output.md`) and whether stderr is a terminal, never from the file (it may be the broken part).

### `--print-config` output

- One line per value: `<key path>: <value>  # from <origin>`, padded to one column up to 60 characters; `mode:` first, then settings in the example file's key order, `llm_api_key`, `prompt_template`, then rules in file order with their fields in the example's order (the agreed mock).
- A multi-line string prints as `<N lines>`; a string with `#`, `: `, a leading special character or no text is double-quoted; a scalar list prints as a flow list.

### Tests

Levels per `testing-pyramid.md`; Gherkin per `gherkin.md`, cucumber-rs `=0.23.0`. Fixtures hold invented values only.

| Level | Where | What |
|---|---|---|
| Unit | `#[cfg(test)]` beside the code | domain and application types: flattening, merge order, env key mapping, domain checks, mode text, value printing, colour choice, `Secret` |
| Secondary adapter integration | `components/config-loader/tests/<adapter>_integration_test.rs`, one per adapter | defaults, yaml_file (real temp files), env (a real env snapshot), flags, serde_decoder (real decode of real YAML) |
| Primary adapter integration | `components/command-line/tests/cli_integration_test.rs` | the clap adapter with a mocked `RunCheck` (mockall): parsing, mode group, value errors, error and hint lines, exit codes, help and version |
| Slice | `apps/smartsa/tests/features/slice/{lint_cli,settings}.feature` | the full chain in process: clap adapter → use case → config loader, with a temp folder and an env map as the only infra |
| Component | `components/command-line/tests/features/component/lint_cli.feature`, `components/config-loader/tests/features/component/settings.feature` | each component through its public API: Command line with a fake settings source; Config loader with real layers over a temp folder and an env map |
| E2E | `smartsa/e2e/tests/features/{lint_cli,settings}.feature` | the built binary as a child process (`SUT_BIN`), a temp folder, a cleared environment (only `PATH`) |

Scenario levels (S slice, C component, E E2E):

| Scenario | Levels |
|---|---|
| lint-cli: Two modes at once are refused | C, S, E |
| lint-cli: No mode checks the branch against the base | C, S |
| lint-cli: A diff from standard input is a mode | C, S, E |
| lint-cli: A range needs two refs | C, S |
| lint-cli: Help lists the options | C, S, E |
| lint-cli: Version is printed | C, E |
| lint-cli: An unknown option fails | C, S, E |
| lint-cli: A bad option value fails | C, S |
| lint-cli: An unknown rule id fails | C, S |
| lint-cli: Piped error output has no colour | S, E |
| lint-cli: Colour can be forced | S, E |
| settings: The file beats the default | C, S |
| settings: The environment beats the file | C, S, E |
| settings: A named option beats the environment | S, E |
| settings: A generic set option reaches any key | S |
| settings: A rule is changed by its id | C, S |
| settings: A list is set as YAML | S |
| settings: An unknown environment key fails | C, S |
| settings: Another settings file is used | C, S |
| settings: A missing settings file fails | C, S, E |
| settings: An unknown key fails | C, S |
| settings: A missing rule field fails | C, S |
| settings: A bad value fails | C, S |
| settings: A language in two sets fails | C, S |
| settings: A duplicate rule id fails | C, S |
| settings: The example file passes the check | C, E |
| settings: A key in the file fails | C, S |
| settings: The key value is never shown | C, S, E |
| settings: Each value shows its layer | C, S, E |

- Component scenarios whose action is a command-line option (help, version, a named option) are at the Command line component; those about layers and the file are at the Config loader component, which takes flag entries as input.
- Each `.feature` has one `Rule:` per requirement; scenarios are tagged with the capability (`@lint_cli`, `@settings`) and the level (`@slice`, `@component`, `@e2e`).
- AGENTS.md § Gherkin records this table's level split.

### Commands

| Recipe | Runs |
|---|---|
| `just test` | unit, integration, slice and component tests of the code workspace |
| `just e2e [filter]` | builds `smartsa`, then cucumber in `smartsa/e2e/` with `SUT_BIN`, tags `@e2e and not @wip`, `--name <filter>` when given |
| `just lint` | clippy on both workspaces, `-D warnings` (R-140) |
| `just fmt-check` | `cargo fmt --all --check` on both workspaces |
| `just complexity`, `deny`, `machete`, `unsafe-count`, `semver`, `coverage`, `modules`, `typos`, `recipes`, `dup` | the tool of `tech-matrix-rust.md` § Static Analysis Stack, each behind its `_require-<tool>` recipe (R-139), thresholds and baselines per `enforcement-spec.md` R-141–R-151; `semver` passes with a note while no release tag exists |
| `just check` | fmt-check, lint, the analyzer recipes, test, e2e, coverage |

- Every public recipe runs its private body through `~/.claude/bin/with-machine-lock` when that file exists, else directly (contributors have no kit).
- TDD Red/Green: `cargo test -p <crate> <test name>` in `smartsa/smartsa/` for a unit, integration, slice or component test; `just e2e "<scenario name>"` for an E2E scenario. Once per change: `kit verify` (`checks.before_merge: just check` in `.claude/kit.yaml`).
- Dependencies are pinned to exact versions (`exact-versions.md`), the toolchain too; workspace lints are the tech matrix's clippy set.

## Interface mock

[CLI output mock](mock/cli-output.page.yaml) — `--help`, `--print-config` and the error lines, with their colours; agreed by the owner on 2026-11-28.

## Risks / Trade-offs

- [Own merge code instead of a library] → small (flat map, one pass) and covered by unit and adapter tests; the decoder still uses serde for types and unknown keys.
- [Env rule ids kept as written] → an env variable reaches only an upper-case rule id; the example file's ids are all upper case; `--set` reaches any id.
- [A run that passes does nothing yet] → no spec scenario promises more; `code-pieces` gives the modes their effect.
- [Five test levels for a small change] → the slice and component scenarios run in process and stay fast; only the E2E set spawns the binary.
- [Later proposals speak of "modules of the `smartsa` crate"] → their planning maps that to crates under `components/`; the shared notes say so.
