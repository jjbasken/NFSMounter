#!/usr/bin/env bash
# Build and install NFS Mount Manager as a user Flatpak.
# Requires: flatpak-builder, cargo

set -euo pipefail
cd "$(dirname "$0")/.."   # project root

MANIFEST="packaging/io.github.nfsmount.yml"
BUILD_DIR="packaging/build-dir"
VENDOR_DIR="packaging/vendor"

# Install build dependencies (safe to re-run; skipped if already present)
echo "==> Checking Flatpak build dependencies..."
flatpak install --user --noninteractive flathub \
    org.gnome.Sdk//49 \
    org.gnome.Platform//49 \
    org.freedesktop.Sdk.Extension.rust-stable//25.08 2>/dev/null || \
flatpak install --system --noninteractive flathub \
    org.gnome.Sdk//49 \
    org.gnome.Platform//49 \
    org.freedesktop.Sdk.Extension.rust-stable//25.08

# Vendor all Cargo dependencies so the sandbox build can run offline
echo "==> Vendoring Cargo dependencies into ${VENDOR_DIR}..."
cargo vendor "${VENDOR_DIR}"

echo "==> Building Flatpak..."
flatpak-builder \
    --force-clean \
    --user \
    --install \
    "${BUILD_DIR}" \
    "${MANIFEST}"

echo ""
echo "Installed! Run with:"
echo "  flatpak run io.github.nfsmount"
