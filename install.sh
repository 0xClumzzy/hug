#!/bin/sh
# hug installer
#
# Build from a checkout or fetch a prebuilt binary:
#
#   ./install.sh                      # auto: source if in a checkout, else prebuilt
#   ./install.sh --from-source        # always build with cargo
#   ./install.sh --prebuilt           # always download a release
#   ./install.sh --prefix /usr/local  # install into /usr/local/bin
#   ./install.sh --bin-dir "$HOME/bin" # exact destination directory
#   ./install.sh --version v0.1.0     # pin a release
#   ./install.sh --uninstall          # remove the installed binary
#
set -eu

REPO="${HUG_REPO:-0xClumzzy/hug}"
BIN_NAME="hug"

PREFIX_DIR=""
BIN_DIR_ARG=""
VERSION="latest"
MODE="auto" # auto | source | prebuilt
UNINSTALL=0

# ---------------------------------------------------------------- pretty bits

if [ -t 1 ] && [ -z "${NO_COLOR:-}" ] && [ "${TERM:-}" != "dumb" ]; then
    PINK=$(printf '\033[38;2;255;143;171m')
    LAVENDER=$(printf '\033[38;2;196;181;253m')
    RED=$(printf '\033[38;2;255;99;99m')
    DIM=$(printf '\033[2m')
    RESET=$(printf '\033[0m')
else
    PINK='' LAVENDER='' RED='' DIM='' RESET=''
fi

header() {
    printf '\n  %s %s\n' "${PINK}♡${RESET}" "hug installer"
    printf '    %s\n\n' "${DIM}a soft place for hard questions${RESET}"
}

step() { printf '  %s %s\n' "${LAVENDER}→${RESET}" "$*"; }
ok() { printf '  %s %s\n' "${PINK}✓${RESET}" "$*"; }
warn() { printf '  %s %s\n' "${LAVENDER}!${RESET}" "$*" >&2; }

die() {
    printf '  %s %s\n' "${RED}✖${RESET}" "$*" >&2
    exit 1
}

usage() {
    cat <<'EOF'
hug installer

usage: install.sh [options]

options:
  --prefix DIR       install into DIR/bin            (default: ~/.local)
  --bin-dir DIR      install into DIR                (overrides --prefix)
  --version TAG      release to download             (default: latest)
  --from-source      build with cargo
  --prebuilt         download a release binary
  --uninstall        remove the installed binary
  -h, --help         show this help

examples:
  ./install.sh
  ./install.sh --prefix /usr/local
  ./install.sh --uninstall
EOF
}

# ------------------------------------------------------------------- options

while [ $# -gt 0 ]; do
    case "$1" in
    --prefix)
        [ $# -ge 2 ] || die "--prefix needs a directory"
        PREFIX_DIR="$2"
        shift 2
        ;;
    --prefix=*)
        PREFIX_DIR="${1#--prefix=}"
        shift
        ;;
    --bin-dir)
        [ $# -ge 2 ] || die "--bin-dir needs a directory"
        BIN_DIR_ARG="$2"
        shift 2
        ;;
    --bin-dir=*)
        BIN_DIR_ARG="${1#--bin-dir=}"
        shift
        ;;
    --version)
        [ $# -ge 2 ] || die "--version needs a release tag"
        VERSION="$2"
        shift 2
        ;;
    --version=*)
        VERSION="${1#--version=}"
        shift
        ;;
    --from-source)
        MODE="source"
        shift
        ;;
    --prebuilt)
        MODE="prebuilt"
        shift
        ;;
    --uninstall)
        UNINSTALL=1
        shift
        ;;
    -h | --help)
        usage
        exit 0
        ;;
    *)
        die "unknown option: $1 (try --help)"
        ;;
    esac
done

# ---------------------------------------------------------------- destination

if [ -n "$BIN_DIR_ARG" ]; then
    BIN_DIR="$BIN_DIR_ARG"
elif [ -n "$PREFIX_DIR" ]; then
    BIN_DIR="$PREFIX_DIR/bin"
elif [ -n "${PREFIX:-}" ]; then
    BIN_DIR="$PREFIX/bin"
elif [ "$(id -u)" = "0" ]; then
    BIN_DIR="/usr/local/bin"
else
    [ -n "${HOME:-}" ] || die "HOME is not set - pass --bin-dir"
    BIN_DIR="$HOME/.local/bin"
fi

header

if [ "$UNINSTALL" = "1" ]; then
    if [ -e "$BIN_DIR/$BIN_NAME" ]; then
        rm -f "$BIN_DIR/$BIN_NAME"
        ok "removed $BIN_DIR/$BIN_NAME"
    else
        printf '  %s\n' "${DIM}nothing to remove at $BIN_DIR/$BIN_NAME${RESET}"
    fi
    printf '\n'
    exit 0
fi

# -------------------------------------------------------------------- helpers

SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)

has_source() {
    [ -f "$SCRIPT_DIR/Cargo.toml" ] &&
        [ -f "$SCRIPT_DIR/src/main.rs" ] &&
        grep -q '^name *= *"hug"' "$SCRIPT_DIR/Cargo.toml"
}

fetch() {
    # fetch URL DEST
    if command -v curl >/dev/null 2>&1; then
        curl -fsSL --retry 2 -o "$2" "$1"
    elif command -v wget >/dev/null 2>&1; then
        wget -qO "$2" "$1"
    else
        die "need curl or wget to download a release"
    fi
}

TMP_HUG=$(mktemp -d "${TMPDIR:-/tmp}/hug-install.XXXXXX")
trap 'rm -rf "$TMP_HUG"' EXIT INT TERM

BINARY=""

build_in() {
    # build_in DIR
    SRC_DIR="$1"
    if ! command -v cargo >/dev/null 2>&1; then
        die "cargo not found - install Rust from https://rustup.rs, or use --prebuilt"
    fi
    step "building hug from source (release mode, this can take a minute)"
    if ! (cd "$SRC_DIR" && cargo build --release --quiet); then
        die "cargo build failed"
    fi
    BINARY="$SRC_DIR/target/release/hug"
    [ -x "$BINARY" ] || die "build finished but $BINARY is missing"
}

build_from_source() {
    has_source || die "this does not look like the hug source tree - run it from the hug checkout, or use --prebuilt"
    build_in "$SCRIPT_DIR"
}

clone_and_build() {
    if ! command -v git >/dev/null 2>&1; then
        die "git not found - clone the repo yourself and run ./install.sh --from-source"
    fi
    case "$REPO" in
    *://* | /* | ./* | ../*) CLONE_URL="$REPO" ;;
    *) CLONE_URL="https://github.com/$REPO.git" ;;
    esac
    step "cloning $CLONE_URL"
    if ! GIT_TERMINAL_PROMPT=0 git clone --depth 1 "$CLONE_URL" "$TMP_HUG/src" >/dev/null 2>&1; then
        die "could not clone $CLONE_URL"
    fi
    build_in "$TMP_HUG/src"
}

detect_target() {
    OS=$(uname -s)
    ARCH=$(uname -m)
    case "$OS" in
    Linux) OS_PART="unknown-linux-gnu" ;;
    Darwin) OS_PART="apple-darwin" ;;
    *)
        warn "no prebuilt binary for $OS"
        return 1
        ;;
    esac
    case "$ARCH" in
    x86_64 | amd64) ARCH_PART="x86_64" ;;
    arm64 | aarch64) ARCH_PART="aarch64" ;;
    *)
        warn "no prebuilt binary for $ARCH"
        return 1
        ;;
    esac
    TARGET="$ARCH_PART-$OS_PART"
}

verify_checksum() {
    # verify_checksum FILE ASSET
    if ! fetch "$BASE/SHA256SUMS" "$TMP_HUG/SHA256SUMS" 2>/dev/null; then
        return 0 # no checksums published yet
    fi
    EXPECTED=$(awk -v asset="$2" '$2 == asset || $2 == "*" asset { print $1; exit }' "$TMP_HUG/SHA256SUMS")
    [ -n "$EXPECTED" ] || return 0
    if command -v sha256sum >/dev/null 2>&1; then
        ACTUAL=$(sha256sum "$1" | awk '{ print $1 }')
    elif command -v shasum >/dev/null 2>&1; then
        ACTUAL=$(shasum -a 256 "$1" | awk '{ print $1 }')
    else
        warn "no sha256 tool found - skipping checksum verification"
        return 0
    fi
    [ "$EXPECTED" = "$ACTUAL" ] || die "checksum mismatch for $2 - refusing to install"
    ok "checksum verified"
}

download_prebuilt() {
    detect_target || return 1
    ASSET="$BIN_NAME-$TARGET"
    if [ "$VERSION" = "latest" ]; then
        BASE="https://github.com/$REPO/releases/latest/download"
    else
        BASE="https://github.com/$REPO/releases/download/$VERSION"
    fi
    step "fetching $ASSET ($VERSION)"
    if ! fetch "$BASE/$ASSET" "$TMP_HUG/hug" 2>/dev/null; then
        warn "no release available for $TARGET yet"
        return 1
    fi
    chmod +x "$TMP_HUG/hug"
    verify_checksum "$TMP_HUG/hug" "$ASSET"
    BINARY="$TMP_HUG/hug"
}

# --------------------------------------------------------------------- install

case "$MODE" in
source) build_from_source ;;
prebuilt) download_prebuilt || die "could not download a prebuilt binary" ;;
auto)
    if has_source; then
        build_from_source
    elif ! download_prebuilt; then
        clone_and_build
    fi
    ;;
esac

[ -n "$BINARY" ] || die "nothing to install"

if [ -d "$BIN_DIR" ] && [ ! -w "$BIN_DIR" ]; then
    die "$BIN_DIR is not writable - rerun with sudo, or use --prefix \"\$HOME/.local\""
fi
mkdir -p "$BIN_DIR" || die "could not create $BIN_DIR"

# write next to the destination, then move into place atomically
INSTALL_TMP="$BIN_DIR/.$BIN_NAME.install.$$"
cp "$BINARY" "$INSTALL_TMP" || die "could not write to $BIN_DIR"
chmod 755 "$INSTALL_TMP"
mv -f "$INSTALL_TMP" "$BIN_DIR/$BIN_NAME" || {
    rm -f "$INSTALL_TMP"
    die "could not install to $BIN_DIR/$BIN_NAME"
}

INSTALLED_VERSION=$("$BIN_DIR/$BIN_NAME" --version 2>/dev/null || echo "$BIN_NAME")
ok "installed $INSTALLED_VERSION → $BIN_DIR/$BIN_NAME"

case ":${PATH:-}:" in
*":$BIN_DIR:"*) ;;
*)
    printf '\n  %s\n' "${DIM}your shell does not know about $BIN_DIR yet:${RESET}"
    printf '    export PATH="%s:$PATH"\n' "$BIN_DIR"
    printf '  %s\n' "${DIM}(add that line to ~/.zshrc, ~/.bashrc, or your shell config)${RESET}"
    ;;
esac

printf '\n  %s\n' "${DIM}then try:${RESET}"
printf '    %s\n\n' "${LAVENDER}hug \"why do my tests pass locally but fail in CI?\"${RESET}"
