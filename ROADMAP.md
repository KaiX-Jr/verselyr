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

An Arch source-build recipe is also available in [packaging/arch](packaging/arch).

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
