## 1. Release build and `just install`

Files: `justfile`, `.claude/kit.yaml`, `.gitignore`
Needs: none

- [ ] 1.1 Add the `release-build` recipe: `cargo build --release -p smartsa` in the code workspace, copy the binary (honouring `CARGO_TARGET_DIR`) to `bin/smartsa` at the repo root
- [ ] 1.2 Add the `install` recipe: `release-build`, then copy `bin/smartsa` with mode 755 to `${SMARTSA_INSTALL_DIR:-$HOME/.local/bin}`, creating the folder
- [ ] 1.3 Set `release.build: just release-build`, `release.artifacts: [bin/smartsa]`, `release.archive: smartsa-aarch64-apple-darwin.tar.gz` in `.claude/kit.yaml`; add `/bin/` and `/dist/` to `.gitignore`
- [ ] 1.4 Run `just release-build` once and check that `bin/smartsa --version` prints the version ("A release has the binary and its checksum" is proven at the release stage)
- [ ] 1.5 Commit the group

## 2. E2E harness and the latest release

Files: `justfile`, `AGENTS.md`, `install.sh`, `smartsa/e2e/tests/features/install.feature`, `smartsa/e2e/tests/steps/install.rs`, `smartsa/e2e/tests/steps/stub_releases.rs`, `smartsa/e2e/tests/steps/mod.rs`, `smartsa/e2e/tests/steps/world.rs`
Needs: 1

- [ ] 2.1 Red: `install.feature` with `Rule: Install the latest release` and scenario "No version given installs the latest release" (`@install @e2e`); a stub release server serving built archives and checksums at `latest/download/<asset>` and `download/<tag>/<asset>`; steps that run `sh install.sh` with `HOME`, `PATH` (fake `uname` first) and `SMARTSA_RELEASES_URL`
- [ ] 2.2 Green: `install.sh` downloads the latest archive and its checksum, unpacks `bin/smartsa` in a temp folder, installs it and prints the mock's lines with `smartsa --version`
- [ ] 2.3 Make the `_recipes` recipe run `shellcheck` on `install.sh`
- [ ] 2.4 Widen the E2E row of `AGENTS.md` § Gherkin: "against the built binary named by `SUT_BIN`, or the repo's `install.sh` run as a child process"
- [ ] 2.5 Commit the group

## 3. Install a given version

Files: `install.sh`, `smartsa/e2e/tests/features/install.feature`, `smartsa/e2e/tests/steps/install.rs`
Needs: 2

- [ ] 3.1 Red: test for "A given tag installs that release"
- [ ] 3.2 Green: make "A given tag installs that release" pass (`--version`)
- [ ] 3.3 Red: test for "A version from the environment installs that release"
- [ ] 3.4 Green: make "A version from the environment installs that release" pass (`SMARTSA_VERSION`)
- [ ] 3.5 Red: test for "A version without the leading v names the same tag"
- [ ] 3.6 Green: make "A version without the leading v names the same tag" pass
- [ ] 3.7 Red: test for "A missing release fails clearly"
- [ ] 3.8 Green: make "A missing release fails clearly" pass
- [ ] 3.9 Commit the group

## 4. Check the archive before installing

Files: `install.sh`, `smartsa/e2e/tests/features/install.feature`, `smartsa/e2e/tests/steps/install.rs`
Needs: 3

- [ ] 4.1 Red: test for "A damaged archive is not installed"
- [ ] 4.2 Green: make "A damaged archive is not installed" pass
- [ ] 4.3 Commit the group

## 5. Only supported platforms are installed

Files: `install.sh`, `smartsa/e2e/tests/features/install.feature`, `smartsa/e2e/tests/steps/install.rs`
Needs: 4

- [ ] 5.1 Red: test for "An unsupported platform fails clearly"
- [ ] 5.2 Green: make "An unsupported platform fails clearly" pass
- [ ] 5.3 Commit the group

## 6. Install folder

Files: `install.sh`, `smartsa/e2e/tests/features/install.feature`, `smartsa/e2e/tests/steps/install.rs`
Needs: 5

- [ ] 6.1 Red: test for "The default folder is the local bin folder in the home directory"
- [ ] 6.2 Green: make "The default folder is the local bin folder in the home directory" pass
- [ ] 6.3 Red: test for "A given folder is used"
- [ ] 6.4 Green: make "A given folder is used" pass (`--dir`, `SMARTSA_INSTALL_DIR`)
- [ ] 6.5 Red: test for "A folder outside PATH is warned about"
- [ ] 6.6 Green: make "A folder outside PATH is warned about" pass
- [ ] 6.7 Red: test for "A folder on PATH gets no warning"
- [ ] 6.8 Green: make "A folder on PATH gets no warning" pass
- [ ] 6.9 Commit the group

## 7. README and release

Files: `README.md`, `smartsa/smartsa/Cargo.toml`, `smartsa/smartsa/Cargo.lock`, `smartsa/e2e/Cargo.lock`
Needs: 1, 2, 3, 4, 5, 6

- [ ] 7.1 Add the README install section: the `curl … | sh` line, the given-version line, the download-then-run form, `just install` for a branch, and that only macOS on Apple Silicon has a binary
- [ ] 7.2 Bump `[workspace.package] version` in `smartsa/smartsa/Cargo.toml` to 0.18.0
- [ ] 7.3 Commit the group

## Manual checks

None: the release stage of this change checks that release v0.18.0 holds the archive and its checksum.
