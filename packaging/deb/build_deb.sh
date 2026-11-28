#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
VERSION="$(sed -n 's/^version = "\([0-9]*\.[0-9]*\.[0-9]*\)"/\1/p' "$ROOT_DIR/Cargo.toml" | head -n1)"
ARCH="$(dpkg --print-architecture 2>/dev/null || echo amd64)"
DIST="${VERSELYR_DIST_DIR:-"$ROOT_DIR/dist"}"
TARGET="${CARGO_TARGET_DIR:-"$ROOT_DIR/target"}"
BIN_PATH="${VERSELYR_BIN:-""}"

mkdir -p "$DIST"
DIST="$(cd "$DIST" && pwd)"
BUILD_DIR="$(mktemp -d "$DIST/.deb-build.XXXXXXXX")"
trap 'rm -rf -- "$BUILD_DIR"' EXIT

if [[ -z "$BIN_PATH" ]]; then
    cd "$ROOT_DIR"
    cargo build --release --locked --target-dir "$TARGET" -p verselyr-app
    BIN_PATH="$TARGET/release/verselyr"
fi

PKG_DIR="$BUILD_DIR/verselyr_${VERSION}_${ARCH}"
install -Dm755 "$BIN_PATH" "$PKG_DIR/usr/bin/verselyr"
strip --strip-unneeded "$PKG_DIR/usr/bin/verselyr" 2>/dev/null || true
install -Dm644 "$ROOT_DIR/packaging/appimage/verselyr.desktop" "$PKG_DIR/usr/share/applications/verselyr.desktop"
install -Dm644 "$ROOT_DIR/packaging/appimage/verselyr.png" "$PKG_DIR/usr/share/icons/hicolor/256x256/apps/verselyr.png"
install -Dm644 "$ROOT_DIR/packaging/appimage/verselyr.svg" "$PKG_DIR/usr/share/icons/hicolor/scalable/apps/verselyr.svg"

if [[ -f "$ROOT_DIR/LICENSE" ]]; then
    install -Dm644 "$ROOT_DIR/LICENSE" "$PKG_DIR/usr/share/doc/verselyr/copyright"
fi

INSTALLED_SIZE="$(du -sk "$PKG_DIR/usr" | awk '{print $1}')"

# Compute shared library dependencies if dpkg-shlibdeps is available, else use known GTK4 deps
DEPS="libgtk-4-1 (>= 4.14), libepoxy0, libegl1, libgl1, libpangocairo-1.0-0, libpango-1.0-0, libcairo2, libglib2.0-0, libgraphene-1.0-0"
if command -v dpkg-shlibdeps >/dev/null 2>&1; then
    mkdir -p "$BUILD_DIR/debian"
    touch "$BUILD_DIR/debian/control"
    SHLIBS="$(cd "$BUILD_DIR" && dpkg-shlibdeps -O "$PKG_DIR/usr/bin/verselyr" 2>/dev/null | sed 's/^shlibs:Depends=//')" || true
    if [[ -n "$SHLIBS" ]]; then
        DEPS="$SHLIBS"
    fi
fi

mkdir -p "$PKG_DIR/DEBIAN"
cat > "$PKG_DIR/DEBIAN/control" <<EOF
Package: verselyr
Version: $VERSION
Section: sound
Priority: optional
Architecture: $ARCH
Maintainer: KaiX-Jr <https://github.com/KaiX-Jr/verselyr>
Homepage: https://kaix-jr.github.io/verselyr/
Installed-Size: $INSTALLED_SIZE
Depends: $DEPS
Recommends: pulseaudio-utils | pipewire-pulse
Description: Real-time word-by-word kinetic lyrics visualizer for Linux
 Verselyr follows songs playing in Spotify, YouTube Music, MPD, VLC, or any
 MPRIS2-compatible media player and renders synchronized word-by-word lyrics
 across 35 visual styles with OpenGL 3.3 shader backgrounds.
EOF

DEB_OUT="$DIST/verselyr_${VERSION}_${ARCH}.deb"
if command -v dpkg-deb >/dev/null 2>&1; then
    dpkg-deb --build --root-owner-group "$PKG_DIR" "$DEB_OUT"
else
    # Portable .deb builder using GNU ar + tar (Debian binary format 2.0)
    DEB_WORK="$BUILD_DIR/deb-ar"
    mkdir -p "$DEB_WORK"
    printf '2.0\n' > "$DEB_WORK/debian-binary"
    tar --owner=0 --group=0 --numeric-owner -C "$PKG_DIR/DEBIAN" -czf "$DEB_WORK/control.tar.gz" .
    tar --owner=0 --group=0 --numeric-owner --exclude='./DEBIAN' -C "$PKG_DIR" -czf "$DEB_WORK/data.tar.gz" .
    rm -f "$DEB_OUT"
    (cd "$DEB_WORK" && ar rcs "$DEB_OUT" debian-binary control.tar.gz data.tar.gz)
fi
printf 'Built %s\n' "$DEB_OUT"
