<div align="center">
  <a href="https://kaix-jr.github.io/verselyr/"><img src="assets/branding/repository-banner.svg" width="100%" alt="Verselyr — See the song unfold. Native Linux lyrics visualizer." /></a>

  <h1>Verselyr</h1>
  <p><strong>Every word. Every beat. In sync.</strong></p>
  <p>Turn the music you're already playing into a living, word-synced lyric canvas.<br />Native to Linux. Expressive by design. Open source.</p>
  <p>
    <a href="https://github.com/KaiX-Jr/verselyr/releases"><img alt="GitHub release" src="https://img.shields.io/github/v/release/KaiX-Jr/verselyr?include_prereleases&amp;style=flat-square&amp;color=DB749E&amp;label=release" /></a>
    <img alt="Linux" src="https://img.shields.io/badge/Linux-x86__64-24242C?style=flat-square&amp;logo=linux&amp;logoColor=white" />
    <img alt="Rust" src="https://img.shields.io/badge/Rust-native-24242C?style=flat-square&amp;logo=rust&amp;logoColor=white" />
    <a href="LICENSE.md"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-24242C?style=flat-square" /></a>
    <a href="https://github.com/KaiX-Jr/verselyr/stargazers"><img alt="GitHub stars" src="https://img.shields.io/github/stars/KaiX-Jr/verselyr?style=flat-square&amp;color=C4A7E7" /></a>
  </p>
  <p>
    <a href="https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.0-alpha/verselyr_0.2.0_amd64.deb"><img alt="Download .deb (Debian / Ubuntu)" src="https://img.shields.io/badge/Download-.deb_(Debian/Ubuntu)-DB749E?style=for-the-badge&amp;logo=debian&amp;logoColor=white" /></a>
    <a href="https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.0-alpha/verselyr-0.2.0-1.x86_64.rpm"><img alt="Download .rpm (Fedora / openSUSE)" src="https://img.shields.io/badge/Download-.rpm_(Fedora)-24242C?style=for-the-badge&amp;logo=fedora&amp;logoColor=white" /></a>
    <a href="https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.0-alpha/Verselyr-0.2.0-x86_64.AppImage"><img alt="Download AppImage" src="https://img.shields.io/badge/Download-AppImage-24242C?style=for-the-badge&amp;logo=linux&amp;logoColor=white" /></a>
    <a href="https://kaix-jr.github.io/verselyr/"><img alt="Visit website" src="https://img.shields.io/badge/Visit-Website-24242C?style=for-the-badge&amp;logoColor=white" /></a>
  </p>
  <p><sub>v0.2.0-alpha · Linux x86_64 · Wayland / X11</sub></p>
  <p>
    <a href="#experience">Experience</a> ·
    <a href="#gallery">Gallery</a> ·
    <a href="#installation">Installation</a> ·
    <a href="#controls">Controls</a> ·
    <a href="#under-the-hood">Architecture</a> ·
    <a href="#open-source">Contribute</a>
  </p>
</div>

---

## In motion

<div align="center">
  <picture>
    <source media="(prefers-reduced-motion: no-preference)" srcset="docs/showcase/kinetic-poster-demo.webp" />
    <img src="docs/showcase/kinetic-poster-demo-still.webp" width="100%" alt="Kinetic Poster animates synchronized lyrics across a dark stage" />
  </picture>
  <sub>Kinetic Poster · Built-in demo track, Midnight Signals</sub>
</div>

Verselyr transforms the song you're already listening to into a living lyric canvas. It follows your existing media player through MPRIS, retrieves synchronized lyrics, and renders them with expressive typography, artwork-inspired palettes and audio-reactive motion. No need to switch music players.

<div align="center">
<table>
  <tr>
    <td align="center" width="33%"><h2>35</h2><sub>LYRIC STYLES</sub></td>
    <td align="center" width="33%"><h2>15</h2><sub>SHADER EFFECTS</sub></td>
    <td align="center" width="33%"><h2>60 FPS</h2><sub>RENDERING TARGET</sub></td>
  </tr>
</table>
</div>

<a id="experience"></a>

<<<<<<< HEAD
## Experience

**The music stays in your player. The stage belongs to you.**

<table>
  <tr>
    <td width="50%" valign="top"><h3>Lyrics that follow the music</h3>Millisecond-level word timing when available, with intelligent interpolation for line-synced lyrics and recovery from stalled player timestamps.</td>
    <td width="50%" valign="top"><h3>A stage for every mood</h3>Choose from cinematic typography, retro decks, chat interfaces, immersive scenes and interactive visual effects.</td>
  </tr>
  <tr>
    <td valign="top"><h3>Sound becomes motion</h3>Audio-reactive effects respond to your desktop's playback output, without accessing your microphone.</td>
    <td valign="top"><h3>Colour with character</h3>Automatic palettes derived from album artwork, customizable ink colours and a soft afterglow that follows sung words.</td>
  </tr>
  <tr>
    <td valign="top"><h3>Make every song yours</h3>Adjust timing per track, switch fonts and effects, or shuffle styles automatically. Your preferences are remembered.</td>
    <td valign="top"><h3>Made for the desktop</h3>Native GTK 4 controls, fullscreen lyrics, a seekable transcript, and one-key exports of shareable lyric cards.</td>
  </tr>
</table>
=======
### Debian / Ubuntu / Linux Mint / Pop!_OS (`.deb`)

```bash
curl -LO https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.0-alpha/verselyr_0.2.0_amd64.deb
sudo apt install ./verselyr_0.2.0_amd64.deb
verselyr
```

### Fedora / RHEL / openSUSE (`.rpm`)

```bash
curl -LO https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.0-alpha/verselyr-0.2.0-1.x86_64.rpm
sudo dnf install ./verselyr-0.2.0-1.x86_64.rpm
verselyr
```

### Arch Linux / Manjaro (`PKGBUILD`)

```bash
git clone https://github.com/KaiX-Jr/verselyr.git
cd verselyr/packaging/arch && makepkg -si
```

### Universal Linux (`AppImage` or `.tar.gz`)

Save the [AppImage][appimage] and its [checksum file][checksum] in the same folder, then run:

```bash
app=Verselyr-0.2.0-x86_64.AppImage
sha256sum -c --ignore-missing SHA256SUMS.txt &&
  chmod +x "$app" &&
  "./$app"
```

Or use the [portable `.tar.gz`][tarball] (`tar -xzf verselyr-0.2.0-x86_64-linux.tar.gz && cd verselyr-0.2.0-x86_64-linux && ./install.sh`).

Play a song in your player, then open Verselyr. Without a player, choose **Try demo** or **Load .lrc…** to preview a timed lyric file. If a song is playing, an imported `.lrc` follows that song until you switch tracks or refresh from the providers.

<details>
<summary>Player compatibility and requirements</summary>

Verselyr reads D-Bus MPRIS2 sessions from Spotify, YouTube Music (`ytm-rs`), MPD, VLC, Firefox, and Chromium. It needs GTK 4 and OpenGL 3.3+ on Wayland or X11. Audio-reactive styles use `parec` with PipeWire-Pulse or PulseAudio.

See the [v0.2.0-alpha release notes](https://github.com/KaiX-Jr/verselyr/releases/tag/v0.2.0-alpha).

</details>
>>>>>>> 1a34235 (Add .deb, .rpm, .tar.gz, and Arch Linux packaging)

<a id="showcase"></a>

## Gallery

Analog decks, kinetic type and immersive scenes, all from the actual desktop application.

<div align="center">
<table>
  <tr>
    <td width="50%" align="center"><img src="docs/showcase/vinyl-spin-live.webp" width="100%" alt="Animated vinyl record with lyrics" /><br /><strong>Vinyl Spin</strong><br /><sub>Analog nostalgia, in motion.</sub></td>
    <td width="50%" align="center"><img src="docs/showcase/messages-thread-live.webp" width="100%" alt="Lyrics displayed as animated chat bubbles" /><br /><strong>Messages Thread</strong><br /><sub>Lyrics as a conversation.</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/showcase/cassette.png" width="100%" alt="Cassette lyric style" /><br /><strong>Cassette</strong><br /><sub>Rewind the aesthetic.</sub></td>
    <td align="center"><img src="docs/showcase/audio-spectrum.png" width="100%" alt="Audio Spectrum lyric style" /><br /><strong>Audio Spectrum</strong><br /><sub>See the sound.</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/showcase/karaoke-sweep.png" width="100%" alt="Karaoke Sweep typography" /><br /><strong>Karaoke Sweep</strong><br /><sub>Follow every word.</sub></td>
    <td align="center"><img src="docs/showcase/constellation.png" width="100%" alt="Constellation motion scene" /><br /><strong>Constellation</strong><br /><sub>A universe of lyrics.</sub></td>
  </tr>
</table>
<sub>Press <kbd>T</kbd> to explore styles without interrupting playback.</sub>
<p><a href="https://kaix-jr.github.io/verselyr/#showcase">Explore the interactive gallery on the website</a></p>
</div>

<a id="styles"></a>

<details>
<summary><strong>Explore the full style library</strong></summary>

| Collection | Styles |
| :-- | :-- |
| **Visualizers** · 4 | Vinyl Spin, Cassette, Polaroid, Audio Spectrum |
| **Interfaces** · 2 | Native Design, Messages Thread |
| **Editorial** · 3 | Editorial Split, Liner Notes, Kinetic Poster |
| **Typography** · 16 | Stage Scroll, Karaoke Sweep, Liquid Morph, Cinema Fade, Pulse Ribbon, Neon Pulse, Depth Tunnel, Spotlight, Glitch Text, Split Flap, Dynamic Text, Shimmer Text, Typewriter, Matrix Text, Sliced Text, Synced Transcript |
| **Motion scenes** · 10 | Ship, Fisheye, Visual, Fisheye Visual, Harmonic Wave, Codestyle, Codestyle Visual, Branches, Web, Constellation |

More screenshots: [Polaroid](docs/showcase/polaroid.png) · [Visual](docs/showcase/visual.png) · [Codestyle](docs/showcase/codestyle.png) · [Native Design](docs/showcase/native-design.png).

</details>

<details>
<summary><strong>Shaders, typography & palettes</strong></summary>

| Collection | Options |
| :-- | :-- |
| **Audio & edge** · 6 | Border glow, Album glow, Silk drift, Starfield, Halo rings, Ambient frame |
| **Interactive physics** · 5 | Rain glass, Fluid ink, Water caustics, Metaballs · Crimson, Metaballs · Album |
| **Atmospheric** · 4 | Wave · Rose, Wave · Cyan, Wave · Aurora, Ink dark |
| **Typefaces** · 12 | Inter Display, Inter Sans, Inter Light, Adwaita Sans, Space Grotesk, Nimbus Condensed, Noto Serif, Fraunces Serif, Century Schoolbook, Chancery Script, JetBrains Mono, Maple Mono |
| **Ink palettes** · 5 | Album, Paper, Amber, Ice, Custom |

Rain glass responds to wiping, Fluid ink creates fluid splats, and Water caustics produces interactive ripples. Auto-Shuffle cycles through 25 stage styles every five seconds until locked.

</details>

<a id="quick-start"></a>

## Installation

**Linux · x86_64 · Wayland / X11**

### Debian / Ubuntu / Linux Mint / Pop!_OS (`.deb`)

```sh
curl -LO https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.0-alpha/verselyr_0.2.0_amd64.deb
sudo apt install ./verselyr_0.2.0_amd64.deb
verselyr
```

### Fedora / RHEL / openSUSE (`.rpm`)

```sh
curl -LO https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.0-alpha/verselyr-0.2.0-1.x86_64.rpm
sudo dnf install ./verselyr-0.2.0-1.x86_64.rpm
verselyr
```

### Arch Linux / Manjaro (`PKGBUILD`)

```sh
git clone https://github.com/KaiX-Jr/verselyr.git
cd verselyr/packaging/arch && makepkg -si
```

### Universal Linux (`AppImage` or `.tar.gz`)

1. Download the [AppImage](https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.0-alpha/Verselyr-0.2.0-x86_64.AppImage) (or [`.tar.gz`](https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.0-alpha/verselyr-0.2.0-x86_64-linux.tar.gz)) and [SHA256 checksums](https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.0-alpha/SHA256SUMS.txt) into the same directory.
2. Open a terminal in that directory and verify, enable and launch the AppImage:

```sh
sha256sum -c --ignore-missing SHA256SUMS.txt &&
chmod +x Verselyr-0.2.0-x86_64.AppImage &&
./Verselyr-0.2.0-x86_64.AppImage
```

3. Start playing music in your preferred player. Verselyr follows the active MPRIS session.

> [!TIP]
> No music playing? Enable **Demo track** in **Aesthetics** to explore the visuals immediately.

### Compatibility

| | Requirements |
| :-- | :-- |
| Media players | Spotify, YouTube Music (`ytm-rs`), MPD, VLC, Firefox, Chromium and other MPRIS-compatible players |
| Graphics | GTK 4 and OpenGL 3.3 or newer |
| Display | Wayland or X11 |
| Audio effects | `parec` with PipeWire-Pulse or PulseAudio |

> [!NOTE]
> Verselyr is currently in alpha. See the [v0.2.0-alpha release notes](https://github.com/KaiX-Jr/verselyr/releases/tag/v0.2.0-alpha) for release-specific information. Word-level accuracy depends on the lyrics available for each track.
=======
- **Player selection:** Leave the picker on **Automatic**, or select a specific MPRIS player. A selected player stays selected when it stops or disconnects.
- **Scrubbable timeline & transport:** Click anywhere along the progress bar to seek (`MPRIS2 SetPosition` / `Seek`), or trigger `Previous`, `Play / Pause`, and `Next`.
- **Per-song timing memory:** Fine-tune lyrics sync in `±0.25 s` or `±1.0 s` steps (`-10 s` to `+10 s`); each song's offset persists automatically in `~/.config/verselyr/settings.json`.
- **One-key PNG card & quote export:** Copy the current lyric line with artist/title credit (<kbd>C</kbd>) or export a `1600x900` PNG card (<kbd>P</kbd>) straight to `~/Pictures/Verselyr/`.
>>>>>>> 1a34235 (Add .deb, .rpm, .tar.gz, and Arch Linux packaging)

<a id="keyboard-controls"></a>

## Controls

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/hero-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/hero-light.png" />
    <img src="docs/assets/hero-dark.png" alt="Verselyr with its playback and timing controls expanded" width="100%" />
  </picture>
  <sub>Status Island · Playback, progress and lyric timing at your fingertips.</sub>
</div>

Expand the **Status Island** at the top right for playback, scrubbing, export and lyric timing controls. Fine-tune synchronization in 0.25-second or 1-second steps (up to ±10 seconds); the offset is saved for each song.

| Shortcut | Action |
| :-- | :-- |
| <kbd>Space</kbd> | Play / pause |
| <kbd>Ctrl</kbd> + <kbd>←</kbd> / <kbd>→</kbd> | Previous / next track |
| <kbd>T</kbd> | Open / close style gallery |
| <kbd>L</kbd> | Toggle synced transcript; click a word to seek |
| <kbd>S</kbd> | Toggle Auto-Shuffle |
| <kbd>C</kbd> | Copy current lyric and track credit |
| <kbd>P</kbd> | Export a 1600 × 900 PNG lyric card |
| <kbd>R</kbd> | Refresh lyrics from NetEase / LRCLib |
| <kbd>[</kbd> / <kbd>]</kbd> | Adjust timing −1 / +1 second |
| <kbd>0</kbd> | Reset timing offset |
| <kbd>F</kbd> / <kbd>F11</kbd> / <kbd>Esc</kbd> | Toggle or exit fullscreen lyrics |

<a id="how-it-works"></a>

## Under the hood

Built in Rust, Verselyr separates media synchronization, lyric resolution and GPU-assisted rendering into dedicated components.

```mermaid
flowchart TD
    A["Music player · MPRIS2"] --> B["Drift-locked playback clock"]
    A --> C["Lyrics & artwork resolver"]
    C --> D["NetEase YRC → LRCLib fallback"]
    C --> E["Artwork → colour palette"]
    F["Desktop audio · parec"] --> G["OpenGL + Cairo lyric stage"]
    B --> G
    D --> G
    E --> G
    G --> H["35 styles · 15 shaders"]
```

<details>
<summary><strong>Synchronization & rendering details</strong></summary>

- **Lyrics resolution:** NetEase YRC supplies millisecond word timings where available. LRCLib provides fallback line-synced LRC with length-weighted timing interpolation. Clean reference lines can restore masked words.
- **Drift correction:** A monotonic playback anchor, 350 ms drift threshold and stored track offsets maintain smooth progression even when a player reports stale timestamps.
- **Audio monitoring:** `parec` reads `@DEFAULT_MONITOR@` through PipeWire-Pulse or PulseAudio; microphone access is not needed for the visualizer.
- **Artwork pipeline:** Upgraded artwork from Apple/Spotify sources feeds k-means palette extraction for readable text, highlights and secondary colours. Sung words retain a two-second afterglow.
- **Graphics:** GTK 4, OpenGL 3.3, Cairo and Pango provide the visual stage. Custom `CrispLabel` rendering addresses Wayland glyph issues, while `ProgressiveBlurBox` adds the two-band blur behind the auto-hiding Liquid Glass controls.
- **Seeking:** Transport controls use MPRIS2 `SetPosition` or `Seek` to move playback.

</details>

<details>
<summary><strong>Repository structure & local storage</strong></summary>

```text
crates/
├── verselyr-core/   # MPRIS, timing, lyrics, artwork and palette cache
├── verselyr-app/    # GTK, OpenGL, shaders, Cairo/Pango, Status Island
└── verselyr-cli/    # Terminal diagnostics and lyric lookup
```

| Path | Contents |
| :-- | :-- |
| `~/.config/verselyr/settings.json` | Preferences, window geometry and per-song offsets |
| `~/.cache/verselyr/lyrics/` | Cached YRC and LRC lyric data |
| `~/Pictures/Verselyr/` | Exported PNG lyric cards |

</details>

## Open source

Verselyr is released under the [MIT License](LICENSE.md). Contributions, bug reports and ideas for visual styles are welcome.

| Resource | Explore |
| :-- | :-- |
| Releases | [Download builds](https://github.com/KaiX-Jr/verselyr/releases) · [Changelog](CHANGELOG.md) |
| Contributing | [Contributor guide](CONTRIBUTING.md) · [Proposed roadmap](ROADMAP.md) |
| Community | [Report a bug or request a feature](https://github.com/KaiX-Jr/verselyr/issues) |
| Design | [Desktop application design system](DESIGN.md) |
| License | [MIT license guide](OPEN_SOURCE.md) · [Official legal text](LICENSE.md) |

---

<div align="center">
  <img src="packaging/appimage/verselyr.svg" width="40" height="40" alt="Verselyr" />
  <p><strong>Let the music speak.</strong></p>
  <sub>Made for Linux. Built with Rust. Open to everyone.</sub>
  <p><a href="https://kaix-jr.github.io/verselyr/">Website</a> · <a href="https://github.com/KaiX-Jr/verselyr/releases">Releases</a> · <a href="https://github.com/KaiX-Jr/verselyr/issues">Issues</a></p>
</div>
