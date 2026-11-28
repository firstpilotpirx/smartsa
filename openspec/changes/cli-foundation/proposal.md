## Why

smartsa has a finished design (the board under `docs/`: C4 levels L0–L4, `docs/architecture/cli-io.page.yaml`, `docs/smartsa.example.yaml`) and no code. Every later change needs the Rust workspace, the command line and the settings, so they come first.

## What Changes

- A Rust Cargo workspace with the `smartsa` binary and one library crate per component, laid out by the L3 components (`docs/architecture/smartsa-cli.page.yaml`) and the L4 pages of Command line and Config loader (`docs/modules/command-line/`, `docs/modules/config-loader/`).
- The command line with clap, every flag of `docs/architecture/cli-io.page.yaml`: the mode flags (`--base`, `--range`, `--uncommitted`, `--staged`, `--unstaged`, `--last-commit`, `--diff-file` with `-` for stdin, `--all`; they exclude each other; no flag means the branch against `settings.base`), `-c/--config`, `--rule`, `--skip-rule`, `--set`, `--print-config`, `--dry-run`, `--quiet`, `--verbose`, `--format text`, `--fail-on`, `--color`, `--no-color`, `--no-cache`, `--cache-dir`, the LLM flags, `--help`, `--version`. Here they are parsed and validated; later changes give them their effect.
- The settings in four layers, the later one wins key by key: a built-in default, the project's `smartsa.yaml`, an environment variable `SMARTSA_<KEY>` (`__` goes one level down, a rule is found by its id: `SMARTSA_RULES__N01__ENABLED`), a command-line flag (a named flag or `--set <path>=<value>`).
- `smartsa.yaml` is read and checked against the format of `docs/smartsa.example.yaml`, with the ten settings added at design (llm_url, llm_api_key_env, llm_timeout_seconds, llm_retries, parallel, base, fail_on, color, cache, cache_dir). An unknown key, a missing field, a bad value or a language in two sets of one rule is an error.
- The API key is read only from an environment variable, never from the file or a flag.
- `--print-config` prints the merged settings and rules with the layer each value came from.
- Errors go to stderr as `error: <what>` and `hint: <what to do>`, with exit code 2.
- The version starts at 0.1.0.
- This first code change settles the project's test layout: which test levels are Gherkin `.feature` scenarios and where they live, and the check commands of `AGENTS.md` § How to verify a change.

Current stage: idea. Target stage: PoC.
Scope: the workspace, the command line, the settings layers and the config check.
Acceptance bar: `smartsa --print-config` shows each value from the right layer for a sample file, an env variable and a flag; a broken `smartsa.yaml` exits 2 with a clear error; the tests prove both.
Out of scope: reading diffs, cutting code, asking the LLM, the report (later changes); a built-in rule catalog and layered rule files.
Interface: CLI.

## Capabilities

### New Capabilities

- `lint-cli`: the command line: modes, flags, exit code 2 on errors.
- `settings`: the settings layers, the format of `smartsa.yaml` and its check.

## Impact

- New: `rust-toolchain.toml`, `justfile`, the code workspace `smartsa/smartsa/` (app crate `smartsa`, component crates `command-line` and `config-loader`), the E2E workspace `smartsa/e2e/`.
- `.claude/kit.yaml`: the check command and build inputs.
- `docs/architecture/cli-io.page.yaml` and `docs/modules/config-loader/overview.page.yaml`, `docs/modules/command-line/overview.page.yaml`: the merge line, the ports, gateways and errors follow the design.
- `AGENTS.md`: § Gherkin and § How to verify a change get their values.

## Open points

- Which crate merges the layers: own merge code over key paths, the owner's choice at the plan review, over the tech matrix's config-rs and the board's proposed figment (design.md § Settings merge). YAML is read with `yaml_serde`, decode errors get their key path from `serde_path_to_error`, both the owner's choice.

## Release

SemVer: MINOR — the first feature release of a new tool.
Target version: 0.1.0.
