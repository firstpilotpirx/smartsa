# smartsa task runner. Every public recipe runs its private body through the
# machine lock when the kit is installed (~/.claude/bin/with-machine-lock), else directly.

set shell := ["bash", "-euo", "pipefail", "-c"]
set positional-arguments

export ROOT_DIR := justfile_directory()
export CODE_DIR := justfile_directory() / "smartsa/smartsa"
export E2E_DIR := justfile_directory() / "smartsa/e2e"

lock_bin := home_directory() / ".claude/bin/with-machine-lock"
lock := if path_exists(lock_bin) == "true" { lock_bin } else { "" }
just := just_executable() + " --justfile " + justfile()

# Analyzer pins (tech-matrix-rust.md § Static Analysis Stack) and their install commands.
rca_pin := "0.0.25"
rca_install := "cargo install rust-code-analysis-cli --version 0.0.25 --locked"
deny_pin := "0.20.2"
deny_install := "cargo install cargo-deny --version 0.20.2 --locked"
machete_pin := "0.9.2"
machete_install := "cargo install cargo-machete --version 0.9.2 --locked"
geiger_pin := "0.14.0"
geiger_install := "cargo install cargo-geiger --version 0.14.0 --locked"
llvm_cov_pin := "0.9.1"
llvm_cov_install := "cargo install cargo-llvm-cov --version 0.9.1 --locked"
modules_pin := "0.28.0"
modules_install := "cargo install cargo-modules --version 0.28.0 --locked"
typos_pin := "1.51.1"
typos_install := "cargo install typos-cli --version 1.51.1 --locked"
shellcheck_pin := "0.11.0"
shellcheck_install := "brew install shellcheck"
perlcritic_pin := "1.156"
perlcritic_install := "cpanm Perl::Critic@1.156"
jscpd_pin := "5.4.2"
jscpd_install := "npm install --global jscpd@5.4.2"

# List the recipes.
default:
    @{{ just }} --list

# Unit and integration tests of the code workspace; the filter goes to libtest.
test *filter:
    {{ lock }} {{ just }} _test "$@"

# Slice and component cucumber targets; the filter goes to cucumber's --name.
features *filter:
    {{ lock }} {{ just }} _features "$@"

# Build smartsa, then run the E2E scenarios tagged @e2e and not @wip; the filter goes to --name.
e2e *filter:
    {{ lock }} {{ just }} _e2e "$@"

# Clippy on both workspaces, every warning an error.
lint:
    {{ lock }} {{ just }} _lint

# rustfmt check on both workspaces.
fmt-check:
    {{ lock }} {{ just }} _fmt-check

# Complexity metrics per function; fails when a source file cannot be parsed.
complexity:
    {{ lock }} {{ just }} _complexity

# Advisories, licenses, bans and sources of the code workspace.
deny:
    {{ lock }} {{ just }} _deny

# Unused dependencies in both workspaces.
machete:
    {{ lock }} {{ just }} _machete

# unsafe uses of the project's own crates against metrics/unsafe.tsv.
unsafe-count:
    {{ lock }} {{ just }} _unsafe-count

# Line and branch coverage of the code workspace.
coverage:
    {{ lock }} {{ just }} _coverage

# Module dependency cycles of every crate.
modules:
    {{ lock }} {{ just }} _modules

# Spelling in code, comments and docs.
typos:
    {{ lock }} {{ just }} _typos

# shellcheck and perlcritic on the recipe bodies, scripts/*.sh and install.sh.
recipes:
    {{ lock }} {{ just }} _recipes

# Copy-paste detection against the threshold in .jscpd.json.
dup:
    {{ lock }} {{ just }} _dup

# Build smartsa in release mode and copy the binary to bin/smartsa at the repo root.
release-build:
    {{ lock }} {{ just }} _release-build

# Build smartsa in release mode and install it into ${SMARTSA_INSTALL_DIR:-$HOME/.local/bin}.
install:
    {{ lock }} {{ just }} _install

# Every check, before merge.
check: fmt-check lint complexity deny machete unsafe-count modules typos recipes dup test features e2e coverage

_test *filter:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "$CODE_DIR"
    cargo test --workspace --all-features --lib --bins --test '*_test' -- "$@"

_features *filter:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "$CODE_DIR"
    args=()
    if [ "$#" -gt 0 ]; then
        args=(--name "$*")
    fi
    for dir in components/*/; do
        pkg="$(basename "$dir")"
        for target in slice_features component_features; do
            if [ -f "${dir}tests/${target}.rs" ]; then
                cargo test -p "$pkg" --all-features --test "$target" -- ${args[@]+"${args[@]}"}
            fi
        done
    done

_e2e *filter:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "$CODE_DIR"
    cargo build -p smartsa
    SUT_BIN="${CARGO_TARGET_DIR:-$CODE_DIR/target}/debug/smartsa"
    export SUT_BIN
    # cucumber refuses --tags together with --name: a name filter picks the scenarios alone.
    args=(--tags "@e2e and not @wip")
    if [ "$#" -gt 0 ]; then
        args=(--name "$*")
    fi
    cd "$E2E_DIR"
    cargo test --test cucumber_e2e -- "${args[@]}"

_release-build:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "$CODE_DIR"
    cargo build --release -p smartsa
    mkdir -p "$ROOT_DIR/bin"
    install -m 755 "${CARGO_TARGET_DIR:-$CODE_DIR/target}/release/smartsa" "$ROOT_DIR/bin/smartsa"
    echo "built: $ROOT_DIR/bin/smartsa"

_install: _release-build
    #!/usr/bin/env bash
    set -euo pipefail
    dir="${SMARTSA_INSTALL_DIR:-$HOME/.local/bin}"
    mkdir -p "$dir"
    install -m 755 "$ROOT_DIR/bin/smartsa" "$dir/smartsa"
    echo "installed: $dir/smartsa"

_lint:
    #!/usr/bin/env bash
    set -euo pipefail
    for dir in "$CODE_DIR" "$E2E_DIR"; do
        (cd "$dir" && cargo clippy --all-targets --all-features -- -D warnings)
    done

_fmt-check:
    #!/usr/bin/env bash
    set -euo pipefail
    for dir in "$CODE_DIR" "$E2E_DIR"; do
        (cd "$dir" && cargo fmt --all --check)
    done

_complexity: _require-rust-code-analysis-cli
    #!/usr/bin/env bash
    set -euo pipefail
    out="$CODE_DIR/target/complexity"
    rm -rf "$out"
    mkdir -p "$out"
    warnings="$(rust-code-analysis-cli -m -w -O json -o "$out" \
        -p "$CODE_DIR/apps" -p "$CODE_DIR/components" -p "$CODE_DIR/arch" -p "$E2E_DIR/src" -p "$E2E_DIR/tests" \
        -I '*.rs' 2>&1 >/dev/null)"
    if [ -n "$warnings" ]; then
        echo "$warnings" >&2
        echo "error: rust-code-analysis-cli could not analyze every source file" >&2
        exit 1
    fi
    failed=0
    while IFS= read -r -d '' file; do
        if rust-code-analysis-cli -d -p "$file" | grep -Eq '\{(ERROR|MISSING)[: ]'; then
            echo "error: rust-code-analysis-cli cannot parse $file" >&2
            failed=1
        fi
    done < <(find "$CODE_DIR/apps" "$CODE_DIR/components" "$CODE_DIR/arch" "$E2E_DIR/src" "$E2E_DIR/tests" -name '*.rs' -not -path '*/target/*' -print0)
    if [ "$failed" -ne 0 ]; then
        exit 1
    fi
    echo "complexity metrics: $out"

_deny: _require-cargo-deny
    #!/usr/bin/env bash
    set -euo pipefail
    cd "$CODE_DIR"
    cargo deny check advisories licenses bans sources

_machete: _require-cargo-machete
    #!/usr/bin/env bash
    set -euo pipefail
    cargo machete "$CODE_DIR" "$E2E_DIR"

_unsafe-count: _require-cargo-geiger
    #!/usr/bin/env bash
    set -euo pipefail
    record="$ROOT_DIR/metrics/unsafe.tsv"
    failed=0
    while IFS=$'\t' read -r crate manifest; do
        report="$(cargo geiger --manifest-path "$manifest" --all-features --output-format Json --quiet 2>/dev/null)"
        count="$(jq --arg name "$crate" '[.packages[] | select(.package.id.name == $name) | .unsafety | (.used, .unused) | .[] | objects | .unsafe_] | add // 0' <<<"$report")"
        allowed="$(awk -F '\t' -v c="$crate" '$1 == c { print $2 }' "$record")"
        if [ -z "$allowed" ]; then
            echo "error: $crate has no line in metrics/unsafe.tsv (found $count)" >&2
            failed=1
        elif [ "$count" -gt "$allowed" ]; then
            echo "error: $crate has $count unsafe uses, the record is $allowed" >&2
            failed=1
        elif [ "$count" -lt "$allowed" ]; then
            echo "error: $crate has $count unsafe uses, below the record $allowed; write $count to metrics/unsafe.tsv" >&2
            failed=1
        else
            echo "$crate: $count unsafe uses"
        fi
    done < <(cd "$CODE_DIR" && cargo metadata --format-version 1 --no-deps | jq -r '.packages[] | [.name, .manifest_path] | @tsv'; cd "$E2E_DIR" && cargo metadata --format-version 1 --no-deps | jq -r '.packages[] | [.name, .manifest_path] | @tsv')
    exit "$failed"

_coverage: _require-cargo-llvm-cov
    #!/usr/bin/env bash
    set -euo pipefail
    cd "$CODE_DIR"
    cargo llvm-cov --workspace --all-features

_modules: _require-cargo-modules
    #!/usr/bin/env bash
    set -euo pipefail
    for dir in "$CODE_DIR" "$E2E_DIR"; do
        cd "$dir"
        while IFS=$'\t' read -r pkg kind name; do
            # `--acyclic` checks the graph before the filters, so a type and its
            # own method count as a cycle; check the module "uses" graph instead.
            if [ "$kind" = "lib" ]; then target=(--lib); else target=(--bin "$name"); fi
            graph="$(cargo modules dependencies --all-features -p "$pkg" "${target[@]}" \
                --no-fns --no-types --no-traits --no-externs --no-sysroot --no-owns)"
            cycles="$(grep -- '->' <<<"$graph" \
                | sed -E 's/^[[:space:]]*"([^"]+)" -> "([^"]+)".*/\1 \2/' \
                | tsort 2>&1 >/dev/null || true)"
            if grep -q 'cycle' <<<"$cycles"; then
                echo "error: $pkg ($kind $name) has a module cycle:" >&2
                echo "$cycles" >&2
                exit 1
            fi
            echo "$pkg ($kind $name): no module cycles"
        done < <(cargo metadata --format-version 1 --no-deps | jq -r '.packages[] | .name as $p | .targets[] | select(.kind[0] == "lib" or .kind[0] == "bin") | [$p, .kind[0], .name] | @tsv')
    done

_typos: _require-typos
    #!/usr/bin/env bash
    set -euo pipefail
    cd "$ROOT_DIR"
    typos --config _typos.toml

_recipes: _require-shellcheck _require-perlcritic
    #!/usr/bin/env bash
    set -euo pipefail
    root="$ROOT_DIR"
    work="$(mktemp -d)"
    trap 'rm -rf "$work"' EXIT
    failed=0
    while read -r name; do
        just --justfile "$root/justfile" --show "$name" | tail -n +2 | sed -e 's/^    //' > "$work/$name"
        first="$(head -n 1 "$work/$name")"
        case "$first" in
            *bash*) shellcheck "$work/$name" || failed=1 ;;
            *perl*) perlcritic --stern "$work/$name" || failed=1 ;;
            '#!'*) echo "error: recipe $name has a shebang with no linter: $first" >&2; failed=1 ;;
            *) ;;
        esac
    done < <(just --justfile "$root/justfile" --dump --dump-format json | jq -r '.recipes | to_entries[] | select(.value.shebang) | .key')
    for script in "$root"/scripts/*.sh; do
        [ -e "$script" ] || continue
        shellcheck "$script" || failed=1
    done
    # POSIX mode comes from the script's #!/bin/sh line.
    shellcheck "$root/install.sh" || failed=1
    exit "$failed"

_dup: _require-jscpd
    #!/usr/bin/env bash
    set -euo pipefail
    cd "$ROOT_DIR"
    jscpd --config .jscpd.json

_require-rust-code-analysis-cli: (_require-tool "rust-code-analysis-cli" "rust-code-analysis-cli --version" rca_pin rca_install)

_require-cargo-deny: (_require-tool "cargo-deny" "cargo deny --version" deny_pin deny_install)

_require-cargo-machete: (_require-tool "cargo-machete" "cargo machete --version" machete_pin machete_install)

_require-cargo-geiger: (_require-tool "cargo-geiger" "cargo geiger --version" geiger_pin geiger_install)

_require-cargo-llvm-cov: (_require-tool "cargo-llvm-cov" "cargo llvm-cov --version" llvm_cov_pin llvm_cov_install)

_require-cargo-modules: (_require-tool "cargo-modules" "cargo modules --version" modules_pin modules_install)

_require-typos: (_require-tool "typos" "typos --version" typos_pin typos_install)

_require-shellcheck: (_require-tool "shellcheck" "shellcheck --version" shellcheck_pin shellcheck_install)

_require-perlcritic: (_require-tool "perlcritic" "perlcritic --version" perlcritic_pin perlcritic_install)

_require-jscpd: (_require-tool "jscpd" "jscpd --version" jscpd_pin jscpd_install)

# Fails when the tool is missing or at another version than its pin; installs nothing.
_require-tool name version_cmd pin install:
    #!/usr/bin/env bash
    set -euo pipefail
    name="$1"
    pin="$3"
    install="$4"
    read -r -a cmd <<<"$2"
    if ! installed="$("${cmd[@]}" 2>/dev/null)"; then
        echo "error: $name is not installed (pinned: $pin)" >&2
        echo "hint: install it with: $install" >&2
        exit 1
    fi
    if ! grep -Eq "(^|[^0-9.])${pin//./\\.}([^0-9.]|\$)" <<<"$installed"; then
        echo "error: $name is at another version: installed \"$(head -n 1 <<<"$installed")\", pinned $pin" >&2
        echo "hint: install the pinned version with: $install" >&2
        exit 1
    fi
