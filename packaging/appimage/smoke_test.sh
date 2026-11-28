#!/usr/bin/env bash
set -euo pipefail

APPIMAGE="$(realpath "${1:?Usage: smoke_test.sh /path/to/Verselyr.AppImage [x11|wayland]}")"
BACKEND="${2:-x11}"
cd "$(dirname "$APPIMAGE")"
sha256sum --check SHA256SUMS.txt
chmod +x "$APPIMAGE"

WORK="$(mktemp -d)"
compositor=""
cleanup() {
    if [[ -n "$compositor" ]]; then
        kill "$compositor" 2>/dev/null || true
        wait "$compositor" 2>/dev/null || true
    fi
    rm -rf -- "$WORK"
}
trap cleanup EXIT
export XDG_CONFIG_HOME="$WORK/config" XDG_CACHE_HOME="$WORK/cache" XDG_RUNTIME_DIR="$WORK/runtime"
install -d -m 700 "$XDG_RUNTIME_DIR"
mkdir -p "$XDG_CONFIG_HOME/verselyr"
printf '{"demo_mode":true,"keep_awake":false}\n' > "$XDG_CONFIG_HOME/verselyr/settings.json"
export APPIMAGE_EXTRACT_AND_RUN=1 GDK_BACKEND="$BACKEND" LIBGL_ALWAYS_SOFTWARE=1
export GTK_A11Y=none RUST_LOG=warn,verselyr::render=trace

case "$BACKEND" in
    x11) display=(xvfb-run -a -s '-screen 0 1280x800x24');;
    wayland)
        export WAYLAND_DISPLAY=wayland-verselyr
        weston --backend=headless-backend.so --use-gl --no-config --socket="$WAYLAND_DISPLAY" \
            --width=1280 --height=800 > "$WORK/weston.log" 2>&1 &
        compositor="$!"
        for _ in {1..50}; do
            if [[ -S "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY" ]]; then break; fi
            sleep .1
        done
        if [[ ! -S "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY" ]]; then
            cat "$WORK/weston.log" >&2
            exit 1
        fi
        display=()
        ;;
    *)
        echo "Unknown display backend: $BACKEND" >&2
        exit 1
        ;;
esac

status=0
"${display[@]}" dbus-run-session -- \
    timeout 10s "$APPIMAGE" > "$WORK/app.log" 2>&1 || status=$?
if [[ "$status" != 124 ]] || ! grep -q 'Lyric frame' "$WORK/app.log"; then
    cat "$WORK/app.log" >&2
    echo "AppImage failed to stay open and render (exit $status)" >&2
    exit 1
fi
echo "AppImage launched and rendered on $BACKEND"
