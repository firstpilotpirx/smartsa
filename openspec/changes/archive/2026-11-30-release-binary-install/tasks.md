## 1. Release build and `just install`

Files: `justfile`, `.claude/kit.yaml`, `.gitignore`
Needs: none

- [x] 1.1 Add the `release-build` recipe: `cargo build --release -p smartsa` in the code workspace, copy the binary (honouring `CARGO_TARGET_DIR`) to `bin/smartsa` at the repo root
- [x] 1.2 Add the `install` recipe: `release-build`, then copy `bin/smartsa` with mode 755 to `${SMARTSA_INSTALL_DIR:-$HOME/.local/bin}`, creating the folder
- [x] 1.3 Set `release.build: just release-build`, `release.artifacts: [bin/smartsa]`, `release.archive: smartsa-aarch64-apple-darwin.tar.gz` in `.claude/kit.yaml`; add `/bin/` and `/dist/` to `.gitignore`
- [x] 1.4 Run `just release-build` once and check that `bin/smartsa --version` prints the version ("A release has the binary and its checksum" is proven at the release stage)
- [x] 1.5 Commit the group

## 2. E2E harness and the latest release

Files: `justfile`, `AGENTS.md`, `install.sh`, `smartsa/e2e/tests/features/install.feature`, `smartsa/e2e/tests/steps/install.rs`, `smartsa/e2e/tests/steps/stub_releases.rs`, `smartsa/e2e/tests/steps/mod.rs`, `smartsa/e2e/tests/steps/world.rs`
Needs: 1

- [x] 2.1 Red: `install.feature` with `Rule: Install the latest release` and scenario "No version given installs the latest release" (`@install @e2e`); a stub release server serving built archives and checksums at `latest/download/<asset>` and `download/<tag>/<asset>`; steps that run `sh install.sh` with `HOME`, `PATH` (fake `uname` first) and `SMARTSA_RELEASES_URL`
- [x] 2.2 Green: `install.sh` downloads the latest archive and its checksum, unpacks `bin/smartsa` in a temp folder, installs it and prints the mock's lines with `smartsa --version`
- [x] 2.3 Make the `_recipes` recipe run `shellcheck` on `install.sh`
- [x] 2.4 Widen the E2E row of `AGENTS.md` § Gherkin: "against the built binary named by `SUT_BIN`, or the repo's `install.sh` run as a child process"
- [x] 2.5 Commit the group

## 3. Install a given version

Files: `install.sh`, `smartsa/e2e/tests/features/install.feature`, `smartsa/e2e/tests/steps/install.rs`
Needs: 2

- [x] 3.1 Red: test for "A given tag installs that release"
- [x] 3.2 Green: make "A given tag installs that release" pass (`--version`)
- [x] 3.3 Red: test for "A version from the environment installs that release"
- [x] 3.4 Green: make "A version from the environment installs that release" pass (`SMARTSA_VERSION`)
- [x] 3.5 Red: test for "A version without the leading v names the same tag"
- [x] 3.6 Green: make "A version without the leading v names the same tag" pass
- [x] 3.7 Red: test for "A missing release fails clearly"
- [x] 3.8 Green: make "A missing release fails clearly" pass
- [x] 3.9 Commit the group

## 4. Check the archive before installing

Files: `install.sh`, `smartsa/e2e/tests/features/install.feature`, `smartsa/e2e/tests/steps/install.rs`
Needs: 3

- [x] 4.1 Red: test for "A damaged archive is not installed"
- [x] 4.2 Green: make "A damaged archive is not installed" pass
- [x] 4.3 Commit the group

## 5. Only supported platforms are installed

Files: `install.sh`, `smartsa/e2e/tests/features/install.feature`, `smartsa/e2e/tests/steps/install.rs`
Needs: 4

- [x] 5.1 Red: test for "An unsupported platform fails clearly"
- [x] 5.2 Green: make "An unsupported platform fails clearly" pass
- [x] 5.3 Commit the group

## 6. Install folder

Files: `install.sh`, `smartsa/e2e/tests/features/install.feature`, `smartsa/e2e/tests/steps/install.rs`
Needs: 5

- [x] 6.1 Red: test for "The default folder is the local bin folder in the home directory"
- [x] 6.2 Green: make "The default folder is the local bin folder in the home directory" pass
- [x] 6.3 Red: test for "A given folder is used"
- [x] 6.4 Green: make "A given folder is used" pass (`--dir`, `SMARTSA_INSTALL_DIR`)
- [x] 6.5 Red: test for "A folder outside PATH is warned about"
- [x] 6.6 Green: make "A folder outside PATH is warned about" pass
- [x] 6.7 Red: test for "A folder on PATH gets no warning"
- [x] 6.8 Green: make "A folder on PATH gets no warning" pass
- [x] 6.9 Commit the group

## 7. README and release

Files: `README.md`, `smartsa/smartsa/Cargo.toml`, `smartsa/smartsa/Cargo.lock`, `smartsa/e2e/Cargo.lock`
Needs: 1, 2, 3, 4, 5, 6

- [x] 7.1 Add the README install section: the `curl … | sh` line, the given-version line, the download-then-run form, `just install` for a branch, and that only macOS on Apple Silicon has a binary
- [x] 7.2 Bump `[workspace.package] version` in `smartsa/smartsa/Cargo.toml` to 0.18.0
- [x] 7.3 Commit the group

## Manual checks

None: the release stage of this change checks that release v0.18.0 holds the archive and its checksum.

## 8. Review follow-up: option-over-environment and missing checksum

Files: `smartsa/e2e/tests/features/install.feature`, `smartsa/e2e/tests/steps/install.rs`, `smartsa/e2e/tests/steps/stub_releases.rs`
Needs: 7

- [x] 8.1 Red/Green: E2E scenarios "The version option wins over the environment", "A missing checksum file stops the install", "A folder from the environment is used", "The folder option wins over the environment" (behavior already in `install.sh`; prove each fails when its check is broken on purpose)
- [x] 8.2 Drop the stale `#[allow(dead_code)]` on the stub's `requests()`
- [x] 8.3 Commit the group
