<div align="center">

<br />

<img src="packaging/appimage/verselyr.svg" width="68" height="68" alt="Verselyr" />

<h1>Verselyr</h1>

<p>Real-time, word-by-word kinetic lyrics visualizer for Linux desktops</p>

<p>
  <a href="https://github.com/KaiX-Jr/verselyr/releases/tag/v0.2.0-alpha"><img src="docs/assets/badge-release.svg" alt="v0.2.0-alpha release" /></a>
  <img src="docs/assets/badge-platform.svg" alt="Linux x86_64" />
  <img src="docs/assets/badge-stack.svg" alt="Rust · GTK 4 · OpenGL 3.3" />
  <a href="LICENSE"><img src="docs/assets/badge-license.svg" alt="MIT License" /></a>
</p>

<p>
  <a href="https://kaix-jr.github.io/verselyr/"><strong>Website</strong></a>
  &nbsp;&middot;&nbsp;
  <a href="https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.0-alpha/Verselyr-0.2.0-x86_64.AppImage"><strong>Download AppImage (5.4 MB)</strong></a>
  &nbsp;&middot;&nbsp;
  <a href="#showcase">Showcase</a>
  &nbsp;&middot;&nbsp;
  <a href="#how-it-works">Pipeline</a>
  &nbsp;&middot;&nbsp;
  <a href="#styles">35 Styles</a>
  &nbsp;&middot;&nbsp;
  <a href="#keyboard-controls">Controls</a>
</p>

<br />

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/hero-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="docs/assets/hero-light.png" />
  <img src="docs/assets/hero-dark.png" alt="Verselyr desktop window running Vinyl Spin over Border glow with Liquid Glass top bar and Status Island open" width="100%" />
</picture>

</div>

<br />

Verselyr is a native Linux lyrics app built with Rust, GTK 4, and OpenGL 3.3 Core for Ubuntu, Arch Linux, Fedora, and Debian (Wayland and X11). It attaches to any **MPRIS2** session (**Spotify**, **YouTube Music / `ytm-rs`**, **MPD**, **VLC**, **Firefox**, **Chromium**), resolves millisecond word timestamps and cover artwork automatically, and renders 35 kinetic typography and analog deck styles at display refresh rate.

> [!TIP]
> No music player running right now? Launch the AppImage and enable **Demo track** under **Aesthetics**, or press <kbd>T</kbd> to audition all 35 styles live against the bundled preview track.

<a id="showcase"></a>

## Visual showcase

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/showcase/native-design.png" alt="Native Design Apple OS card showcase" />
      <br />
      <strong>Native Design</strong><br />
      <sub>Apple Maps pins, stacked Wallet confirm sheets, iridescent Cash cards with popping iMessage bubbles, and Sync pills cycling in time with each line</sub>
    </td>
    <td width="50%" valign="top">
      <img src="docs/showcase/messages-thread.png" alt="Messages Thread conversation showcase" />
      <br />
      <strong>Messages Thread</strong><br />
      <sub>Dark translucent iMessage window with grouped gradient bubbles, sculpted Bezier tails, typing dots, delivery receipt, and word-triggered Tapbacks</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/showcase/cassette.png" alt="Cassette analog deck lyric showcase" />
      <br />
      <strong>Cassette</strong><br />
      <sub>Translucent shell with continuously turning sprocket hubs, tape spool balance driven by song progress, and a tabular LCD counter</sub>
    </td>
    <td width="50%" valign="top">
      <img src="docs/showcase/audio-spectrum.png" alt="Audio Spectrum visualizer showcase" />
      <br />
      <strong>Audio Spectrum</strong><br />
      <sub>36-bar symmetric PipeWire equalizer dancing underneath crisp centered word-synced phrases</sub>
    </td>
  </tr>
</table>

<details>
<summary>Explore more rendered styles (Polaroid, Karaoke Sweep, Kinetic Poster, Codestyle, Visual, Constellation)</summary>
<br />
<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/showcase/polaroid.png" alt="Polaroid archival print style" />
      <sub><strong>Polaroid</strong> &mdash; Tilted archival print frame holding cover art and synced caption text</sub>
    </td>
    <td width="50%" valign="top">
      <img src="docs/showcase/karaoke-sweep.png" alt="Karaoke Sweep syllable fill style" />
      <sub><strong>Karaoke Sweep</strong> &mdash; Smooth left-to-right clipped syllable color sweep with spring lift</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/showcase/kinetic-poster.png" alt="Kinetic Poster editorial style" />
      <sub><strong>Kinetic Poster</strong> &mdash; Swiss editorial 3-word stack with active beat punch and hairline rule</sub>
    </td>
    <td width="50%" valign="top">
      <img src="docs/showcase/codestyle.png" alt="Codestyle TypeScript editor scene" />
      <sub><strong>Codestyle</strong> &mdash; Syntax-highlighted code canvas with line numbers, cue marks, and caret</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/showcase/visual.png" alt="Visual word stack with cue marks" />
      <sub><strong>Visual</strong> &mdash; Balanced stacked typography paired with inline outlined vector glyphs</sub>
    </td>
    <td width="50%" valign="top">
      <img src="docs/showcase/constellation.png" alt="Constellation star path scene" />
      <sub><strong>Constellation</strong> &mdash; Twinkling night sky linking sequential word nodes across each phrase</sub>
    </td>
  </tr>
</table>
</details>

<a id="how-it-works"></a>

## How sync & graphics work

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

## Quick start (Linux x86_64)

Download `Verselyr-0.2.0-x86_64.AppImage` and `SHA256SUMS.txt` from [GitHub Releases](https://github.com/KaiX-Jr/verselyr/releases/tag/v0.2.0-alpha):

```bash
chmod +x Verselyr-0.2.0-x86_64.AppImage
sha256sum -c SHA256SUMS.txt
./Verselyr-0.2.0-x86_64.AppImage
```

> [!NOTE]
> Requires a Linux desktop with GTK 4, OpenGL 3.3+, and D-Bus MPRIS2 (optional `parec` / PipeWire-Pulse for live audio reactivity). Double-clicking the AppImage integrates smoothly into app launchers alongside [`packaging/appimage/verselyr.desktop`](packaging/appimage/verselyr.desktop).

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
