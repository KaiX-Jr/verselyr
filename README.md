# Verselyr

**Word-by-word lyrics for Linux.** Verselyr follows the song playing in Spotify, YouTube Music, MPD, or another MPRIS player.

**[Download AppImage][appimage]** for Linux x86_64 · [Setup](#quick-start) · [Visual styles](#showcase) · [Website](https://kaix-jr.github.io/verselyr/)

<picture>
  <source media="(prefers-reduced-motion: no-preference)" srcset="docs/showcase/kinetic-poster-demo.webp" />
  <img src="docs/showcase/kinetic-poster-demo-still.webp" width="100%" alt="Verselyr's Kinetic Poster style highlights words from the demo track against the Wave Cyan background." />
</picture>

[appimage]: https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.0-alpha/Verselyr-0.2.0-x86_64.AppImage

<a id="quick-start"></a>

## Quick start (Linux x86_64)

Download `Verselyr-0.2.0-x86_64.AppImage` and `SHA256SUMS.txt` from [GitHub Releases](https://github.com/KaiX-Jr/verselyr/releases/tag/v0.2.0-alpha). In the download folder:

```bash
app=Verselyr-0.2.0-x86_64.AppImage
sha256sum -c SHA256SUMS.txt &&
  chmod +x "$app" &&
  "./$app"
```

Open Verselyr while a track is playing. Spotify, YouTube Music (`ytm-rs`), MPD, VLC, Firefox, and Chromium work when they expose a D-Bus MPRIS2 session.

No player running? Turn on **Demo track** under **Aesthetics**.

Verselyr runs on Wayland and X11 with GTK 4 and OpenGL 3.3+. Audio-reactive styles use `parec` with PipeWire-Pulse or PulseAudio.

<a id="showcase"></a>

## Visual showcase

Press <kbd>T</kbd> to switch among [35 styles](#styles) while the track plays. Here’s the same demo in Vinyl Spin and Messages Thread.

<p>
  <a href="docs/showcase/vinyl-spin-live.webp"><img src="docs/showcase/vinyl-spin-live.webp" width="49%" alt="Vinyl Spin: a record turns beside the current lyric." /></a>
  <a href="docs/showcase/messages-thread-live.webp"><img src="docs/showcase/messages-thread-live.webp" width="49%" alt="Messages Thread: successive lyric lines appear as chat bubbles." /></a>
</p>

<details>
<summary>Desktop controls and more screenshots</summary>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/hero-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="docs/assets/hero-light.png" />
  <img src="docs/assets/hero-dark.png" alt="The Verselyr window with playback, seeking, and lyric timing controls open." width="100%" />
</picture>

- **Decks and audio:** [Cassette](docs/showcase/cassette.png), [Polaroid](docs/showcase/polaroid.png), [Audio Spectrum](docs/showcase/audio-spectrum.png)
- **Typography:** [Karaoke Sweep](docs/showcase/karaoke-sweep.png), [Visual](docs/showcase/visual.png), [Codestyle](docs/showcase/codestyle.png)
- **Scenes:** [Constellation](docs/showcase/constellation.png), [Native Design](docs/showcase/native-design.png)

</details>

<a id="how-it-works"></a>

## How sync & graphics work

Verselyr is written in Rust and draws the lyric stage with GTK 4, Cairo, and OpenGL 3.3.

```mermaid
flowchart LR
    A["MPRIS2 Session<br/>Spotify · ytm-rs · MPD · Browser"] --> B["Drift-Locked Clock<br/>350 ms threshold + saved per-song nudge"]
    A --> C["Lyrics & Artwork Resolver<br/>NetEase YRC → LRCLib → Apple/Spotify Cover"]
    D["PipeWire Monitor<br/>@DEFAULT_MONITOR@ audio level"] --> E["OpenGL 3.3 + Cairo Stage<br/>15 Shaders · 35 Styles · 60 fps"]
    B --> E
    C --> E
```

- **Syllable timing with smart fallback:** Fetches NetEase YRC millisecond word arrays first; when unavailable, falls back to LRCLib synced LRC with length-weighted word timing interpolation and automatically uncensors masked tokens (`b***`, `****in'`) from clean reference lines.
- **Frozen-player position recovery:** Players like `ytm-rs` often report stale `Position` values between seeks; Verselyr keeps advancing smoothly from its monotonic anchor whenever player samples stall.
- **Monitor-only audio reactivity:** Reads desktop audio output directly from `@DEFAULT_MONITOR@` (`parec`) so *Audio Spectrum*, *Border glow*, and album shaders respond to kick/vocal dynamics without opening your microphone.
- **Automatic palette & afterglow:** Runs k-means extraction over upgraded cover artwork to pick readable `text`, `highlight`, and `secondary` ink colors, applying a subtle 2-second highlight afterglow across sung words.
- **Wayland glyph & progressive glass reliability:** Renders chrome labels through custom `CrispLabel` Cairo nodes (preventing Wayland GL atlas glyph drops) and pairs auto-hiding Liquid Glass capsules with a 2-band progressive top blur (`ProgressiveBlurBox`).

<a id="styles"></a>

## Styles, shaders & typography

Press <kbd>T</kbd> to open the live visual drawer or <kbd>S</kbd> to enable **Auto-Shuffle**, rotating across 25 stage styles every 5 seconds until locked.

| Category | Options |
| --- | --- |
| **Visualizers (4)** | `Vinyl Spin`, `Cassette`, `Polaroid`, `Audio Spectrum` |
| **OS & Messages (2)** | `Native Design`, `Messages Thread` |
| **Editorial (3)** | `Editorial Split`, `Liner Notes`, `Kinetic Poster` |
| **Typography (16)** | `Stage Scroll`, `Karaoke Sweep`, `Liquid Morph`, `Cinema Fade`, `Pulse Ribbon`, `Neon Pulse`, `Depth Tunnel`, `Spotlight`, `Glitch Text`, `Split Flap`, `Dynamic Text`, `Shimmer Text`, `Typewriter`, `Matrix Text`, `Sliced Text`, `Synced Transcript` |
| **Motion Scenes (10)** | `Ship`, `Fisheye`, `Visual`, `Fisheye Visual`, `Harmonic Wave`, `Codestyle`, `Codestyle Visual`, `Branches`, `Web`, `Constellation` |
| **Audio & Edge Shaders (6)** | `Border glow` (rotating perimeter rim), `Album glow`, `Silk drift`, `Starfield`, `Halo rings`, `Ambient frame` |
| **Interactive Physics (5)** | `Rain glass` (wipe droplets), `Fluid ink` (Navier-Stokes splats), `Water caustics` (ripples), `Metaballs · Crimson`, `Metaballs · Album` |
| **Atmospheric Waves (4)** | `Wave · Rose`, `Wave · Cyan`, `Wave · Aurora`, `Ink dark` |
| **Typefaces (12)** | Inter Display, Inter Sans, Inter Light, Adwaita Sans, Space Grotesk, Nimbus Condensed, Noto Serif, Fraunces Serif, Century Schoolbook, Chancery Script, JetBrains Mono, Maple Mono |
| **Ink Directions (5)** | `Album` (cover-derived), `Paper`, `Amber`, `Ice`, `Custom` |

## Playback, sync & sharing

Click the top-right **Status Island** pill to expand full playback and export controls:

- **Scrubbable timeline & transport:** Click anywhere along the progress bar to seek (`MPRIS2 SetPosition` / `Seek`), or trigger `Previous`, `Play / Pause`, and `Next`.
- **Per-song timing memory:** Fine-tune lyrics sync in `±0.25 s` or `±1.0 s` steps (`-10 s` to `+10 s`); each song's offset persists automatically in `~/.config/verselyr/settings.json`.
- **One-key PNG card & quote export:** Copy the current lyric line with artist/title credit (<kbd>C</kbd>) or export a `1600x900` PNG card (<kbd>P</kbd>) straight to `~/Pictures/Verselyr/`.

<a id="keyboard-controls"></a>

## Keyboard controls

| Key | Action |
| --- | --- |
| <kbd>Space</kbd> | Play or pause active player (or Demo track) |
| <kbd>Ctrl</kbd> + <kbd>&larr;</kbd> / <kbd>&rarr;</kbd> | Previous or next track |
| <kbd>T</kbd> | Open or close Styles gallery |
| <kbd>L</kbd> | Toggle scrollable Synced Transcript (click any word to seek) |
| <kbd>S</kbd> | Toggle automatic Style Shuffle |
| <kbd>C</kbd> | Copy active lyric line and track credit to clipboard |
| <kbd>P</kbd> | Export `1600x900` PNG card to `~/Pictures/Verselyr/` |
| <kbd>R</kbd> | Force refresh lyrics from NetEase / LRCLib |
| <kbd>[</kbd> / <kbd>]</kbd> / <kbd>0</kbd> | Nudge lyric timing `-1.0 s` / `+1.0 s` / reset offset |
| <kbd>F</kbd> / <kbd>F11</kbd> / <kbd>Esc</kbd> | Toggle or exit pure lyrics fullscreen |

## Project layout

```text
crates/
├── verselyr-core/   # MPRIS2 watcher, drift-locked clock, NetEase YRC + LRCLib, artwork & palette cache
├── verselyr-app/    # GTK 4 window, OpenGL 3.3 core & physics shaders, Cairo/Pango renderers, Status Island
└── verselyr-cli/    # Standalone terminal diagnostics and lyric lookup utility
```

| Local Path | Purpose |
| --- | --- |
| `~/.config/verselyr/settings.json` | Saved style, font, shader preset, ink palette, window size & per-song offsets |
| `~/.cache/verselyr/lyrics/` | Offline cached YRC / LRC track payloads |
| `~/Pictures/Verselyr/` | Exported `1600x900` PNG lyric cards (<kbd>P</kbd>) |

## License

MIT &mdash; see [LICENSE](./LICENSE).
