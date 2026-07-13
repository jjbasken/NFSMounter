#!/usr/bin/env bash
# Builds the release binary and installs a desktop launcher to ~/.local

set -euo pipefail
cd "$(dirname "$0")"

PREFIX="${HOME}/.local"
BIN_DIR="${PREFIX}/bin"
APPS_DIR="${PREFIX}/share/applications"
ICONS_DIR="${PREFIX}/share/icons/hicolor/scalable/apps"

echo "==> Building NFS Mount Manager..."
cargo build --release

echo "==> Installing to ${PREFIX}..."
install -Dm755 target/release/nfs-mount "${BIN_DIR}/nfs-mount"
install -Dm644 assets/io.github.nfsmount.desktop "${APPS_DIR}/io.github.nfsmount.desktop"
install -Dm644 assets/io.github.nfsmount.svg "${ICONS_DIR}/io.github.nfsmount.svg"

command -v gtk-update-icon-cache &>/dev/null \
    && gtk-update-icon-cache -f -t "${PREFIX}/share/icons/hicolor" 2>/dev/null || true
command -v update-desktop-database &>/dev/null \
    && update-desktop-database "${APPS_DIR}" 2>/dev/null || true

echo ""
echo "Done. Make sure ${BIN_DIR} is in your PATH."
echo "You can launch NFS Mount Manager from your application grid."
