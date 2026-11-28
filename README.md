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
    <a href="#download"><img alt="Choose your Linux download" src="https://img.shields.io/badge/Get_Verselyr-Choose_your_Linux-DB749E?style=for-the-badge&amp;logo=linux&amp;logoColor=white" /></a>
    <a href="https://kaix-jr.github.io/verselyr/"><img alt="Visit website" src="https://img.shields.io/badge/Visit-Website-24242C?style=for-the-badge" /></a>
  </p>
  <p><sub>v0.2.1-alpha · Linux x86_64 · Wayland / X11</sub></p>
  <p>
    <a href="#download">Download</a> ·
    <a href="#experience">Experience</a> ·
    <a href="#gallery">Gallery</a> ·
    <a href="#installation">Installation</a> ·
    <a href="#controls">Controls</a> ·
    <a href="#under-the-hood">Architecture</a> ·
    <a href="#open-source">Contribute</a>
  </p>
</div>

---

## Download

<div align="center">
  <p><strong>One experience. Your choice of Linux.</strong></p>
  <p><a href="https://github.com/KaiX-Jr/verselyr/releases/tag/v0.2.1-alpha"><img src="https://img.shields.io/badge/v0.2.1--alpha-Latest_prerelease-DB749E?style=flat-square" alt="v0.2.1-alpha latest prerelease" /></a> <img src="https://img.shields.io/badge/Architecture-x86__64-24242C?style=flat-square" alt="x86_64" /></p>
</div>

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="https://img.shields.io/badge/DEB-24242C?style=flat-square&amp;logo=debian&amp;logoColor=white" alt="Debian &amp; Ubuntu" />
      <h3>Debian &amp; Ubuntu</h3>
      <p>For compatible Debian-based desktops, including Linux Mint and Pop!_OS. · 3.6 MB</p>
      <a href="https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.1-alpha/verselyr_0.2.1_amd64.deb"><strong>Download .deb ↓</strong></a> · <a href="#debian-ubuntu">Install guide</a>
    </td>
    <td width="50%" valign="top">
      <img src="https://img.shields.io/badge/RPM-24242C?style=flat-square&amp;logo=fedora&amp;logoColor=white" alt="Fedora &amp; RPM-based Linux" />
      <h3>Fedora &amp; RPM-based Linux</h3>
      <p>Native RPM package for compatible Fedora systems; other RPM distributions may require dependency adjustments. · 3.6 MB</p>
      <a href="https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.1-alpha/verselyr-0.2.1-1.x86_64.rpm"><strong>Download .rpm ↓</strong></a> · <a href="#fedora-rpm">Install guide</a>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="https://img.shields.io/badge/PKGBUILD-24242C?style=flat-square&amp;logo=archlinux&amp;logoColor=white" alt="Arch Linux &amp; derivatives" />
      <h3>Arch Linux &amp; derivatives</h3>
      <p>Build the tagged release locally with the included PKGBUILD. For Arch, CachyOS, EndeavourOS and compatible derivatives.</p>
      <a href="https://github.com/KaiX-Jr/verselyr/tree/main/packaging/arch"><strong>View PKGBUILD ↓</strong></a> · <a href="#arch-linux">Install guide</a>
    </td>
    <td width="50%" valign="top">
      <img src="https://img.shields.io/badge/APPIMAGE-24242C?style=flat-square&amp;logo=linux&amp;logoColor=white" alt="AppImage" />
      <h3>AppImage</h3>
      <p>Run without a system package installation on compatible x86_64 Linux desktops. · 5.6 MB</p>
      <a href="https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.1-alpha/Verselyr-0.2.1-x86_64.AppImage"><strong>Download AppImage ↓</strong></a> · <a href="#appimage">Install guide</a>
    </td>
  </tr>
  <tr>
    <td colspan="2" valign="top">
      <img src="https://img.shields.io/badge/TAR.GZ-24242C?style=flat-square&amp;logo=linux&amp;logoColor=white" alt="Portable tarball" />
      <h3>Portable tarball</h3>
      <p>Extract and run, or install into your user account with the included install script. · 4.6 MB</p>
      <a href="https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.1-alpha/verselyr-0.2.1-x86_64-linux.tar.gz"><strong>Download .tar.gz ↓</strong></a> · <a href="#portable-tarball">Install guide</a>
    </td>
  </tr>
</table>

<div align="center">
  <p><a href="https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.1-alpha/SHA256SUMS.txt">SHA-256 checksums</a> · <a href="https://github.com/KaiX-Jr/verselyr/releases/tag/v0.2.1-alpha">Release notes</a> · <a href="https://github.com/KaiX-Jr/verselyr/releases">All releases</a></p>
  <sub>Four prebuilt formats · One source-build recipe · Linux x86_64</sub>
</div>

> [!IMPORTANT]
> This is an alpha release. Packages are available in these formats, but compatibility depends on the distribution's runtime libraries (GTK 4.14+, OpenGL 3.3+ and other dependencies). Not every listed distribution or version has been verified. No ARM64 build is listed in this release.

<details>
<summary><strong>What's new in v0.2.1-alpha</strong></summary>

- Responsive playback controls during lyric and artwork lookups; stale lookups are cancelled on rapid track changes.
- Clearer player, lookup and missing-lyrics states, with a built-in demo and local `.lrc` import.
- Automatic or pinned MPRIS player selection.
- Idle background and lyric redraws pause to reduce unnecessary work.
- AppImage, Debian, RPM and portable tarball packages with SHA-256 checksums.

[Read the release notes](https://github.com/KaiX-Jr/verselyr/releases/tag/v0.2.1-alpha).

</details>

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

Choose the package matching your distribution. Run the commands in a terminal from a writable download directory. Each prebuilt package can be verified with the published SHA-256 checksum before installing or running it.

### Debian / Ubuntu

<sub>Debian · Ubuntu · compatible Mint and Pop!_OS versions</sub>

```sh
curl -fLO https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.1-alpha/verselyr_0.2.1_amd64.deb
curl -fLO https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.1-alpha/SHA256SUMS.txt
grep -F 'verselyr_0.2.1_amd64.deb' SHA256SUMS.txt | sha256sum -c - &&
sudo apt install ./verselyr_0.2.1_amd64.deb
```

Launch **Verselyr** from your application menu or run `verselyr`.

### Fedora / RPM

<sub>Fedora and compatible RPM-based systems</sub>

```sh
curl -fLO https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.1-alpha/verselyr-0.2.1-1.x86_64.rpm
curl -fLO https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.1-alpha/SHA256SUMS.txt
grep -F 'verselyr-0.2.1-1.x86_64.rpm' SHA256SUMS.txt | sha256sum -c - &&
sudo dnf install ./verselyr-0.2.1-1.x86_64.rpm
```

For openSUSE, the equivalent local-package command is `sudo zypper install ./verselyr-0.2.1-1.x86_64.rpm` after downloading and verifying the file. The RPM uses Fedora-style dependency names; successful installation on openSUSE, RHEL or other RPM distributions is not guaranteed.

### Arch Linux

<sub>Arch · CachyOS · EndeavourOS · Manjaro (where dependencies are available)</sub>

```sh
git clone https://github.com/KaiX-Jr/verselyr.git
cd verselyr/packaging/arch
makepkg -si
```

This uses the repository's [PKGBUILD](packaging/arch/PKGBUILD), which builds the tagged source release. Install Arch's build prerequisites (including `base-devel` and `git`) first. It is a local package recipe, not a claim that Verselyr is published in the AUR.

### AppImage

<sub>Portable application · no system package installation</sub>

```sh
curl -fLO https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.1-alpha/Verselyr-0.2.1-x86_64.AppImage
curl -fLO https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.1-alpha/SHA256SUMS.txt
grep -F 'Verselyr-0.2.1-x86_64.AppImage' SHA256SUMS.txt | sha256sum -c - &&
chmod +x Verselyr-0.2.1-x86_64.AppImage &&
./Verselyr-0.2.1-x86_64.AppImage
```

If your desktop lacks FUSE support, consult your distribution's AppImage/FUSE documentation. The AppImage still requires a compatible runtime environment.

### Portable tarball

<sub>Extract and run or install for your own user account</sub>

```sh
curl -fLO https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.1-alpha/verselyr-0.2.1-x86_64-linux.tar.gz
curl -fLO https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.1-alpha/SHA256SUMS.txt
grep -F 'verselyr-0.2.1-x86_64-linux.tar.gz' SHA256SUMS.txt | sha256sum -c - &&
tar -xzf verselyr-0.2.1-x86_64-linux.tar.gz &&
cd verselyr-0.2.1-x86_64-linux &&
./bin/verselyr
```

For optional user-local installation, run `./install.sh` from the extracted directory. The script defaults to `~/.local`; use the included `./uninstall.sh` to remove that installation. No root privileges are needed for the default prefix.

> [!TIP]
> No music playing? Choose **Try demo** to explore the visuals, or **Load .lrc…** to preview a timed lyric file. If a song is playing, imported lyrics follow that song until you switch tracks or refresh from the providers.

### Compatibility

| | Requirements |
| :-- | :-- |
| Media players | Spotify, YouTube Music (`ytm-rs`), MPD, VLC, Firefox, Chromium and other MPRIS-compatible players |
| Architecture | x86_64 (amd64) |
| Graphics | GTK 4.14 and OpenGL 3.3 or newer |
| Display | Wayland or X11 |
| Audio effects | `parec` with PipeWire-Pulse or PulseAudio |

> [!NOTE]
> Verselyr is currently in alpha. See the [v0.2.1-alpha release notes](https://github.com/KaiX-Jr/verselyr/releases/tag/v0.2.1-alpha). Word-level accuracy depends on the lyrics available for each track.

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

Leave the player picker on **Automatic**, or select a specific MPRIS player. It stays selected when it stops or disconnects.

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
