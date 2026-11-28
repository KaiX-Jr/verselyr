#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
VERSION="$(sed -n 's/^version = "\([0-9]*\.[0-9]*\.[0-9]*\)"/\1/p' "$ROOT_DIR/Cargo.toml" | head -n1)"
TAG="${1:-v$VERSION}"
if [[ $# -gt 1 || -z "$VERSION" || ! "$TAG" =~ ^v[0-9]+\.[0-9]+\.[0-9]+(-[a-zA-Z0-9]+([.-][a-zA-Z0-9]+)*)?$ ]] ||
   [[ "$TAG" != "v$VERSION" && "$TAG" != "v$VERSION-"* ]]; then
    echo "Usage: $0 [v$VERSION[-prerelease]] (release tag must match Cargo.toml)" >&2
    exit 1
fi
if [[ "$(uname -m)" != x86_64 ]]; then
    echo "This AppImage build requires an x86_64 host" >&2
    exit 1
fi

DIST="${VERSELYR_DIST_DIR:-"$ROOT_DIR/dist"}"
TARGET="${CARGO_TARGET_DIR:-"$ROOT_DIR/target"}"
TOOL_CACHE="${VERSELYR_TOOL_CACHE:-"${XDG_CACHE_HOME:-$HOME/.cache}/verselyr/appimage-tools"}"
mkdir -p "$DIST" "$TOOL_CACHE"
DIST="$(cd "$DIST" && pwd)"
BUILD_DIR="$(mktemp -d "$DIST/.build.XXXXXXXX")"
trap 'rm -rf -- "$BUILD_DIR"' EXIT
APP_DIR="$BUILD_DIR/Verselyr.AppDir"
APPIMAGE="Verselyr-$VERSION-x86_64.AppImage"
APPIMAGETOOL="$TOOL_CACHE/appimagetool-1.9.1-x86_64.AppImage"
RUNTIME_FILE="$TOOL_CACHE/runtime-20251108-x86_64"

verified_tool() {
    local dest="$1" url="$2" digest="$3"
    if [[ -f "$dest" ]] && printf '%s  %s\n' "$digest" "$dest" | sha256sum --check --status; then
        return
    fi
    local temp="$BUILD_DIR/$(basename "$dest").download"
    curl --fail --silent --show-error --location --retry 3 "$url" -o "$temp"
    printf '%s  %s\n' "$digest" "$temp" | sha256sum --check
    install -m 755 "$temp" "$dest"
}

cd "$ROOT_DIR"
cargo build --release --locked --target-dir "$TARGET" -p verselyr-app

install -Dm755 "$TARGET/release/verselyr" "$APP_DIR/usr/bin/verselyr"
install -Dm755 packaging/appimage/AppRun "$APP_DIR/AppRun"
install -Dm644 packaging/appimage/verselyr.desktop "$APP_DIR/verselyr.desktop"
sed -i '/^X-AppImage-Version=/d' "$APP_DIR/verselyr.desktop"
printf 'X-AppImage-Version=%s\n' "${TAG#v}" >> "$APP_DIR/verselyr.desktop"
install -Dm644 "$APP_DIR/verselyr.desktop" "$APP_DIR/usr/share/applications/verselyr.desktop"
install -Dm644 packaging/appimage/verselyr.png "$APP_DIR/verselyr.png"
install -Dm644 packaging/appimage/verselyr.png "$APP_DIR/usr/share/icons/hicolor/256x256/apps/verselyr.png"
install -Dm644 packaging/appimage/verselyr.svg "$APP_DIR/usr/share/icons/hicolor/scalable/apps/verselyr.svg"
install -Dm644 LICENSE.md "$APP_DIR/usr/share/doc/verselyr/LICENSE.md"
desktop-file-validate "$APP_DIR/verselyr.desktop"

verified_tool "$APPIMAGETOOL" \
    https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage \
    ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0
verified_tool "$RUNTIME_FILE" \
    https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64 \
    2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d

(
    cd "$BUILD_DIR"
    ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$APPIMAGETOOL" \
        --no-appstream --runtime-file "$RUNTIME_FILE" "$APP_DIR" "$BUILD_DIR/$APPIMAGE"
    sha256sum "$APPIMAGE" > SHA256SUMS.txt
)
install -m 755 "$BUILD_DIR/$APPIMAGE" "$DIST/$APPIMAGE"
install -m 644 "$BUILD_DIR/SHA256SUMS.txt" "$DIST/SHA256SUMS.txt"
ln -sfn "$APPIMAGE" "$DIST/Verselyr-latest-x86_64.AppImage"
printf 'Built %s/%s for %s\n' "$DIST" "$APPIMAGE" "$TAG"
