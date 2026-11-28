# Changelog

Notable changes to Verselyr, organized by release. For downloads and release-specific details, see [GitHub Releases](https://github.com/KaiX-Jr/verselyr/releases).

[Back to README](README.md)

---

## [v0.2.1-alpha](https://github.com/KaiX-Jr/verselyr/releases/tag/v0.2.1-alpha) · 2026-11-28

- Playback controls stay responsive while lyrics and artwork are fetched. Rapid track changes cancel older lookups.
- The stage distinguishes no player, lyric lookup, and missing lyrics. Try the built-in demo or load a local `.lrc` file to sync with the current track or preview independently.
- The player picker in Playback & Sync can follow the active MPRIS player automatically or pin a specific one.
- Background and lyric redraws pause when the scene is idle.
- Release builds produce AppImage, Debian, RPM, and portable tarball packages with SHA-256 checksums.

## [v0.2.0-alpha](https://github.com/KaiX-Jr/verselyr/releases/tag/v0.2.0-alpha) · 2026-11-27

**Alpha · 35 lyric styles · 15 shader effects**

### Highlights
- **6 New Kinetic & Music Visualizer Styles** (35 total styles):
  - `Vinyl Spin` (rotating vinyl platter, micro-grooves, live album cover label, tonearm, synced lyrics)
  - `Cassette` (animated cassette tape deck with dual reels, progress-linked spool transfer, LCD timecode)
  - `Polaroid` (tilted archival frame housing live cover art + synced lyric caption)
  - `Audio Spectrum` (36-bar symmetric PipeWire/PulseAudio equalizer anchored under active lyrics)
  - `Karaoke Sweep` (syllable-timed smooth horizontal fill + spring lift)
  - `Kinetic Poster` (Swiss editorial grid with high-impact active-word scale)
- **Border Glow Shader (`Border glow`) & Verci OS Cards (`Native Design` + `Messages Thread`)**:
  - Rotating squircle perimeter glow reacting to beat and word transients.
  - Cycling Apple OS widgets (`Maps`, `Wallet`, `Cash + iMessage bubble`, `Music/Heart` pill) alongside standalone frosted `Messages Thread`.
- **Persistent Settings & Per-Song Timing Offsets (`~/.config/verselyr/settings.json`)**:
  - Remembers style, shuffle mode, font, background, text scale, ink palette, ambient settings, window geometry, and per-track manual nudge offsets.
- **Interactive Status Island Transport, Timeline & Sharing**:
  - Click-to-seek progress bar with live `MM:SS / MM:SS` tabular timecodes, `Prev` / `Play-Pause` / `Next` controls, fine `±0.25s` & `±1.0s` nudge controls.
  - Instant clipboard copy (`C`) and `1600×900` high-DPI PNG card export (`P` -> `~/Pictures/Verselyr/`).
- **Rendering Reliability**:
  - Switched Chrome & card UI labels to direct Cairo/Pango rendering (`CrispLabel`) eliminating Wayland GL glyph dropouts.
