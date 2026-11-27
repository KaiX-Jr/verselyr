#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
CARGO_TOML="$ROOT_DIR/Cargo.toml"
DESKTOP_FILE="$ROOT_DIR/packaging/appimage/lyrica.desktop"

# Auto-bump workspace patch version (MAJOR.MINOR.PATCH -> MAJOR.MINOR.(PATCH+1)) on every AppImage build.
CURRENT_VER="$(sed -n 's/^version = "\([0-9]*\.[0-9]*\.[0-9]*\)"/\1/p' "$CARGO_TOML" | head -n1)"
if [ -z "$CURRENT_VER" ]; then
    echo "Failed to parse workspace version from $CARGO_TOML" >&2
    exit 1
fi
if [ "${LYRICA_NO_BUMP:-0}" = "1" ]; then
    NEW_VER="$CURRENT_VER"
else
    IFS='.' read -r V_MAJ V_MIN V_PATCH <<< "$CURRENT_VER"
    NEW_VER="${V_MAJ}.${V_MIN}.$((V_PATCH + 1))"
    sed -i "0,/^version = \"${CURRENT_VER}\"/s//version = \"${NEW_VER}\"/" "$CARGO_TOML"
    echo "Bumped Lyrica version: ${CURRENT_VER} -> ${NEW_VER}"
fi

APP_DIR="$ROOT_DIR/target/appimage/Lyrica.AppDir"
OUT_APPIMAGE="$ROOT_DIR/dist/Lyrica-${NEW_VER}-x86_64.AppImage"
TOOL_CACHE="${LYRICA_TOOL_CACHE:-/tmp/lyrica-build}"
APPIMAGETOOL="$TOOL_CACHE/appimagetool-x86_64.AppImage"
RUNTIME_FILE="$TOOL_CACHE/runtime-x86_64"

mkdir -p "$ROOT_DIR/dist" "$TOOL_CACHE"
rm -f "$ROOT_DIR"/dist/Lyrica-*.AppImage
rm -rf "$APP_DIR"
mkdir -p "$APP_DIR/usr/bin" "$APP_DIR/usr/share/applications" "$APP_DIR/usr/share/icons/hicolor/256x256/apps" "$APP_DIR/usr/share/icons/hicolor/scalable/apps"

cargo build --release --offline --manifest-path "$ROOT_DIR/Cargo.toml" -p lyrica-app

install -Dm755 "$ROOT_DIR/target/release/lyrica" "$APP_DIR/usr/bin/lyrica"
install -Dm755 "$ROOT_DIR/packaging/appimage/AppRun" "$APP_DIR/AppRun"
install -Dm644 "$DESKTOP_FILE" "$APP_DIR/lyrica.desktop"
if grep -q '^X-AppImage-Version=' "$APP_DIR/lyrica.desktop"; then
    sed -i "s/^X-AppImage-Version=.*/X-AppImage-Version=${NEW_VER}/" "$APP_DIR/lyrica.desktop"
else
    printf 'X-AppImage-Version=%s\n' "$NEW_VER" >> "$APP_DIR/lyrica.desktop"
fi
install -Dm644 "$APP_DIR/lyrica.desktop" "$APP_DIR/usr/share/applications/lyrica.desktop"
install -Dm644 "$ROOT_DIR/packaging/appimage/lyrica.png" "$APP_DIR/lyrica.png"
install -Dm644 "$ROOT_DIR/packaging/appimage/lyrica.png" "$APP_DIR/usr/share/icons/hicolor/256x256/apps/lyrica.png"
install -Dm644 "$ROOT_DIR/packaging/appimage/lyrica.svg" "$APP_DIR/usr/share/icons/hicolor/scalable/apps/lyrica.svg"

desktop-file-validate "$APP_DIR/lyrica.desktop"

if [ ! -x "$APPIMAGETOOL" ]; then
    curl -fsSL \
        "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage" \
        -o "$APPIMAGETOOL"
    chmod +x "$APPIMAGETOOL"
fi

if [ ! -f "$RUNTIME_FILE" ]; then
    curl -fsSL \
        "https://github.com/AppImage/type2-runtime/releases/download/continuous/runtime-x86_64" \
        -o "$RUNTIME_FILE"
fi

ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$APPIMAGETOOL" --no-appstream --runtime-file "$RUNTIME_FILE" "$APP_DIR" "$OUT_APPIMAGE"
chmod +x "$OUT_APPIMAGE"
ln -sfn "$(basename "$OUT_APPIMAGE")" "$ROOT_DIR/dist/Lyrica-latest-x86_64.AppImage"
ls -lh "$OUT_APPIMAGE"

