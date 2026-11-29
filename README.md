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
    <a href="https://github.com/KaiX-Jr/verselyr/actions/workflows/ci.yml"><img alt="Linux tests" src="https://github.com/KaiX-Jr/verselyr/actions/workflows/ci.yml/badge.svg?branch=main" /></a>
    <a href="https://github.com/KaiX-Jr/verselyr/stargazers"><img alt="GitHub stars" src="https://img.shields.io/github/stars/KaiX-Jr/verselyr?style=flat-square&amp;color=C4A7E7" /></a>
  </p>
  <p>
    <a href="#in-motion"><img alt="See Verselyr in motion" src="https://img.shields.io/badge/Explore-See_it_in_motion-DB749E?style=for-the-badge" /></a>
    <a href="https://kaix-jr.github.io/verselyr/"><img alt="Visit website" src="https://img.shields.io/badge/Visit-Website-24242C?style=for-the-badge" /></a>
  </p>
  <p><sub>v0.2.1-alpha · Published builds for x86_64 · Wayland / X11</sub></p>
  <p>
    <a href="#in-motion">In motion</a> ·
    <a href="#experience">Experience</a> ·
    <a href="#gallery">Gallery</a> ·
    <a href="#download">Download</a> ·
    <a href="#installation">Installation</a> ·
    <a href="#controls">Controls</a> ·
    <a href="#under-the-hood">Architecture</a> ·
    <a href="#open-source">Contribute</a>
  </p>
</div>

---

## In motion

### Launch film

<div align="center">
  <a href="https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.1-alpha/verselyr-launch.mp4"><img src="assets/branding/launch-film.svg" width="100%" alt="Verselyr launch film — open the MP4 video, 6.1 MB" /></a>
  <p><a href="https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.1-alpha/verselyr-launch.mp4"><strong>Open or download the launch video (.mp4)</strong></a> · <a href="https://github.com/KaiX-Jr/verselyr/releases/tag/v0.2.1-alpha">Release assets</a></p>
</div>

### Live application preview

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

---

## Download

<div align="center">
  <p><strong>One experience. Your choice of Linux.</strong></p>
  <p><a href="https://github.com/KaiX-Jr/verselyr/releases/tag/v0.2.1-alpha"><img src="https://img.shields.io/badge/v0.2.1--alpha-Latest_release-DB749E?style=flat-square" alt="v0.2.1-alpha latest release" /></a> <img src="https://img.shields.io/badge/Published_builds-x86__64-24242C?style=flat-square" alt="Published builds: x86_64" /></p>
</div>

### Ready to download

<div align="center">
  <p>
    <a href="https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.1-alpha/verselyr_0.2.1_amd64.deb"><img src="assets/branding/download-debian.svg" width="48%" alt="Debian &amp; Ubuntu — .deb — download 3.6 MB" /></a>
    <a href="https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.1-alpha/verselyr-0.2.1-1.x86_64.rpm"><img src="assets/branding/download-fedora.svg" width="48%" alt="Fedora &amp; RPM — .rpm — download 3.6 MB" /></a>
  </p>
  <p>
    <a href="https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.1-alpha/Verselyr-0.2.1-x86_64.AppImage"><img src="assets/branding/download-appimage.svg" width="48%" alt="AppImage — download 5.6 MB" /></a>
    <a href="https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.1-alpha/verselyr-0.2.1-x86_64-linux.tar.gz"><img src="assets/branding/download-tarball.svg" width="48%" alt="Portable tarball — download 4.6 MB" /></a>
  </p>
  <p><sub><strong>Installation:</strong> <a href="#debian-ubuntu">Debian / Ubuntu</a> · <a href="#fedora-rpm">Fedora / RPM</a> · <a href="#appimage">AppImage</a> · <a href="#portable-tarball">Tarball</a></sub></p>
  <p><a href="https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.1-alpha/SHA256SUMS.txt">SHA-256 checksums</a> · <a href="https://github.com/KaiX-Jr/verselyr/releases/tag/v0.2.1-alpha">Release notes</a> · <a href="https://github.com/KaiX-Jr/verselyr/releases">All releases</a></p>
</div>

### More ways to install — packaging previews

<div align="center">
  <p>
    <a href="packaging/arch/PKGBUILD"><img src="assets/branding/download-arch.svg" width="48%" alt="Arch Linux — source PKGBUILD" /></a>
    <a href="packaging/arch/verselyr-bin/PKGBUILD"><img src="assets/branding/download-arch-bin.svg" width="48%" alt="Arch binary — experimental local package recipe" /></a>
  </p>
  <p>
    <a href="packaging/flatpak/io.github.kaix_jr.Verselyr.yml"><img src="assets/branding/download-flatpak.svg" width="48%" alt="Flatpak — development manifest; no published bundle" /></a>
    <a href=".github/workflows/release.yml"><img src="assets/branding/download-arm64.svg" width="48%" alt="ARM64 — build workflow; no released binaries" /></a>
  </p>
  <p><sub><a href="#arch-linux">Arch source</a> · <a href="#arch-binary">Arch binary</a> · <a href="#flatpak">Flatpak status</a> · <a href="#arm64">ARM64 status</a></sub></p>
</div>

> [!IMPORTANT]
> The four prebuilt downloads above are published for x86_64 (amd64). Arch recipes are available in this repository; AUR publication has not been confirmed. Flatpak and ARM64 are in development, not published downloads. Verselyr is alpha software and requires compatible runtime libraries (GTK 4.14+, OpenGL 3.3+ and other dependencies). Compatibility with every distribution or release is not guaranteed.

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

<a id="quick-start"></a>

## Installation

**Published packages: Linux x86_64 · Wayland / X11**

Choose the package matching your distribution. Run the commands in a terminal from a writable download directory. Each prebuilt package should be verified with the published SHA-256 checksum before installing or running it.

### Debian / Ubuntu

<sub>Debian · Ubuntu · compatible Mint and Pop!_OS versions</sub>

```sh
curl -fLO https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.1-alpha/verselyr_0.2.1_amd64.deb &&
curl -fLO https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.1-alpha/SHA256SUMS.txt &&
grep -F 'verselyr_0.2.1_amd64.deb' SHA256SUMS.txt | sha256sum -c - &&
sudo apt install ./verselyr_0.2.1_amd64.deb
```

Launch **Verselyr** from your application menu or run `verselyr`.

### Fedora / RPM

<sub>Fedora and compatible RPM-based systems</sub>

```sh
curl -fLO https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.1-alpha/verselyr-0.2.1-1.x86_64.rpm &&
curl -fLO https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.1-alpha/SHA256SUMS.txt &&
grep -F 'verselyr-0.2.1-1.x86_64.rpm' SHA256SUMS.txt | sha256sum -c - &&
sudo dnf install ./verselyr-0.2.1-1.x86_64.rpm
```

For openSUSE, the equivalent local-package command is `sudo zypper install ./verselyr-0.2.1-1.x86_64.rpm` after downloading and verifying the file. The RPM uses Fedora-style dependency names; successful installation on openSUSE, RHEL or other RPM distributions is not guaranteed.

### Arch Linux

<sub>Arch · CachyOS · EndeavourOS · Manjaro (where dependencies are available)</sub>

The [source PKGBUILD](packaging/arch/PKGBUILD) builds the tagged release using Rust and creates a local pacman package. It declares both x86_64 and aarch64; this is not a promise of tested ARM64 compatibility.

```sh
sudo pacman -S --needed base-devel git
git clone https://github.com/KaiX-Jr/verselyr.git
cd verselyr/packaging/arch
makepkg -si
```

> [!CAUTION]
> Packaging preview: the current source recipe skips source checksum verification. Review the recipe and verify the tagged source before building. For a simpler x86_64 installation with a published checksum, use AppImage or the portable tarball.

### Arch binary

The [verselyr-bin PKGBUILD](packaging/arch/verselyr-bin/PKGBUILD) packages the existing x86_64 binary tarball rather than recompiling Rust. It includes a SHA-256 hash and provides/conflicts with the source-built `verselyr` package.

This recipe is experimental. Its license-install step currently references the older `LICENSE` filename, while the tarball build script packages `LICENSE.md`. Fix and test the recipe before distributing the package.

For now, the recommended prebuilt alternatives are the [AppImage](#appimage) and [portable tarball](#portable-tarball). The recipe directory also contains generated `.SRCINFO` metadata used for AUR submissions. Neither recipe is presented here as a confirmed AUR publication.

### AppImage

<sub>Portable application · no system package installation</sub>

```sh
curl -fLO https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.1-alpha/Verselyr-0.2.1-x86_64.AppImage &&
curl -fLO https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.1-alpha/SHA256SUMS.txt &&
grep -F 'Verselyr-0.2.1-x86_64.AppImage' SHA256SUMS.txt | sha256sum -c - &&
chmod +x Verselyr-0.2.1-x86_64.AppImage &&
./Verselyr-0.2.1-x86_64.AppImage
```

If your desktop lacks FUSE support, consult your distribution's AppImage/FUSE documentation. The AppImage still requires a compatible runtime environment.

### Portable tarball

<sub>Extract and run or install for your own user account</sub>

```sh
curl -fLO https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.1-alpha/verselyr-0.2.1-x86_64-linux.tar.gz &&
curl -fLO https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.1-alpha/SHA256SUMS.txt &&
grep -F 'verselyr-0.2.1-x86_64-linux.tar.gz' SHA256SUMS.txt | sha256sum -c - &&
tar -xzf verselyr-0.2.1-x86_64-linux.tar.gz &&
cd verselyr-0.2.1-x86_64-linux &&
./bin/verselyr
```

For optional user-local installation, run `./install.sh` from the extracted directory. The script defaults to `~/.local`; use the included `./uninstall.sh` to remove that installation. No root privileges are needed for the default prefix.

### Flatpak

<sub>Packaging in development · not a released Flatpak</sub>

The repository contains a [Flatpak manifest](packaging/flatpak/io.github.kaix_jr.Verselyr.yml) and [AppStream metadata](packaging/flatpak/io.github.kaix_jr.Verselyr.metainfo.xml) for app ID `io.github.kaix_jr.Verselyr`. The manifest uses GNOME 47, the Rust SDK extension and an offline Cargo build.

The local manifest still needs offline Rust dependency sources and build validation before a reproducible Flatpak or Flathub submission can be offered. There is no confirmed Flathub installation command or downloadable Flatpak bundle for v0.2.1-alpha.

### ARM64

<sub>aarch64 · build infrastructure added</sub>

The [release workflow](.github/workflows/release.yml) now defines an ARM64 job for Debian and portable tarball packages. No ARM64 binaries are attached to v0.2.1-alpha at the time of this update. Check [GitHub Releases](https://github.com/KaiX-Jr/verselyr/releases) for future published assets.

Use `uname -m` to check your architecture: `x86_64` is the currently published architecture; `aarch64` needs a compatible ARM64 build.

> [!TIP]
> No music playing? Choose **Try demo** to explore the visuals, or **Load .lrc…** to preview a timed lyric file. Import during playback to save the lyrics for that recording. Both line-timed and enhanced word-timed LRC are supported. Choose **Use online lyrics** in Playback & Sync to remove the saved copy and look up lyrics again.

### Compatibility

| | Requirements |
| :-- | :-- |
| Media players | Spotify, YouTube Music (`ytm-rs`), MPD, VLC, Firefox, Chromium and other MPRIS-compatible players |
| Architecture | Published: x86_64 (amd64); ARM64 packaging in development |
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
| <kbd>R</kbd> | Refresh online lyrics from NetEase / LRCLib |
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
| `~/.local/share/verselyr/lyrics/` | Imported lyrics saved for individual recordings |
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
| Security | [Report vulnerabilities privately](SECURITY.md) · [Safe local configuration](SECURE_CONFIGURATION.md) |
| Brand | [Name and logo usage guidance](BRAND.md) |

---

<div align="center">
  <img src="packaging/appimage/verselyr.svg" width="40" height="40" alt="Verselyr" />
  <p><strong>Let the music speak.</strong></p>
  <sub>Made for Linux. Built with Rust. Open to everyone.</sub>
  <p><a href="https://kaix-jr.github.io/verselyr/">Website</a> · <a href="https://github.com/KaiX-Jr/verselyr/releases">Releases</a> · <a href="https://github.com/KaiX-Jr/verselyr/issues">Issues</a></p>
</div>
