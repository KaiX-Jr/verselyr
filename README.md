# Lyrica `v0.2.0-alpha`

A native Linux desktop live-lyrics visualizer built with **Rust**, **GTK4**, **OpenGL 3.3 Core**, and **Cairo / Pango vector typography**. Synchronizes word-by-word with any **MPRIS2** audio player (Spotify, YouTube Music, MPD, browsers, etc.), resolves album artwork and palettes automatically, and reacts to live system audio via PipeWire/PulseAudio.

---

## Visual Showcase

| Native Design (Apple OS Cards) | Messages Thread |
| --- | --- |
| ![Native Design](docs/showcase/native-design.png) | ![Messages Thread](docs/showcase/messages-thread.png) |

| Vinyl Spin | Cassette |
| --- | --- |
| ![Vinyl Spin](docs/showcase/vinyl-spin.png) | ![Cassette](docs/showcase/cassette.png) |

| Polaroid | Audio Spectrum |
| --- | --- |
| ![Polaroid](docs/showcase/polaroid.png) | ![Audio Spectrum](docs/showcase/audio-spectrum.png) |

| Karaoke Sweep | Kinetic Poster |
| --- | --- |
| ![Karaoke Sweep](docs/showcase/karaoke-sweep.png) | ![Kinetic Poster](docs/showcase/kinetic-poster.png) |

---

## Key Features (`v0.2.0-alpha`)

### 35 Synchronized Lyric Styles (`Styles (T)`)
- **Visualizers**: *Vinyl Spin* (live spinning album art label & tonearm), *Cassette* (animated tape deck + rotating reels + LCD counter), *Polaroid* (instant archival print frame), *Audio Spectrum* (36-bar live audio equalizer)
- **Messages & OS Cards**: *Native Design* (floating Apple OS widget carousel — Maps, Wallet confirm sheets, Pearl Cash card, and popping iMessage bubbles), *Messages Thread* (dark iMessage conversation with word highlights & Tapbacks)
- **Editorial & Kinetic Typography**: *Karaoke Sweep*, *Kinetic Poster*, *Stage Scroll*, *Editorial Split*, *Liner Notes*, *Cinema Fade*, *Harmonic Wave*, *Pulse Ribbon*, *Liquid Morph*, *Neon Pulse*, *Depth Tunnel*, *Spotlight*, *Glitch Text*, *Split Flap*, *Dynamic Text*, *Shimmer Text*, *Typewriter*, *Matrix Text*, *Sliced Text*, and *Synced Transcript*
- **Motion Scenes**: *Ship*, *Fisheye*, *Visual*, *Fisheye Visual*, *Codestyle*, *Codestyle Visual*, *Branches*, *Web*, *Constellation*
- **Auto-Shuffle (`S`)**: Cycles dynamically across 25 stage styles every 5 seconds unless you lock a specific style.

### 15 Dynamic Backgrounds & Edge Shaders
- **Border glow**: Rotating dual-arc perimeter illumination reacting to beat & vocal transients
- **Album & Fluid Shaders**: *Album glow*, *Silk drift*, *Starfield*, *Halo rings*, *Metaballs · Crimson*, *Metaballs · Album*, interactive *Rain glass*, Navier-Stokes *Fluid ink*, *Water caustics*, *Wave · Rose / Cyan / Aurora*, *Ink dark*, and *Ambient frame*

### Liquid Glass Stage & Persistent Controls
- **Progressive Top Blur & Floating Glass Capsules**: Smooth progressive blur underneath top controls paired with in-window translucent cards (`Size`, `Font` ×12, `Background` ×15, `Aesthetics`).
- **Playback, Timeline & Sync Island**: Interactive scrubbable progress bar, `Prev` / `Play-Pause` / `Next` transport controls, fine timing nudges (`-1s`, `-0.25s`, `0`, `+0.25s`, `+1s`), and one-click lyric refresh.
- **Persistent Settings & Per-Song Timing Memory**: Automatically saves your style, font, background, custom palette, window size, and per-track lyric offsets in `~/.config/lyrica/settings.json`.
- **Share-Ready Export (`C` / `P`)**:
  - **`C`**: Copy the current active lyric line + track credit to clipboard.
  - **`P`**: Export a `1600×900` PNG lyric card directly to `~/Pictures/Lyrica/`.

---

## Keyboard Shortcuts

| Shortcut | Action |
| --- | --- |
| `Space` | Play / Pause active MPRIS2 player (or Demo track) |
| `Ctrl` + `Left` / `Right` | Previous / Next track |
| `T` | Open / Close Style Gallery |
| `L` | Toggle scrollable Synced Transcript (click any word to seek) |
| `S` | Toggle automatic Style Shuffle |
| `C` | Copy current active lyric line to clipboard |
| `P` | Save `1600×900` PNG lyric card to `~/Pictures/Lyrica/` |
| `R` | Force refresh lyrics from NetEase / LRCLib |
| `[` / `]` / `0` | Nudge lyric timing ±1.0s / reset offset (remembered per song) |
| `F` / `F11` / `Esc` | Toggle / Exit pure lyrics Fullscreen |

---

## Download & Run (Linux x86_64)

Grab the latest standalone executable from [GitHub Releases](https://github.com/KaiX-Jr/lyrica/releases/tag/v0.2.0-alpha):

```bash
chmod +x Lyrica-0.2.0-x86_64.AppImage
./Lyrica-0.2.0-x86_64.AppImage
```

---

## Build from Source
Requirements (Linux): Rust toolchain (`cargo`), GTK 4 (`gtk4`), PangoCairo, OpenGL/EGL (`mesa`), and D-Bus dev headers.
```bash
# Run workspace tests
cargo test --workspace --offline

# Run desktop visualizer
cargo run -p lyrica-app

# Build standalone release AppImage
./packaging/appimage/build_appimage.sh
```

## License
MIT — see [LICENSE](./LICENSE).
