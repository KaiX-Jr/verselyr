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
