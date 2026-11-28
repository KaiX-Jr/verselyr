#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
VERSION="$(sed -n 's/^version = "\([0-9]*\.[0-9]*\.[0-9]*\)"/\1/p' "$ROOT_DIR/Cargo.toml" | head -n1)"
ARCH="$(uname -m)"
DIST="${VERSELYR_DIST_DIR:-"$ROOT_DIR/dist"}"
TARGET="${CARGO_TARGET_DIR:-"$ROOT_DIR/target"}"
BIN_PATH="${VERSELYR_BIN:-""}"

mkdir -p "$DIST"
DIST="$(cd "$DIST" && pwd)"
BUILD_DIR="$(mktemp -d "$DIST/.tar-build.XXXXXXXX")"
trap 'rm -rf -- "$BUILD_DIR"' EXIT

if [[ -z "$BIN_PATH" ]]; then
    cd "$ROOT_DIR"
    cargo build --release --locked --target-dir "$TARGET" -p verselyr-app
    BIN_PATH="$TARGET/release/verselyr"
fi

PKG_NAME="verselyr-${VERSION}-${ARCH}-linux"
STAGE="$BUILD_DIR/$PKG_NAME"

install -Dm755 "$BIN_PATH" "$STAGE/bin/verselyr"
strip --strip-unneeded "$STAGE/bin/verselyr" 2>/dev/null || true
install -Dm644 "$ROOT_DIR/packaging/appimage/verselyr.desktop" "$STAGE/share/applications/verselyr.desktop"
install -Dm644 "$ROOT_DIR/packaging/appimage/verselyr.png" "$STAGE/share/icons/hicolor/256x256/apps/verselyr.png"
install -Dm644 "$ROOT_DIR/packaging/appimage/verselyr.svg" "$STAGE/share/icons/hicolor/scalable/apps/verselyr.svg"
install -Dm644 "$ROOT_DIR/LICENSE.md" "$STAGE/LICENSE.md"
install -Dm644 "$ROOT_DIR/README.md" "$STAGE/README.md"

cat > "$STAGE/install.sh" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail

PREFIX="${PREFIX:-$HOME/.local}"
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

install -Dm755 "$DIR/bin/verselyr" "$PREFIX/bin/verselyr"
install -Dm644 "$DIR/share/applications/verselyr.desktop" "$PREFIX/share/applications/verselyr.desktop"
install -Dm644 "$DIR/share/icons/hicolor/256x256/apps/verselyr.png" "$PREFIX/share/icons/hicolor/256x256/apps/verselyr.png"
install -Dm644 "$DIR/share/icons/hicolor/scalable/apps/verselyr.svg" "$PREFIX/share/icons/hicolor/scalable/apps/verselyr.svg"
install -Dm644 "$DIR/LICENSE.md" "$PREFIX/share/licenses/verselyr/LICENSE.md"

if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$PREFIX/share/applications" 2>/dev/null || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t "$PREFIX/share/icons/hicolor" 2>/dev/null || true
fi

echo "Installed verselyr to $PREFIX/bin/verselyr"
EOF

cat > "$STAGE/uninstall.sh" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail

PREFIX="${PREFIX:-$HOME/.local}"
rm -f \
    "$PREFIX/bin/verselyr" \
    "$PREFIX/share/applications/verselyr.desktop" \
    "$PREFIX/share/icons/hicolor/256x256/apps/verselyr.png" \
    "$PREFIX/share/icons/hicolor/scalable/apps/verselyr.svg" \
    "$PREFIX/share/licenses/verselyr/LICENSE.md"
echo "Uninstalled verselyr from $PREFIX"
EOF

chmod +x "$STAGE/install.sh" "$STAGE/uninstall.sh"

OUT_TAR="$DIST/${PKG_NAME}.tar.gz"
tar -C "$BUILD_DIR" -czf "$OUT_TAR" "$PKG_NAME"
printf 'Built %s\n' "$OUT_TAR"
