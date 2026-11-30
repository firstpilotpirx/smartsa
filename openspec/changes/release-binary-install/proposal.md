## Why

To test a proposed change, the user needs a fast way to put smartsa on the machine. Today there is no way: `smartsa` is not on PATH, the repo has no install command, and GitHub release v0.17.0 has no binary attached. `kit release` already builds releases locally and can attach files (`release.build`, `release.artifacts`, `release.archive` in `.claude/kit.yaml`), but smartsa sets none of them. The user wants a permanent install path, the way tools spread without Homebrew: a script that downloads the binary from GitHub and installs it. Releases stay a local process on the user's Mac; there is no CI.

## What Changes

- Releases stay local: `kit release` builds the `smartsa` binary in release mode and attaches `smartsa-aarch64-apple-darwin.tar.gz` with its `.sha256` to each GitHub release. The archive name holds no version, so the same name works for the latest release and for a given tag.
- A new `install.sh` at the repo root, run as `curl -fsSL https://raw.githubusercontent.com/firstpilotpirx/smartsa/main/install.sh | sh`.
- `install.sh` installs the latest release by default, or a given tag (`--version vX.Y.Z` or `SMARTSA_VERSION`).
- `install.sh` finds the OS and CPU, and fails with a clear message when no binary exists for them.
- `install.sh` checks the archive against its `.sha256` before installing; a mismatch installs nothing.
- `install.sh` installs to `~/.local/bin` by default (`--dir` or `SMARTSA_INSTALL_DIR` to change it) and warns when that folder is not on PATH.
- A `just install` recipe builds and installs the current checkout into the same folder, to test a branch that is not merged.
- E2E scenarios check `install.sh` against a local stub of the GitHub release downloads; no test touches the network.
- A README install section.

Current stage: PoC. Target stage: PoC.
Scope: release archive config for `kit release`, `install.sh`, `just install`, their E2E tests and the README section.
Acceptance bar: after `kit release` of this change, release v0.18.0 has the archive and its checksum; `install.sh` with no version installs the latest release, with a tag installs that one, and `smartsa --version` prints the installed version.
Out of scope: CI builds, Homebrew, cargo-dist, signing and notarization, Linux and macOS Intel binaries (only the local Mac's macOS arm64 is built), a Windows installer.
Interface: CLI/TUI (`install.sh` and its output).

## Capabilities

### New Capabilities

- `install`: get a released smartsa binary onto the machine, the latest or a given version, with a checksum check.

## Impact

- `.claude/kit.yaml` (`release.build`, `release.artifacts`, `release.archive`)
- `install.sh` (new)
- `justfile` (`release-build` and `install` recipes; `shellcheck` on `install.sh`)
- `.gitignore` (`/bin/`, `/dist/`)
- `smartsa/e2e/tests/features/install.feature` and its steps (new)
- `README.md` install section
- `AGENTS.md` § Gherkin E2E row (also `install.sh` as a system under test)

## Open points

None: the scope and every choice were agreed at explore; see `design.md`.

Owner approval (design gate, 2026-11-30): «Да, делай» to the plan and the mock, including the widened E2E row of `AGENTS.md` § Gherkin (`install.sh` run as a child process as a system under test).

## Release

SemVer: MINOR — adds a new way to install smartsa.
Target version: 0.18.0.
