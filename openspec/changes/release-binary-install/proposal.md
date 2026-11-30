## Why

To test a proposed change, the user needs a fast way to put smartsa on the machine. Today there is no way: `smartsa` is not on PATH, the repo has no install command, and GitHub release v0.17.0 has no binary attached. `kit release` already builds releases locally and can attach files (`release.build`, `release.artifacts`, `release.archive` in `.claude/kit.yaml`), but smartsa sets none of them. The user wants a permanent install path, the way tools spread without Homebrew: a script that downloads the binary from GitHub and installs it.

## What Changes

- Releases stay local: `kit release` builds the `smartsa` binary in release mode and attaches `smartsa-vX.Y.Z-<platform>.tar.gz` with its `.sha256` to each GitHub release. The archive holds the bare `smartsa` binary at its root.
- A new `install.sh` at the repo root, run as `curl -fsSL https://raw.githubusercontent.com/<owner>/smartsa/main/install.sh | sh`.
- `install.sh` installs the latest release by default, or a given tag (`--version vX.Y.Z` or an environment variable).
- `install.sh` finds the OS and CPU, and fails with a clear message when the release has no archive for them.
- `install.sh` checks the archive against its `.sha256` before installing.
- `install.sh` installs to `~/.local/bin` by default (overridable) and warns when that folder is not on PATH.
- A `just install` recipe installs the current checkout, to test a branch that is not merged.

Current stage: PoC. Target stage: PoC.
Scope: release archive config for `kit release`, `install.sh`, `just install`.
Acceptance bar: after `kit release`, the GitHub release has the archive and its checksum; `install.sh` with no flag installs the latest release, with a tag installs that one, and `smartsa --version` prints the installed version.
Out of scope: CI builds, Homebrew, cargo-dist, signing and notarization, Linux and macOS Intel binaries (only the local Mac's macOS arm64 is built).
Interface: CLI/TUI (`install.sh` and its output).

## Capabilities

### New Capabilities

- `install`: get a released smartsa binary onto the machine, latest or by tag, and install the current checkout for testing.

## Impact

- `.claude/kit.yaml` (`release.build`, `release.artifacts`, `release.archive`)
- `install.sh` (new)
- `justfile` (`install` recipe)
- README install section

## Open points

- The flag and environment variable names for the tag: proposed `--version vX.Y.Z` and `SMARTSA_VERSION`.
- The install folder override: proposed `--dir <path>` and `SMARTSA_INSTALL_DIR`.
- How the script finds the latest tag: proposed the GitHub `releases/latest` redirect, so no API token or `jq` is needed.
- How to test `install.sh` without the network: proposed an E2E scenario against a local stub of the release download URL.
- Whether `just install` uses `cargo install --path` (into `~/.cargo/bin`) or copies into the same folder as `install.sh`: proposed the same folder, so one `smartsa` is on PATH.

## Release

SemVer: MINOR — adds a new way to install smartsa.
Target version: 0.18.0.
