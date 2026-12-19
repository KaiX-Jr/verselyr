# Changelog

Notable changes to Verselyr, organized by release. For downloads and release-specific details, see [GitHub Releases](https://github.com/KaiX-Jr/verselyr/releases).

[Back to README](README.md)

---

## [v0.2.5-alpha](https://github.com/KaiX-Jr/verselyr/releases/tag/v0.2.5-alpha) · 2026-12-19

**Alpha · Native Windows 10/11 port · SMTC & Core Audio · WASAPI loopback · Portable ZIP**

### Highlights
- **Windows Media Sync (SMTC) & Per-App Volume (`mpris/windows_backend.rs`)**: Added native `GlobalSystemMediaTransportControls` session tracking with timeline interpolation, cached thumbnail artwork extraction, transport/seek commands, reverse-DNS/MSIX app ID formatting, and per-app session volume control via `ISimpleAudioVolume`.
- **WASAPI Loopback Audio Reactivity (`ambience.rs`)**: Shared `BandAnalyzer::process_samples` across Linux (`parec`) and native Windows Core Audio loopback (`IAudioClient` / `IAudioCaptureClient`, IEEE float32 & PCM s16le).
- **WGL / OpenGL 3.3 Core Proc Loader (`backgrounds.rs`)**: Added `wglGetProcAddress` with sentinel validation plus `opengl32.dll` and `libEGL.dll` fallback so all 7 GLSL 3.3 shaders run natively on Windows.
- **Windows Setup Check, Path Hardening & Packaging**: Added Windows-native checks in `setup.rs`, Windows env roots and `\\?\` verbatim prefix normalization in `palette.rs`, `windows_subsystem = "windows"` for release GUI builds, `packaging/windows/build_windows.ps1` (62 bundled MSYS2 UCRT64 DLLs + schemas + icons), and `windows-latest` CI/release workflows.

## [v0.2.4-HOTFIX](https://github.com/KaiX-Jr/verselyr/releases/tag/v0.2.4-HOTFIX) · 2026-12-07

**Hotfix · Instrumental & intro visualizer · 3.5s idle HUD hide fix · Installer ClickFix fix**

### Fixes & Improvements
- **Instrumental, Intro & Pure-Tune Visualizer (`instrumental.rs`)**: Instead of showing a blank screen during vocal-free track intros, mid-song instrumental breaks, outros, or audio-only songs without timed vocals, Verselyr now renders concentric beat rings, a 28-bar multi-band spectrum waveform, randomized vibe headlines (*"Enjoy the beat"*, *"Song is starting…"*, *"Only the music talking right now"*, etc.), and subtle vocal-entry countdowns.
- **Idle HUD Auto-Hide Fix (`main.rs`)**: Filtered zero-delta synthetic GTK 4 pointer motion events (`> 3px` threshold on `Capture` controller), aligned timeout to `3.5s`, and cleanly collapsed the top pill bar, top veil, corner badge, and corner gear (`set_visible(false)` after CSS opacity fade completes) so the HUD always stays hidden when idle.
- **Website Installer ClickFix & Hidden-State Fix (`docs/`)**: Separated AppImage SHA-256 verification and launch steps to clear uBlock Origin's ClickFix filter heuristic and ensured `[hidden]` overrides `.btn { display: inline-flex; }`.

## [v0.2.4-alpha](https://github.com/KaiX-Jr/verselyr/releases/tag/v0.2.4-alpha) · 2026-12-07

**Alpha · 26 curated lyric styles · 5-band audio reactivity · Kinetic Word Bloom · Guided First-Time Setup**

### Highlights
- **One-Time First-Time Setup Screen (`setup.rs`)**: Automatically runs on initial launch to verify GTK 4.14+, OpenGL 3.3 Core & libepoxy, Pango/Cairo/GLib 2/Graphene + editorial font families, `parec` PipeWire/PulseAudio loopback, and D-Bus MPRIS2 player sync — with auto-detected distro tabs (`Ubuntu / Debian`, `Fedora / RPM`, `Arch / CachyOS`, `openSUSE`), copyable install commands, starter style presets, and `Screen → Run setup check…` re-entry.
- **26 Curated Lyric Styles (+11 New Stages in `styles_extended.rs`)**:
  - *Needle Kinetic* (+4): `Spotlight Beam`, `Duet Split`, `Marquee Tape`, `Split Flap`.
  - *Audio Kinetic* (+3): `Wave Baseline`, `Echo Trail`, `Audio Equalizer` powered by live 5-band `AudioBands` (`bass`, `mid`, `treble`, `beat`, `level`) from `parec @DEFAULT_MONITOR@`.
  - *Motion Scenes* (+3): `Terminal Stream`, `Piano Roll`, `Orbital Ring`.
  - *Native & Sheet* (+1): `Notification Stack`.
- **OpenGL Kinetic Word Bloom & Pinned Pool Cycling**: Added `Kinetic word bloom` (`WORD_BLOOM_OVERLAY_FRAG` toggle in **Screen**) and **Pinned Pool** phrase cycling alongside `Reel Auto-Cycle` in the **Styles** drawer.
- **Revamped Bootloader-Aesthetic Docs Website (`docs/`)**: Static multi-page experience (`index.html`, `styles.html`, `install.html`) with live lyric canvas telemetry, 26-style explorer filters, and interactive SHA-256 package installer.

## [v0.2.3-alpha](https://github.com/KaiX-Jr/verselyr/releases/tag/v0.2.3-alpha) · 2026-12-06

**Alpha · Rebuilt GTK 4 & OpenGL 3.3 UI · 15 curated lyric styles · 7 typefaces · 7 shaders**

### Highlights
- **From-Scratch Stage & UI Rebuild**: Replaced the legacy chrome with dark floating capsules (`Size`, `Font`, `Screen`, `Aesthetics`), pinned style & gradient drawer tiles (`Styles`), an interactive `Transcript` drawer, a white diagnostics pill (`Midnight Signals` / source / live status), and a 2.5-second automatic HUD hide with fullscreen cursor hiding.
- **15 Curated Lyric Styles & Intra-Song Cycling**:
  - *Needle Kinetic*: `Depth Focus` (Z-depth kinetic blur), `Poster Lockup` (condensed uppercase, accent highlight fill, italic connectors, outlined stroke words), `Metro Path` (angled node timeline with traveling orb), and `Magazine Stamp` (stacked typography blocks with rotated accent pill), plus `Reel Auto-Cycle` to switch styles dynamically within a track.
  - *Kinetic Type & Motion Scenes*: `Ship`, `Fisheye`, `Visual`, `Fisheye Visual`, `Codestyle`, `Codestyle Visual`, `Branches`, `Web`, and `Constellation`.
  - *Native & Sheet*: `Native Design` and `Synced Transcript`.
- **Album-Art Screen-Edge Aura & 7 GPU Shaders**: Added 7 OpenGL 3.3 Core ambience scenes (`Album Aura (Reel 1)`, `Neon Stage (Reel 2)`, `Silk Drift`, `Starfield Streaks`, `Liquid Metaballs`, `Edge Horizon`, `Pure Black (Verci)`) paired with album-art-matched Screen-Edge Aura lighting, toggleable Radial Depth Streaks, and 5-band PipeWire/PulseAudio monitor audio reactivity.
- **Lock-Screen Standby & Anchored Clock**: Centered rounded-square artwork card (`210×210`) with scrubbed frosted transport pill (`Prev` / `Play-Pause` / `Next`) when paused/idle, anchored top-center clock (`56px` active / `86px` standby) with date label, and `M` shortcut for Minimal Corner HUD.
- **Music Picker & 4-Step Diagnostics**: Quick-switch between Spotify, Apple Music, Firefox, Chromium, or any detected MPRIS2 player, adjust sync latency in `-1s` / `-0.1s` / `0s` / `+0.1s` / `+1s` presets (or `[` / `]`), trigger built-in Demo Mode (`D`), or inspect step-by-step playback/lyric pipeline status.
- **60 FPS Stage Performance**: Eliminated per-frame track cloning via `Arc<LyricTrack>`, cached GLSL uniform locations (`ShaderProg`) and thread-local Pango `FontDescription` lookups, and cached diagnostics status strings.

## [v0.2.2-alpha](https://github.com/KaiX-Jr/verselyr/releases/tag/v0.2.2-alpha) · 2026-11-29

- Lyric providers check title, artist and recording qualifiers, so a studio track is less likely to pick up live, acoustic or radio-edit lyrics.
- Import enhanced LRC with word timings, offsets, repeated timestamps and blank cues. Imports during playback are saved for the recording; **Playback & Sync → Use online lyrics** restores automatic lookup.
- Click a word in the transcript to seek to its cue even when a saved sync offset is active.
- Reduce Motion shows steady word highlighting without kinetic effects, and High Contrast uses a dark backdrop.
- Playback & Sync opens from the keyboard, and narrow windows use a two-row toolbar and scrollable controls.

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
