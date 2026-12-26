#!/usr/bin/env bash
set -euo pipefail

PREFIX="${PREFIX:-$HOME/.local}"
REPO="${TALLOW_REPO:-aamirmanisa/tallowsphere}"
VERSION="${TALLOW_VERSION:-1.8.0}"

# Ensure non-interactive bash shells see ~/.local/bin on PATH.
if [ -f "$HOME/.bashrc" ]; then
    sed -i '/case \$- in/,/esac/d' "$HOME/.bashrc" 2>/dev/null || true
fi
touch "$HOME/.bashrc"
if ! grep -qxF 'export PATH="$HOME/.local/bin:$PATH"' "$HOME/.bashrc"; then
    echo 'export PATH="$HOME/.local/bin:$PATH"' >> "$HOME/.bashrc"
fi
export PATH="$PREFIX/bin:$PATH"

# Ensure clang is available for native compilation.
if ! command -v clang >/dev/null 2>&1; then
    if command -v apt-get >/dev/null 2>&1; then
        DEBIAN_FRONTEND=noninteractive sudo -n apt-get update -y
        DEBIAN_FRONTEND=noninteractive sudo -n apt-get install -y --no-install-recommends clang
    else
        echo "error: clang is required for native Tallow compilation" >&2
        exit 1
    fi
fi

# Idempotent fast-path when the requested version and runtime archive are already installed.
if [ -x "$PREFIX/bin/tallow" ] && [ -f "$PREFIX/bin/libtallow.a" ]; then
    installed_ver="$("$PREFIX/bin/tallow" --version 2>/dev/null | head -n 1 || true)"
    if [ "$installed_ver" = "tallow $VERSION" ]; then
        echo "already installed: $installed_ver ($PREFIX/bin)"
        exit 0
    fi
fi

case "$(uname -s)" in
    Linux)  os=linux ;;
    Darwin) os=macos ;;
    *) echo "error: unsupported OS $(uname -s)" >&2; exit 1 ;;
esac

case "$(uname -m)" in
    x86_64|amd64) arch=x86_64 ;;
    aarch64|arm64) arch=aarch64 ;;
    *) echo "error: unsupported architecture $(uname -m)" >&2; exit 1 ;;
esac

asset="tallow-$os-$arch-$VERSION.tar.gz"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

if command -v gh >/dev/null 2>&1 && gh auth status >/dev/null 2>&1; then
    gh release download "v$VERSION" \
        --repo "$REPO" \
        --pattern "$asset" \
        --pattern "$asset.sha256" \
        --pattern "$asset.sigstore.json" \
        --dir "$tmp"
    if command -v sha256sum >/dev/null 2>&1; then
        (cd "$tmp" && sha256sum -c "$asset.sha256")
    else
        (cd "$tmp" && shasum -a 256 -c "$asset.sha256")
    fi
    bash install/install.sh --from "$tmp/$asset" --prefix "$PREFIX"
else
    bash install/install.sh --version "$VERSION" --prefix "$PREFIX"
fi
