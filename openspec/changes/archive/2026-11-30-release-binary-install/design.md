# Design

## Context

`kit release` releases the version on `main` from the developer's Mac: it runs `release.build`, packs `release.artifacts` with `tar -czf <dist>/<archive> -C <repo root> <artifacts>`, writes `<archive>.sha256` (`<sum>  <name>`), tags, pushes and runs `gh release create` with both files. With no `release.archive` the name is `<repo folder>-<tag>-<platform>.tar.gz`; in a linked worktree the folder is the worktree's name, so smartsa must set the name. smartsa sets none of these keys today, so its releases hold no binary. The E2E workspace already runs a stub HTTP server on axum for the model; the same pattern serves fake release files.

## Goals / Non-Goals

**Goals:** a binary archive and checksum on every release, built locally; one `curl … | sh` command that installs the latest or a given release, checked by its checksum; `just install` for an unmerged branch; tests without network.

**Non-Goals:** CI, Homebrew, cargo-dist, signing, binaries for other platforms, a Windows installer, uninstall or self-update.

## Decisions

| Question | Chosen | Why | Rejected |
|---|---|---|---|
| Where releases are built | locally by `kit release` with `release.build: just release-build` | the user wants a local release process; kit already supports it | CI (GitHub Actions); cargo-dist (CI-only) |
| Build recipe | `just release-build`: `cargo build --release -p smartsa` in the code workspace, then copy the binary (honouring `CARGO_TARGET_DIR`) to `bin/smartsa` at the repo root | one place knows the target dir; `kit.yaml` stays a single command | the target path in `release.artifacts`: the archive would hold `smartsa/smartsa/target/release/smartsa` |
| Archive content | `bin/smartsa` (`release.artifacts: [bin/smartsa]`) | `tar -C <root>` keeps the relative path; the repo root already has a `smartsa/` folder, so a bare root file is impossible | a bare `smartsa` at the root |
| Archive name | `smartsa-aarch64-apple-darwin.tar.gz` (`release.archive`), no version | `releases/latest/download/<name>` and `releases/download/<tag>/<name>` both work with no API call | a versioned name: the latest needs the GitHub API |
| Script language | POSIX `sh` | `curl … \| sh` runs `sh`; no bash-only syntax | bash |
| Script lint | the `recipes` recipe runs `shellcheck` on `install.sh` too (POSIX mode from its `#!/bin/sh` line) | the tech matrix lints every shell script; today the loop covers only `scripts/*.sh` | moving the script under `scripts/`: the `curl` URL gets longer |
| Latest release | `<base>/latest/download/<asset>` | a GitHub redirect: no token, no `jq` | the GitHub API |
| Version option | `--version <v>` wins over `SMARTSA_VERSION`; a missing leading `v` is added | the common form of such scripts; the tag form is `vX.Y.Z` | flag only |
| Folder option | `--dir <path>` wins over `SMARTSA_INSTALL_DIR`; default `$HOME/.local/bin`, created when missing | no sudo; the XDG user bin folder | `/usr/local/bin`: needs sudo |
| Release URL in tests | `SMARTSA_RELEASES_URL` (default `https://github.com/firstpilotpirx/smartsa/releases`) | lets E2E point the script at a local stub | a test-only branch in the script |
| Platform check | `uname -s` and `uname -m`; only `Darwin` + `arm64`/`aarch64` is supported; checked before any download | only that binary is built | download, then fail |
| Checksum tool | `shasum -a 256` (macOS), else `sha256sum` | macOS ships `shasum`; Linux `sha256sum` | `openssl dgst` |
| Install step | download and unpack in a temp folder, check the sum before unpacking, copy `bin/smartsa` into the folder with mode 755 via a temp name and `mv` | a failure leaves the old binary in place | unpack straight into the folder |
| Result line | run the installed `smartsa --version` and print it | proves the binary runs | print the tag |
| Output | the agreed mock: `● → ✓ ⚠ ✗` with magenta, cyan, green, yellow, red; progress lines on stdout, errors on stderr; each stream plain (`[ok] [warn] [fail]`) when it is not a TTY, `NO_COLOR` is set or `TERM=dumb`, and colored again with `FORCE_COLOR=1`; colors by raw ANSI escapes | `terminal-output.md` palette and auto-disable; shell scripts may use raw ANSI | `gum`: an extra tool on the user's machine |
| Download progress | `curl --progress-bar` when stderr is a TTY, else silent | `terminal-output.md` asks for progress on steps over 1 s | no progress |
| `just install` | `just release-build`, then copy `bin/smartsa` to `${SMARTSA_INSTALL_DIR:-$HOME/.local/bin}` | one `smartsa` on PATH for releases and branches | `cargo install` into `~/.cargo/bin`: two copies on PATH |
| Ignored folders | `/bin/` and `/dist/` in `.gitignore` | build output | committing them |
| Version | MINOR, 0.18.0 | a new install capability | — |

## Interface mock

[install.sh output in every case](mock/install-output.page.yaml) — the agreed lines and colors of `install.sh`.

## Test levels

| Spec scenario | Level | Where |
|---|---|---|
| A release has the binary and its checksum | release stage of this change | `gh release view v0.18.0` lists both files; a release publishes to GitHub, so no automated test |
| No version given installs the latest release | E2E | `smartsa/e2e/tests/features/install.feature` |
| A given tag installs that release | E2E | `install.feature` |
| A version from the environment installs that release | E2E | `install.feature` |
| The version option wins over the environment | E2E | `install.feature` |
| A version without the leading v names the same tag | E2E | `install.feature` |
| A missing release fails clearly | E2E | `install.feature` |
| A damaged archive is not installed | E2E | `install.feature` |
| A missing checksum file stops the install | E2E | `install.feature` |
| An unsupported platform fails clearly | E2E | `install.feature` |
| The default folder is the local bin folder in the home directory | E2E | `install.feature` |
| A given folder is used | E2E | `install.feature` |
| A folder from the environment is used | E2E | `install.feature` |
| The folder option wins over the environment | E2E | `install.feature` |
| A folder outside PATH is warned about | E2E | `install.feature` |
| A folder on PATH gets no warning | E2E | `install.feature` |

The E2E steps run `sh <repo>/install.sh` as a child process with `HOME`, `PATH` and `SMARTSA_RELEASES_URL` set per scenario. A stub release server (axum, free local port) serves archives that the steps build: `bin/smartsa` is a fake executable shell script that prints `smartsa <version>`. A fake `uname` placed first on `PATH` reports the platform, so the scenarios do not depend on the test machine.

The system under test of these scenarios is the repo's `install.sh`, run as a child process, not the binary named by `SUT_BIN`. This widens the E2E row of `AGENTS.md` § Gherkin ("against the built binary named by `SUT_BIN`"): the row becomes "against the built binary named by `SUT_BIN`, or the repo's `install.sh` run as a child process". The owner approved it at this change's design gate (proposal § Open points).

## Risks / Trade-offs

- [The archive name says aarch64 but `kit release` could run on an Intel Mac] → the release is made only on the developer's Apple Silicon Mac; the README says so.
- [A `curl | sh` user cannot read the script first] → the README also shows the download-then-run form.
- [Binary not signed: Gatekeeper blocks files downloaded by a browser] → `curl` sets no quarantine flag, so the script's install runs; a browser download is not a supported path.
- [`just release-build` makes `kit release` slower] → release-mode build takes about a minute, once per release.
