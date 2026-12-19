# Roadmap

[Back to README](README.md) · [Release history](CHANGELOG.md) · [Feature requests](https://github.com/KaiX-Jr/verselyr/issues)

This is a **proposed discussion roadmap**, not a release commitment or a dated schedule. Ideas below can be prioritized, revised or dropped by the maintainer.

## Shipped in v0.2.0-alpha

- [x] 35 lyric styles and 15 shader effects
- [x] Audio-reactive motion and album-inspired palettes
- [x] Per-song timing offsets and persistent preferences
- [x] Status Island transport and seekable transcript
- [x] PNG lyric card export

## Shipped in v0.2.1-alpha

- [x] AppImage, Debian, RPM and portable tarball release assets with SHA-256 checksums
- [x] Responsive playback during lyric and artwork lookups
- [x] Local LRC import, clearer playback states and pinned player selection
- [x] Idle redraw throttling

## Shipped in v0.2.2-alpha

- [x] Recording-aware lyric lookup and remembered enhanced LRC imports
- [x] Offset-aware transcript seeking, improved accessibility modes, and compact playback controls
- [x] ARM64 Debian and portable tarball builds with SHA-256 checksums

## Shipped in v0.2.3-alpha

- [x] From-scratch GTK 4 & OpenGL 3.3 aesthetic rebuild with dark floating capsules and Minimal Corner HUD
- [x] 15 curated lyric styles (including `Depth Focus`, `Poster Lockup`, `Metro Path`, `Magazine Stamp`, `Ship`, `Fisheye`, `Native Design`, `Synced Transcript`), 7 typefaces, and optional intra-song phrase cycling
- [x] 7 OpenGL 3.3 Core shaders paired with album-art-matched Screen-Edge Aura, Radial Depth Streaks, Lock-Screen Standby, and anchored clock
- [x] Music Picker with 4-step pipeline diagnostics, 2.5-second auto-hiding HUD chrome, and zero-copy 60 fps stage rendering

## Shipped in v0.2.4-alpha & v0.2.4-HOTFIX

- [x] Expanded from 15 to 26 curated lyric styles (`Spotlight Beam`, `Duet Split`, `Marquee Tape`, `Split Flap`, `Wave Baseline`, `Echo Trail`, `Audio Equalizer`, `Terminal Stream`, `Piano Roll`, `Orbital Ring`, `Notification Stack`)
- [x] 5-band PipeWire/PulseAudio `AudioBands` reactivity, OpenGL `Kinetic word bloom`, and `Pinned Pool` intra-song cycling
- [x] Audio-reactive instrumental / intro / tune-only stage visualizer (`instrumental.rs`) with randomized vibe messages and vocal-countdown pill
- [x] Guided one-time First-Time Setup screen checking runtime dependencies with distro-tailored install steps
- [x] Reliable 3.5-second idle HUD fade and collapse across Wayland/X11 GTK 4 renderers
- [x] Revamped Bootloader-styled multi-page website (`docs/index.html`, `docs/styles.html`, `docs/install.html`)

## Shipped in v0.2.5-alpha

- [x] Native Windows 10/11 x86_64 port with portable ZIP packaging (bundled GTK 4, Pango, Cairo, GLib, GDK-Pixbuf, Adwaita)
- [x] Windows SMTC media sync with timeline interpolation, cached album art thumbnails, and Core Audio per-app volume (`ISimpleAudioVolume`)
- [x] Native WASAPI loopback 5-band audio reactivity and WGL/OpenGL 3.3 Core shader loading
- [x] Windows-aware First-Time Setup screen and automated `windows-latest` CI + release workflow

## Packaging in development

| Route | Current repository status |
| --- | --- |
| Arch source | [PKGBUILD](packaging/arch/PKGBUILD) and `.SRCINFO` with verified source checksum |
| Arch binary | [verselyr-bin recipe](packaging/arch/verselyr-bin/PKGBUILD) for the verified x86_64 tarball |
| Flatpak | [Manifest and AppStream metadata](packaging/flatpak) available; offline Cargo sources and build validation pending |

AUR and Flathub publication are not confirmed. These are packaging milestones, not release commitments.

## Possible next priorities

| Area | Candidate improvement |
| --- | --- |
| Reliability | Broader player and Wayland/X11 compatibility testing |
| Synchronization | Improve fallback timing and recovery from stale timestamps |
| Accessibility | Review contrast, reduced-motion options and keyboard workflows |
| Performance | Profile complex visual styles and shader workloads |
| Distribution | Broaden distribution testing and evaluate additional packaging formats |
| Documentation | Add troubleshooting and more contributor examples |

Ideas and feedback belong in [GitHub Issues](https://github.com/KaiX-Jr/verselyr/issues).
