# SmartSA

Smart Static Analyzer: a linter that runs a local LLM to find semantic bugs that rule-based linters cannot see.

A rule-based linter checks syntax and fixed patterns. SmartSA asks a local model one yes/no question per rule about a small piece of code, for example:

- Does a method named like a query (`getUser`) write data or send events?
- Does a doc comment say the opposite of what the code does?
- Does an error message contradict the condition that throws it?

Each answer comes with a quote from the code, so a person can check it in seconds.

## Status

Early stage: no code yet. Work is planned as OpenSpec changes in [`openspec/`](openspec/).

Research drafts:

- [Rule catalog](docs/rule-catalog.md): every rule the linter may check.
- [Spec](docs/smartsa-spec.md): goals, decisions, config format and how the linter works.
- [Example config](docs/smartsa.example.yaml): the agreed config format with 10 rules.

## Install

Only macOS on Apple Silicon has a ready binary. Install the latest release into `~/.local/bin`:

```sh
curl -fsSL https://raw.githubusercontent.com/firstpilotpirx/smartsa/main/install.sh | sh
```

Install a given release (`SMARTSA_VERSION=v0.18.0` works too):

```sh
curl -fsSL https://raw.githubusercontent.com/firstpilotpirx/smartsa/main/install.sh | sh -s -- --version v0.18.0
```

To read the script before it runs, download it first:

```sh
curl -fsSLO https://raw.githubusercontent.com/firstpilotpirx/smartsa/main/install.sh
less install.sh
sh install.sh
```

The script checks the archive against its SHA-256 checksum before it installs anything. `--dir <path>` or `SMARTSA_INSTALL_DIR` picks another folder; the script warns when that folder is not on `PATH`.

To try a branch that is not merged yet, build and install the checkout into the same folder:

```sh
just install
```

On other platforms, build from source: `cargo install --git https://github.com/firstpilotpirx/smartsa smartsa`.

Releases are built on the maintainer's Apple Silicon Mac by `kit release`; each one carries `smartsa-aarch64-apple-darwin.tar.gz` and its `.sha256`.

## Principles

- **Local first.** The model runs on your machine; your code is not sent to a remote service.
- **Cheap pre-filters.** A fast deterministic check decides whether a rule runs at all, so the model is called only where it can matter.
- **Measured rules.** A rule stays enabled only when its precision is measured on real code.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
