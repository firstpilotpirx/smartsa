# Design

## Context

No code exists. The design board fixes the components (`docs/architecture/smartsa-cli.page.yaml`), the flags and settings (`docs/architecture/cli-io.page.yaml`), the file format (`docs/smartsa.example.yaml`) and the L4 types of Command line and Config loader (`docs/modules/command-line/`, `docs/modules/config-loader/`). The later changes (`code-pieces`, `text-report`, `llm-check`) add their components as modules of the same `smartsa` crate. See proposal.md for the why.

## Goals / Non-Goals

**Goals:**
- One `smartsa` package whose module layout already holds a place for every L3 component.
- Settings merged key by key with the origin of every value kept, so `--print-config` and every error can name the layer.
- The project's test layout and check commands, so later changes only add tests.

**Non-Goals:**
- Any effect of the mode flags, `--dry-run`, `--quiet`, `--verbose`, `--format`, the cache and LLM flags beyond parsing and checking them: a run that passes the checks exits 0 and does nothing else yet.
- The static analysis recipes of the tech matrix beyond clippy and rustfmt (`deny`, `machete`, `complexity`, `coverage` and the rest), and CI: later changes add them when the code is worth scanning.
- Crate-per-component: one crate until a component needs its own release or build time.

## Decisions

### Layout

```
Cargo.toml                # workspace root: members = ["smartsa"], exclude = ["e2e"], workspace lints
clippy.toml
justfile
smartsa/                  # package smartsa: lib + bin
  src/main.rs             # composition root: parse, run, exit code
  src/lib.rs
  src/command_line/       # L3 Command line
    core/                 #   Mode, FailOn, ExitCode (plain types, no clap)
    adapters/primary/cli/ #   clap Cli, run(), error output, colour choice
  src/config_loader/      # L3 Config loader
    core/domain/          #   Value, KeyPath, Origin, Config, Settings, Rule, LanguageSet, ConfigError, checks
    core/application/     #   ConfigLoader, ConfigLayer port, ConfigDecoder port, Loaded, print
    adapters/secondary/   #   defaults/, yaml_file/, env/, flags/, serde_decoder/
e2e/                      # own workspace, not a member: cucumber-rs against the built binary
  tests/cucumber_e2e.rs
  tests/features/lint_cli.feature, settings.feature
  tests/steps/
  tests/fixtures/*.yaml   # invented values only
```

- **One crate, modules per component** — the later proposals already speak of "modules of the `smartsa` crate". Rejected: crate per component (`architecture-rust.md` § 14 default shape), worth it only with several apps or long builds.
- **Workspace at the repo root, `e2e/` excluded** — `cargo build` works from the root; the e2e workspace has no path dependency on the crate (`testing-e2e-rust.md`). Rejected: the `smartsa/smartsa/` namespace folder, extra depth for one service.
- **Domain without serde** — `core/` uses only std and thiserror; serde, serde_yaml and clap live in adapters.

### Settings merge: own code over key paths, no figment

- Each layer yields a list of `(KeyPath, Value, Origin)`; `ConfigLoader` merges them in order into one ordered map, a later entry replacing an earlier one for the same key path. Origins come for free and every error is mapped back to the layer of the key at fault.
- Key paths: maps are flattened (`settings.lines.max`); `rules` is keyed by rule id (`rules.N01.enabled`) and keeps file order; a list of maps is indexed (`rules.N01.language_sets[0].paths`); a list of scalars is one leaf, replaced whole.
- After the merge the tree is rebuilt and handed to the `ConfigDecoder` port; its serde adapter deserializes into DTOs with `deny_unknown_fields` and `serde_path_to_error`, so an unknown key, a missing field or a bad variant comes back with its path, and maps the DTOs to the domain `Config`.
- The domain then checks what serde cannot: a language in two sets of one rule, `votes` ≥ 1, `lines.min` ≤ `lines.max`. A duplicate rule id is found by the file layer while it keys rules by id. An unknown id in `--rule` or `--skip-rule` is checked by the loader against the merged rules.
- Rejected: figment (named as "proposed" on the board) — the rules-by-id transform and the error-to-layer mapping are own code anyway, and its value tags add a dependency for little. Rejected: config-rs (the tech matrix default) — it keeps no origin per value, which `--print-config` needs. The board's line is updated to this decision.

### Layers

| Layer | Origin text | Notes |
|---|---|---|
| Defaults | `default` | every settings key but `model`; `prompt_template` and `rules` have none |
| File | the path as given, e.g. `smartsa.yaml` | path: `-c` > `SMARTSA_CONFIG` > `./smartsa.yaml`; missing file is `NotFound` |
| Env | `env <VAR>` | `SMARTSA_<KEY>`, `__` one level down, `rules__<ID>__…` → `rules.<ID>.…` (id kept as written, the rest lower case), else `settings.<key>`; value parsed as YAML |
| Flags | `flag <--flag>` | named flags first, then each `--set <path>=<value>` in order, value parsed as YAML |

- The env layer skips `SMARTSA_CONFIG`, `SMARTSA_LLM_API_KEY` and the variable that the file or flags name in `llm_api_key_env`; `SMARTSA_LLM_API_KEY_ENV` is an unknown key, as the board gives that key no env variable.
- `NO_COLOR` (non-empty) sets `settings.color = never` with origin `env NO_COLOR`, unless `SMARTSA_COLOR` is set.
- `--base <ref>` is both a mode and the flag of `settings.base`.

### API key

- `Loaded` holds `api_key: Option<Secret>`, read from the variable `llm_api_key_env` names; `Secret` has no `Display` and a `Debug` of `***`.
- A key `llm_api_key` or `api_key` anywhere in the file fails as `ApiKeyInFile` with the hint to put it in the variable `llm_api_key_env` names. clap has no key flag.
- `--print-config` prints `llm_api_key: set` or `not set`, with origin `env <VAR>`.

### Command line

- clap derive with `default-features = false` and `std, derive, help, usage, error-context, suggestions`: no clap colour, so owo-colors stays the one colour library (`terminal-output.md`).
- The mode flags form one clap `ArgGroup` with `multiple(false)`; `--range` parses `<a>..<b>` with a value parser whose error says how a range is written; `--diff-file -` becomes `Mode::Stdin`. No mode flag → `Mode::Base { base: settings.base }`.
- A clap error is rendered by our own error output: the error line is clap's first message line, plain; the hint comes from its kind — conflict: "pick one mode; run smartsa --help to see them", invalid value: "use one of: …" from clap's possible values, else "run smartsa --help to see every option". Help and version go to stdout with exit 0, before any config is read.
- `run(cli) -> ExitCode`: load the config, check `--rule`/`--skip-rule` ids, then `--print-config` prints and exits 0; any other run exits 0 for now.
- Every error goes to stderr as `error: <what>` and `hint: <what to do>`, exit 2, stdout empty. Error colour is decided from `--color`/`--no-color`, `SMARTSA_COLOR`, `NO_COLOR`, `TERM=dumb`, `FORCE_COLOR=1` and whether stderr is a terminal, never from the file (it may be the broken part).

### `--print-config` output

- One line per value: `<key path>: <value>  # from <origin>`, padded to one column up to 60 characters; `mode:` first, then settings in the example file's key order, `llm_api_key`, `prompt_template`, then rules in file order with their fields in the example's order.
- A multi-line string prints as `<N lines>`; a string with `#`, `: `, a leading special character or no text is double-quoted; a scalar list prints as a flow list.

### Tests

| Scenario | Level |
|---|---|
| lint-cli: Two modes at once are refused | E2E |
| lint-cli: No mode checks the branch against the base | E2E |
| lint-cli: A diff from standard input is a mode | E2E |
| lint-cli: A range needs two refs | E2E |
| lint-cli: Help lists the options | E2E |
| lint-cli: Version is printed | E2E |
| lint-cli: An unknown option fails | E2E |
| lint-cli: A bad option value fails | E2E |
| lint-cli: An unknown rule id fails | E2E |
| lint-cli: Piped error output has no colour | E2E |
| lint-cli: Colour can be forced | E2E |
| settings: The file beats the default | E2E |
| settings: The environment beats the file | E2E |
| settings: A named option beats the environment | E2E |
| settings: A generic set option reaches any key | E2E |
| settings: A rule is changed by its id | E2E |
| settings: A list is set as YAML | E2E |
| settings: An unknown environment key fails | E2E |
| settings: Another settings file is used | E2E |
| settings: A missing settings file fails | E2E |
| settings: An unknown key fails | E2E |
| settings: A missing rule field fails | E2E |
| settings: A bad value fails | E2E |
| settings: A language in two sets fails | E2E |
| settings: A duplicate rule id fails | E2E |
| settings: The example file passes the check | E2E |
| settings: A key in the file fails | E2E |
| settings: The key value is never shown | E2E |
| settings: Each value shows its layer | E2E |

- E2E: cucumber-rs `=0.23.0` in `e2e/`, one `.feature` per capability (`lint_cli.feature`, `settings.feature`), one `Rule:` per requirement, tags `@e2e @lint_cli` / `@e2e @settings`. Steps run `SUT_BIN` in a fresh temp folder with a cleared environment (only `PATH` kept), stdin and stderr piped, and assert exit code, stdout and stderr.
- Unit: plain `#[test]` beside the code for the merge order, env key mapping, rules keyed by id, error-to-layer mapping, the domain checks, mode text, value printing and the colour choice.
- The clap adapter gets no separate integration or slice test: its transport is the process, which the E2E tests drive with the real core and no infra to fake.
- AGENTS.md § Gherkin: Gherkin only at the E2E level, in `e2e/tests/features/`; § How to verify a change gets the commands below.

### Commands

| Recipe | Runs |
|---|---|
| `just test` | `cargo test --workspace` |
| `just e2e [filter]` | builds `smartsa`, then cucumber in `e2e/` with `SUT_BIN`, tags `@e2e and not @wip`, `--name <filter>` when given |
| `just lint` | clippy on both workspaces, `-D warnings` |
| `just fmt-check` | `cargo fmt --all --check` on both workspaces |
| `just check` | fmt-check, lint, test, e2e |

- Every public recipe runs its private body through `~/.claude/bin/with-machine-lock` when that file exists, else directly (contributors have no kit).
- TDD Red/Green: `cargo test -p smartsa <test name>` for a unit test, `just e2e "<scenario name>"` for an E2E scenario. Once per change: `kit verify` (`checks.before_merge: just check` in `.claude/kit.yaml`).
- Dependencies are pinned to exact versions (`exact-versions.md`); workspace lints are the tech matrix's clippy set.

## Interface mock

[CLI output mock](mock/cli-output.page.yaml) — `--help`, `--print-config` and the error lines, with their colours.

## Risks / Trade-offs

- [Own merge code instead of a library] → small (flat map, one pass) and fully unit-tested; the decoder still uses serde for types and unknown keys.
- [Env rule ids kept as written] → an env variable reaches only an upper-case rule id; the example file's ids are all upper case; `--set` reaches any id.
- [A run that passes does nothing yet] → no spec scenario promises more; `code-pieces` gives the modes their effect.
- [E2E only for the CLI adapter] → slower than in-process tests; the suite is ~30 scenarios on a small binary.
