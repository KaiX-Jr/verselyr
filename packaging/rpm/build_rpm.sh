#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
VERSION="$(sed -n 's/^version = "\([0-9]*\.[0-9]*\.[0-9]*\)"/\1/p' "$ROOT_DIR/Cargo.toml" | head -n1)"
DIST="${VERSELYR_DIST_DIR:-"$ROOT_DIR/dist"}"
TARGET="${CARGO_TARGET_DIR:-"$ROOT_DIR/target"}"
BIN_PATH="${VERSELYR_BIN:-""}"
ARCH="$(uname -m)"

mkdir -p "$DIST"
DIST="$(cd "$DIST" && pwd)"
RPM_TOP="$(mktemp -d "$DIST/.rpm-build.XXXXXXXX")"
trap 'rm -rf -- "$RPM_TOP"' EXIT

if [[ -z "$BIN_PATH" ]]; then
    cd "$ROOT_DIR"
    cargo build --release --locked --target-dir "$TARGET" -p verselyr-app
    BIN_PATH="$TARGET/release/verselyr"
fi

mkdir -p "$RPM_TOP"/{BUILD,BUILDROOT,RPMS,SOURCES,SPECS,SRPMS}

cp "$BIN_PATH" "$RPM_TOP/SOURCES/verselyr"
strip --strip-unneeded "$RPM_TOP/SOURCES/verselyr" 2>/dev/null || true
cp "$ROOT_DIR/packaging/appimage/verselyr.desktop" "$RPM_TOP/SOURCES/verselyr.desktop"
cp "$ROOT_DIR/packaging/appimage/verselyr.png" "$RPM_TOP/SOURCES/verselyr.png"
cp "$ROOT_DIR/packaging/appimage/verselyr.svg" "$RPM_TOP/SOURCES/verselyr.svg"
cp "$ROOT_DIR/LICENSE.md" "$RPM_TOP/SOURCES/LICENSE.md"

cat > "$RPM_TOP/SPECS/verselyr.spec" <<EOF
%global debug_package %{nil}

Name:           verselyr
Version:        $VERSION
Release:        1
Summary:        Real-time word-by-word kinetic lyrics visualizer for Linux
License:        MIT
URL:            https://kaix-jr.github.io/verselyr/
Requires:       gtk4 >= 4.14
Requires:       libepoxy
Requires:       mesa-libEGL
Requires:       mesa-libGL

%description
Verselyr follows songs playing in Spotify, YouTube Music, MPD, VLC, or any
MPRIS2-compatible media player and renders synchronized word-by-word lyrics
across 26 curated kinetic lyric styles with OpenGL 3.3 shader backgrounds.

%install
install -Dm755 %{_sourcedir}/verselyr %{buildroot}%{_bindir}/verselyr
install -Dm644 %{_sourcedir}/verselyr.desktop %{buildroot}%{_datadir}/applications/verselyr.desktop
install -Dm644 %{_sourcedir}/verselyr.png %{buildroot}%{_datadir}/icons/hicolor/256x256/apps/verselyr.png
install -Dm644 %{_sourcedir}/verselyr.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/verselyr.svg
install -Dm644 %{_sourcedir}/LICENSE.md %{buildroot}%{_datadir}/licenses/verselyr/LICENSE.md

%files
%license %{_datadir}/licenses/verselyr/LICENSE.md
%{_bindir}/verselyr
%{_datadir}/applications/verselyr.desktop
%{_datadir}/icons/hicolor/256x256/apps/verselyr.png
%{_datadir}/icons/hicolor/scalable/apps/verselyr.svg
EOF

rpmbuild --define "_topdir $RPM_TOP" -bb "$RPM_TOP/SPECS/verselyr.spec"
RPM_FILE="$(find "$RPM_TOP/RPMS" -name '*.rpm' | head -n1)"
OUT_RPM="$DIST/verselyr-${VERSION}-1.${ARCH}.rpm"
install -m 644 "$RPM_FILE" "$OUT_RPM"
printf 'Built %s\n' "$OUT_RPM"
