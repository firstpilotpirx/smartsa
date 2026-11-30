#!/bin/sh
# Installs the smartsa binary from a GitHub release.
#
#   curl -fsSL https://raw.githubusercontent.com/firstpilotpirx/smartsa/main/install.sh | sh
#
# SMARTSA_RELEASES_URL names another release server (tests use a local stub).
set -eu

RELEASES_URL="${SMARTSA_RELEASES_URL:-https://github.com/firstpilotpirx/smartsa/releases}"
PLATFORM="aarch64-apple-darwin"
ASSET="smartsa-${PLATFORM}.tar.gz"

# Succeeds when the stream on file descriptor $1 gets colors.
use_color() {
    if [ "${FORCE_COLOR:-}" = "1" ]; then
        return 0
    fi
    if [ -n "${NO_COLOR:-}" ] || [ "${TERM:-}" = "dumb" ]; then
        return 1
    fi
    [ -t "$1" ]
}

setup_output() {
    esc="$(printf '\033')"
    if use_color 1; then
        O_RESET="${esc}[0m"
        O_HEAD="${esc}[1;35m"
        O_STEP="${esc}[36m"
        O_OK="${esc}[32m"
        O_WARN="${esc}[33m"
        O_LINK="${esc}[36m"
        MARK_OK="✓"
        MARK_WARN="⚠"
    else
        O_RESET=""
        O_HEAD=""
        O_STEP=""
        O_OK=""
        O_WARN=""
        O_LINK=""
        MARK_OK="[ok]"
        MARK_WARN="[warn]"
    fi
    if use_color 2; then
        E_RESET="${esc}[0m"
        E_FAIL="${esc}[1;31m"
        E_DIM="${esc}[2m"
        MARK_FAIL="✗"
    else
        E_RESET=""
        E_FAIL=""
        E_DIM=""
        MARK_FAIL="[fail]"
    fi
}

headline() {
    printf '%s●%s smartsa installer\n' "$O_HEAD" "$O_RESET"
}

# A step in progress: label, value.
step() {
    printf '%s→%s %-10s %s\n' "$O_STEP" "$O_RESET" "$1" "$2"
}

# A step done: label, value.
step_done() {
    printf '%s%s%s %-10s %s\n' "$O_OK" "$MARK_OK" "$O_RESET" "$1" "$2"
}

# A warning: the line, then an optional indented hint.
warn() {
    printf '%s%s%s %s\n' "$O_WARN" "$MARK_WARN" "$O_RESET" "$1"
    if [ "$#" -gt 1 ]; then
        printf '    %s\n' "$2"
    fi
}

# Prints an error to stderr and exits: the line, then an optional indented hint.
fail() {
    printf '%s%s%s %s%s%s\n' "$E_FAIL" "$MARK_FAIL" "$E_RESET" "$E_DIM" "$1" "$E_RESET" >&2
    if [ "$#" -gt 1 ]; then
        printf '  %s%s%s\n' "$E_DIM" "$2" "$E_RESET" >&2
    fi
    exit 1
}

link() {
    printf '%s%s%s' "$O_LINK" "$1" "$O_RESET"
}

# Downloads URL $1 to file $2; a progress bar only when stderr is a terminal.
download() {
    if [ -t 2 ]; then
        curl -fL --progress-bar -o "$2" "$1"
    else
        curl -fsSL -o "$2" "$1"
    fi
}

sha256_of() {
    if command -v shasum >/dev/null 2>&1; then
        shasum -a 256 "$1" | awk '{ print $1 }'
    else
        sha256sum "$1" | awk '{ print $1 }'
    fi
}

# Fails before any download unless the machine is one the releases hold a binary for.
check_platform() {
    os="$(uname -s)"
    cpu="$(uname -m)"
    case "${os}/${cpu}" in
        Darwin/arm64 | Darwin/aarch64) ;;
        *)
            fail "no smartsa binary for ${os} ${cpu}" \
                "build from source: cargo install --git https://github.com/firstpilotpirx/smartsa smartsa"
            ;;
    esac
}

# Reads the options into $version (empty: the latest release);
# --version wins over SMARTSA_VERSION.
parse_args() {
    version="${SMARTSA_VERSION:-}"
    while [ "$#" -gt 0 ]; do
        case "$1" in
            --version)
                [ "$#" -gt 1 ] || fail "--version needs a value, e.g. --version 0.18.0"
                version="$2"
                shift 2
                ;;
            --version=*)
                version="${1#--version=}"
                shift
                ;;
            *)
                fail "unknown option: $1" "usage: install.sh [--version <version>]"
                ;;
        esac
    done
}

main() {
    setup_output
    parse_args "$@"
    install_dir="${HOME}/.local/bin"

    headline
    check_platform
    step platform "$PLATFORM"
    if [ -n "$version" ]; then
        case "$version" in
            v*) tag="$version" ;;
            *) tag="v${version}" ;;
        esac
        url="${RELEASES_URL}/download/${tag}/${ASSET}"
    else
        tag="latest"
        url="${RELEASES_URL}/latest/download/${ASSET}"
    fi
    step version "$tag"
    step download "$(link "$url")"

    tmp="$(mktemp -d)"
    trap 'rm -rf "$tmp"' EXIT
    trap 'exit 1' INT TERM

    download "$url" "$tmp/$ASSET" || fail "no smartsa binary found for version ${tag}" \
        "releases: $RELEASES_URL"
    download "${url}.sha256" "$tmp/$ASSET.sha256" || fail "no checksum file for ${ASSET}: nothing installed"
    expected="$(awk '{ print $1; exit }' "$tmp/$ASSET.sha256")"
    actual="$(sha256_of "$tmp/$ASSET")"
    if [ -z "$expected" ] || [ "$expected" != "$actual" ]; then
        fail "checksum mismatch for ${ASSET}: nothing installed"
    fi
    step_done checksum ok

    tar -xzf "$tmp/$ASSET" -C "$tmp"
    mkdir -p "$install_dir"
    staged="$install_dir/.smartsa.install.$$"
    cp "$tmp/bin/smartsa" "$staged"
    chmod 755 "$staged"
    mv -f "$staged" "$install_dir/smartsa"

    installed="$("$install_dir/smartsa" --version)"
    step_done installed "$installed → $(link "$install_dir/smartsa")"
}

main "$@"
