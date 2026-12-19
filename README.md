<div align="center">
  <a href="https://kaix-jr.github.io/verselyr/"><img src="assets/branding/repository-banner.svg" width="100%" alt="Verselyr — See the song unfold. Native Linux lyrics visualizer." /></a>

  <h1>Verselyr</h1>
  <p><strong>Every word. Every beat. In sync.</strong></p>
  <p>Turn the music you're already playing into a living, word-synced lyric canvas.<br />Native to Linux &amp; Windows. Expressive by design. Open source.</p>
  <p>
    <a href="https://github.com/KaiX-Jr/verselyr/releases"><img alt="GitHub release" src="https://img.shields.io/github/v/release/KaiX-Jr/verselyr?include_prereleases&amp;style=flat-square&amp;color=DB749E&amp;label=release" /></a>
    <img alt="Linux x86_64 and ARM64" src="https://img.shields.io/badge/Linux-x86__64%20%2B%20ARM64-24242C?style=flat-square&amp;logo=linux&amp;logoColor=white" />
    <img alt="Windows x86_64" src="https://img.shields.io/badge/Windows-x86__64-24242C?style=flat-square&amp;logo=windows&amp;logoColor=60CDFF" />
    <img alt="Rust" src="https://img.shields.io/badge/Rust-native-24242C?style=flat-square&amp;logo=rust&amp;logoColor=white" />
    <a href="LICENSE.md"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-24242C?style=flat-square" /></a>
    <a href="https://github.com/KaiX-Jr/verselyr/actions/workflows/ci.yml"><img alt="CI tests" src="https://github.com/KaiX-Jr/verselyr/actions/workflows/ci.yml/badge.svg?branch=main" /></a>
    <a href="https://github.com/KaiX-Jr/verselyr/stargazers"><img alt="GitHub stars" src="https://img.shields.io/github/stars/KaiX-Jr/verselyr?style=flat-square&amp;color=C4A7E7" /></a>
  </p>
  <p>
    <a href="#in-motion"><img alt="See Verselyr in motion" src="https://img.shields.io/badge/Explore-See_it_in_motion-DB749E?style=for-the-badge" /></a>
    <a href="https://kaix-jr.github.io/verselyr/"><img alt="Visit website" src="https://img.shields.io/badge/Visit-Website-24242C?style=for-the-badge" /></a>
  </p>
  <p><sub>v0.2.5-alpha · Linux x86_64 / ARM64 (Wayland / X11) · Windows 10/11 x86_64 (SMTC / WASAPI)</sub></p>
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
  <img src="docs/showcase/depth-focus.png" width="100%" alt="Depth Focus renders Z-depth kinetic blur lyrics with album-art screen-edge aura and anchored clock" />
  <sub>Depth Focus · Built-in demo track, Midnight Signals</sub>
</div>

Verselyr transforms the song you're already listening to into a living lyric canvas. It follows your existing media player through MPRIS (Linux) or SMTC (Windows), retrieves synchronized lyrics, and renders them with expressive typography, album-art screen-edge aura, and audio-reactive shaders. No need to switch music players.

<div align="center">
<table>
  <tr>
    <td align="center" width="33%"><h2>26</h2><sub>LYRIC STYLES</sub></td>
    <td align="center" width="33%"><h2>7</h2><sub>SHADER BACKDROPS</sub></td>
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
    <td valign="top"><h3>Make every song yours</h3>Adjust timing per track, switch typefaces and shaders, pin your favorite tiles, or enable intra-song phrase switching. Your preferences are remembered.</td>
    <td valign="top"><h3>Made for the desktop</h3>Floating dark capsules, Minimal Corner HUD (<kbd>M</kbd>), 3.5-second auto-hiding controls, Lock-Screen Standby, instrumental beat visuals, and a seekable transcript (<kbd>T</kbd>).</td>
  </tr>
</table>

<a id="showcase"></a>

## Gallery

Curated kinetic typography, orbital timelines, motion scenes, and native bubbles, captured directly from the rebuilt desktop application.

<div align="center">
<table>
  <tr>
    <td width="50%" align="center"><img src="docs/showcase/depth-focus.png" width="100%" alt="Depth Focus lyric style" /><br /><strong>Depth Focus</strong><br /><sub>Z-depth kinetic blur behind the sung word.</sub></td>
    <td width="50%" align="center"><img src="docs/showcase/poster-lockup.png" width="100%" alt="Poster Lockup lyric style" /><br /><strong>Poster Lockup</strong><br /><sub>Condensed uppercase, fills, and hollow stroke words.</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/showcase/metro-path.png" width="100%" alt="Metro Path lyric style" /><br /><strong>Metro Path</strong><br /><sub>Glowing orb gliding across an angled node timeline.</sub></td>
    <td align="center"><img src="docs/showcase/magazine-stamp.png" width="100%" alt="Magazine Stamp lyric style" /><br /><strong>Magazine Stamp</strong><br /><sub>Mixed editorial weight with a vertical accent pill.</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/showcase/branches.png" width="100%" alt="Branches motion scene" /><br /><strong>Branches</strong><br /><sub>Organic branching curve lighting a node per word.</sub></td>
    <td align="center"><img src="docs/showcase/native-design.png" width="100%" alt="Native Design interface scene" /><br /><strong>Native Design</strong><br /><sub>Clean dark message bubbles over Edge Horizon.</sub></td>
  </tr>
</table>
<sub>Press <kbd>T</kbd> for the Synced Transcript or open <strong>Styles</strong> in the floating bar to pin styles and inspect live gradient tiles.</sub>
<p><a href="https://kaix-jr.github.io/verselyr/#showcase">Explore the interactive gallery on the website</a></p>
</div>

<a id="styles"></a>

<details>
<summary><strong>Explore the full style library</strong></summary>

| Collection | Styles |
| :-- | :-- |
| **Needle kinetic** · 8 | Depth Focus, Poster Lockup, Metro Path, Magazine Stamp, Spotlight Beam, Duet Split, Marquee Tape, Split Flap (with Reel Auto-Cycle &amp; Pinned Pool cycling) |
| **Audio kinetic** · 3 | Wave Baseline, Echo Trail, Audio Equalizer (5-band PipeWire/PulseAudio monitor reactivity) |
| **Kinetic type** · 4 | Ship, Fisheye, Visual, Fisheye Visual |
| **Motion scenes** · 8 | Codestyle, Codestyle Visual, Branches, Web, Constellation, Terminal Stream, Piano Roll, Orbital Ring |
| **Native &amp; sheet** · 3 | Native Design, Notification Stack, Synced Transcript |

More screenshots: [Split Flap](docs/showcase/split-flap.png) · [Wave Baseline](docs/showcase/wave-baseline.png) · [Piano Roll](docs/showcase/piano-roll.png) · [Orbital Ring](docs/showcase/orbital-ring.png) · [Echo Trail](docs/showcase/echo-trail.png) · [Audio Equalizer](docs/showcase/audio-equalizer.png).

</details>

<details>
<summary><strong>Shaders, typography & palettes</strong></summary>

| Collection | Options |
| :-- | :-- |
| **OpenGL shaders** · 7 | Album Aura (Reel 1), Neon Stage (Reel 2), Silk Drift, Starfield Streaks, Liquid Metaballs, Edge Horizon, Pure Black (Verci) |
| **Screen & atmosphere** · 2 | Toggleable album-art-matched Screen-Edge Aura and Radial Depth Streaks |
| **Typefaces** · 7 | SF Pro, SF Rounded, New York, Helvetica Neue, Avenir Next, Futura, Didot |
| **Color themes** · 5 | Album Match, Verci Rose, Warm Amber, Ice Slate, Custom |

Screen-Edge Aura samples edge highlights directly from your track's artwork, while multi-band PipeWire/PulseAudio monitor telemetry drives reactive shaders and lighting.

</details>

---

## Download

<div align="center">
  <p><strong>One experience. Linux &amp; Windows.</strong></p>
  <p><a href="https://github.com/KaiX-Jr/verselyr/releases/tag/v0.2.5-alpha"><img src="https://img.shields.io/badge/v0.2.5--alpha-Latest_release-DB749E?style=flat-square" alt="v0.2.5-alpha latest release" /></a></p>
</div>

### Ready to download

<div align="center">
  <p>
    <a href="https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.5-alpha/verselyr-0.2.5-x86_64-windows.zip"><img src="assets/branding/download-windows.svg" width="48%" alt="Download Windows portable .zip (x86_64)" /></a>
    <a href="https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.5-alpha/Verselyr-0.2.5-x86_64.AppImage"><img src="assets/branding/download-appimage.svg" width="48%" alt="Download AppImage (x86_64)" /></a>
  </p>
  <p>
    <a href="https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.5-alpha/verselyr_0.2.5_amd64.deb"><img src="assets/branding/download-debian.svg" width="48%" alt="Download Debian and Ubuntu .deb (x86_64)" /></a>
    <a href="https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.5-alpha/verselyr-0.2.5-1.x86_64.rpm"><img src="assets/branding/download-fedora.svg" width="48%" alt="Download Fedora .rpm (x86_64)" /></a>
  </p>
  <p>
    <a href="https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.5-alpha/verselyr-0.2.5-x86_64-linux.tar.gz"><img src="assets/branding/download-tarball.svg" width="48%" alt="Download portable tarball (x86_64)" /></a>
    <a href="#arm64"><img src="assets/branding/download-arm64.svg" width="48%" alt="ARM64 downloads — Debian package and portable tarball" /></a>
  </p>
  <p><sub><strong>Installation:</strong> <a href="#windows">Windows</a> · <a href="#debian-ubuntu">Debian / Ubuntu</a> · <a href="#fedora-rpm">Fedora / RPM</a> · <a href="#appimage">AppImage</a> · <a href="#portable-tarball">Tarball</a></sub></p>
  <p><a href="https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.5-alpha/SHA256SUMS.txt">SHA-256 checksums</a> · <a href="https://github.com/KaiX-Jr/verselyr/releases/tag/v0.2.5-alpha">Release notes</a> · <a href="https://github.com/KaiX-Jr/verselyr/releases">All releases</a></p>
</div>

### More ways to install — packaging previews

<div align="center">
  <p>
    <a href="packaging/arch/PKGBUILD"><img src="assets/branding/download-arch.svg" width="48%" alt="Arch Linux — source PKGBUILD" /></a>
    <a href="packaging/arch/verselyr-bin/PKGBUILD"><img src="assets/branding/download-arch-bin.svg" width="48%" alt="Arch binary — experimental local package recipe" /></a>
  </p>
  <p>
    <a href="packaging/flatpak/io.github.kaix_jr.Verselyr.yml"><img src="assets/branding/download-flatpak.svg" width="48%" alt="Flatpak — development manifest; no published bundle" /></a>
  </p>
  <p><sub><a href="#arch-linux">Arch source</a> · <a href="#arch-binary">Arch binary</a> · <a href="#flatpak">Flatpak status</a></sub></p>
</div>

> [!IMPORTANT]
> The four prebuilt downloads above are for x86_64 (amd64); ARM64 has a Debian package and a portable tarball. Arch recipes are available in this repository; AUR publication has not been confirmed. Flatpak packaging is in development. Verselyr is alpha software and requires GTK 4.14+, OpenGL 3.3+, and compatible runtime libraries.

<details>
<summary><strong>What's new in v0.2.5-alpha</strong></summary>

- **Native Windows 10/11 Port (`x86_64`)**: Portable ZIP with bundled GTK 4, Pango, Cairo, GLib, GDK-Pixbuf, and Adwaita icons — no MSYS2 or extra installs required.
- **Windows SMTC Media Sync & Core Audio Volume**: Automatically follows Spotify, Apple Music, Edge, Chrome, Firefox, VLC, mpv, and reverse-DNS / MSIX media sessions with interpolated timeline timestamps, cached thumbnails, seek/transport controls, and per-app session volume.
- **WASAPI Loopback Audio Reactivity & WGL OpenGL 3.3 Loader**: Native Core Audio loopback powers all audio-reactive styles and Kinetic Word Bloom without microphone access; `wglGetProcAddress` (+ `opengl32.dll` / `libEGL.dll` fallback) drives all 7 GLSL 3.3 shaders.
- **Windows First-Time Setup & CI**: Windows-aware runtime checks plus automated `windows-latest` CI testing and portable ZIP release packaging.

[Read the release notes](https://github.com/KaiX-Jr/verselyr/releases/tag/v0.2.5-alpha).

</details>

---

<a id="quick-start"></a>

## Installation

**Published packages: Windows 10/11 x86_64 · Linux x86_64 and ARM64 (Wayland / X11)**

Choose the package matching your OS or distribution. Each prebuilt package should be verified with the published SHA-256 checksum before installing or running it.

### Windows

<sub>Windows 10 / 11 (x86_64) · Portable ZIP · GTK 4, Pango, Cairo &amp; runtime DLLs bundled</sub>

```powershell
Invoke-WebRequest -Uri "https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.5-alpha/verselyr-0.2.5-x86_64-windows.zip" -OutFile "verselyr-0.2.5-x86_64-windows.zip"
Invoke-WebRequest -Uri "https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.5-alpha/SHA256SUMS.txt" -OutFile "SHA256SUMS.txt"
Get-FileHash .\verselyr-0.2.5-x86_64-windows.zip -Algorithm SHA256
Select-String -Path .\SHA256SUMS.txt -Pattern "verselyr-0.2.5-x86_64-windows.zip"
```

Once the SHA-256 hashes match, extract and launch:

```powershell
Expand-Archive .\verselyr-0.2.5-x86_64-windows.zip -DestinationPath .\verselyr
.\verselyr\verselyr-0.2.5-x86_64-windows\verselyr.exe
```

*(The portable build is currently unsigned, so Windows SmartScreen may show an "Unknown publisher" prompt on first launch. Use `verselyr-cli.exe` in the same folder for terminal lookup/preview.)*

### Debian / Ubuntu

<sub>Debian · Ubuntu · compatible Mint and Pop!_OS versions</sub>

```sh
curl -fLO https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.5-alpha/verselyr_0.2.5_amd64.deb &&
curl -fLO https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.5-alpha/SHA256SUMS.txt &&
grep -F 'verselyr_0.2.5_amd64.deb' SHA256SUMS.txt | sha256sum -c - &&
sudo apt install ./verselyr_0.2.5_amd64.deb
```

Launch **Verselyr** from your application menu or run `verselyr`.

### Fedora / RPM

<sub>Fedora and compatible RPM-based systems</sub>

```sh
curl -fLO https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.5-alpha/verselyr-0.2.5-1.x86_64.rpm &&
curl -fLO https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.5-alpha/SHA256SUMS.txt &&
grep -F 'verselyr-0.2.5-1.x86_64.rpm' SHA256SUMS.txt | sha256sum -c - &&
sudo dnf install ./verselyr-0.2.5-1.x86_64.rpm
```

For openSUSE, the equivalent local-package command is `sudo zypper install ./verselyr-0.2.5-1.x86_64.rpm` after downloading and verifying the file. The RPM uses Fedora-style dependency names; successful installation on openSUSE, RHEL or other RPM distributions is not guaranteed.

### Arch Linux

<sub>Arch · CachyOS · EndeavourOS · Manjaro (where dependencies are available)</sub>

The [source PKGBUILD](packaging/arch/PKGBUILD) builds the tagged release using Rust and creates a local pacman package. It declares both x86_64 and aarch64; this is not a promise of tested ARM64 compatibility.

```sh
sudo pacman -S --needed base-devel git
git clone https://github.com/KaiX-Jr/verselyr.git
cd verselyr/packaging/arch
makepkg -si
```

### Arch binary

The [verselyr-bin PKGBUILD](packaging/arch/verselyr-bin/PKGBUILD) packages the existing x86_64 binary tarball rather than recompiling Rust. It includes a SHA-256 hash and provides/conflicts with the source-built `verselyr` package.

This recipe is a packaging preview. Its source URL and checksum match the published x86_64 tarball.

For now, the recommended prebuilt alternatives are the [AppImage](#appimage) and [portable tarball](#portable-tarball). The recipe directory also contains generated `.SRCINFO` metadata used for AUR submissions. Neither recipe is presented here as a confirmed AUR publication.

### AppImage

<sub>Portable application · no system package installation</sub>

```sh
curl -fLO https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.5-alpha/Verselyr-0.2.5-x86_64.AppImage &&
curl -fLO https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.5-alpha/SHA256SUMS.txt &&
grep -F 'Verselyr-0.2.5-x86_64.AppImage' SHA256SUMS.txt | sha256sum -c - &&
chmod +x Verselyr-0.2.5-x86_64.AppImage &&
./Verselyr-0.2.5-x86_64.AppImage
```

If your desktop lacks FUSE support, consult your distribution's AppImage/FUSE documentation. The AppImage still requires a compatible runtime environment (and checks dependencies on first run).

### Portable tarball

<sub>Extract and run or install for your own user account</sub>

```sh
curl -fLO https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.5-alpha/verselyr-0.2.5-x86_64-linux.tar.gz &&
curl -fLO https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.5-alpha/SHA256SUMS.txt &&
grep -F 'verselyr-0.2.5-x86_64-linux.tar.gz' SHA256SUMS.txt | sha256sum -c - &&
tar -xzf verselyr-0.2.5-x86_64-linux.tar.gz &&
cd verselyr-0.2.5-x86_64-linux &&
./bin/verselyr
```

For optional user-local installation, run `./install.sh` from the extracted directory. The script defaults to `~/.local`; use the included `./uninstall.sh` to remove that installation. No root privileges are needed for the default prefix.

### Flatpak

<sub>Packaging in development · not a released Flatpak</sub>

The repository contains a [Flatpak manifest](packaging/flatpak/io.github.kaix_jr.Verselyr.yml) and [AppStream metadata](packaging/flatpak/io.github.kaix_jr.Verselyr.metainfo.xml) for app ID `io.github.kaix_jr.Verselyr`. The manifest uses GNOME 47, the Rust SDK extension and an offline Cargo build.

The local manifest still needs offline Rust dependency sources and build validation. There is no confirmed Flathub installation command or downloadable Flatpak bundle.

### ARM64

<sub>aarch64 · Debian package and portable tarball</sub>

If `uname -m` reports `aarch64`, download the [ARM64 Debian package](https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.5-alpha/verselyr_0.2.5_arm64.deb) or [ARM64 portable tarball](https://github.com/KaiX-Jr/verselyr/releases/download/v0.2.5-alpha/verselyr-0.2.5-aarch64-linux.tar.gz). Use the same verification and installation steps above with the ARM64 filename.

> [!TIP]
> First launch opens an interactive dependency check screen (`Screen → Run setup check…` anytime). No music playing? Press <kbd>D</kbd> or toggle **Demo** in the Music Picker to preview the built-in track, or import a local `.lrc` file.

### Compatibility

| | Requirements |
| :-- | :-- |
| Media players | Linux: Spotify, YouTube Music (`ytm-rs`), MPD, VLC, Firefox, Chromium (MPRIS2) · Windows: Spotify, Apple Music, Edge, Chrome, Firefox, VLC, mpv, desktop/MSIX players (SMTC) |
| Architecture | Linux x86_64 &amp; ARM64 (aarch64) · Windows 10/11 x86_64 portable ZIP |
| Graphics | GTK 4.14 and OpenGL 3.3 or newer (bundled inside the Windows portable ZIP) |
| Display | Wayland, X11, or Windows 10/11 Desktop |
| Audio effects | Linux: `parec` with PipeWire-Pulse or PulseAudio · Windows: built-in WASAPI loopback |

> [!NOTE]
> Verselyr is currently in alpha (`v0.2.5-alpha`). See the [v0.2.5-alpha release notes](https://github.com/KaiX-Jr/verselyr/releases/tag/v0.2.5-alpha). Word-level accuracy depends on the lyrics available for each track.

<a id="keyboard-controls"></a>

## Controls

<div align="center">
  <img src="docs/assets/hero-dark.png" alt="Verselyr stage showing Depth Focus lyrics, anchored top clock, and album-art screen-edge aura" width="100%" />
  <sub>Depth Focus stage · Anchored lock-screen clock, Screen-Edge Aura, and 3.5s auto-hiding capsules.</sub>
</div>

Open the **Music Picker** in the top-left pill or the top floating capsules (`Size`, `Font`, `Screen`, `Aesthetics`, `Styles`, `Transcript`) to switch players, inspect diagnostics, adjust timing presets (`-1s`, `-0.1s`, `0s`, `+0.1s`, `+1s`), typography, and shaders. Controls fade and hide after 3.5 seconds of inactivity.

| Shortcut | Action |
| :-- | :-- |
| <kbd>Space</kbd> | Play / pause |
| <kbd>S</kbd> | Open / close All Styles gallery drawer |
| <kbd>T</kbd> | Open / close Synced Transcript drawer (click any word to seek) |
| <kbd>M</kbd> | Toggle Minimal Corner HUD |
| <kbd>D</kbd> | Toggle built-in demo mode |
| <kbd>[</kbd> / <kbd>]</kbd> | Nudge lyric sync offset −500 ms / +500 ms |
| <kbd>F</kbd> / <kbd>F11</kbd> | Toggle fullscreen stage |
| <kbd>Esc</kbd> | Close open drawer / picker or exit fullscreen |

<a id="how-it-works"></a>

## Under the hood

Built in Rust, Verselyr separates media synchronization, lyric resolution and GPU-assisted rendering into dedicated components.

```mermaid
flowchart TD
    A["Music player · MPRIS2 / SMTC"] --> B["Drift-locked playback clock"]
    A --> C["Lyrics & artwork resolver"]
    C --> D["NetEase YRC → LRCLib / LRC fallback"]
    C --> E["Artwork → palette & edge colors"]
    F["Desktop audio · parec / WASAPI"] --> G["OpenGL 3.3 + Cairo stage"]
    B --> G
    D --> G
    E --> G
    G --> H["26 styles · 7 typefaces · 7 shaders"]
```

<details>
<summary><strong>Synchronization & rendering details</strong></summary>

- **Lyrics resolution:** NetEase YRC supplies millisecond word timings where available. LRCLib and local enhanced LRC supply fallback synced lines with length-weighted interpolation.
- **Drift correction:** A monotonic playback anchor and stored per-track offsets maintain smooth progression even when a player reports stale timestamps.
- **Audio monitoring:** `parec` reads `@DEFAULT_MONITOR@` through PipeWire-Pulse or PulseAudio across bass, mid, treble, beat, and level bands without microphone permissions.
- **Artwork pipeline:** Upgraded cover artwork feeds k-means palette extraction plus edge color sampling for the OpenGL 3.3 Screen-Edge Aura.
- **Graphics:** GTK 4, OpenGL 3.3 Core (`ShaderProg`), Cairo, and thread-local cached Pango `FontDescription`s render the stage at 60 fps alongside Lock-Screen Standby and auto-hiding floating capsules.
- **Seeking:** Transport and transcript controls use MPRIS2 `SetPosition` or `Seek` to move playback.

</details>

<details>
<summary><strong>Repository structure & local storage</strong></summary>

```text
crates/
├── verselyr-core/   # MPRIS, timing, lyrics, artwork and palette cache
├── verselyr-app/    # GTK 4, OpenGL 3.3 shaders, Cairo/Pango kinetic stage & floating HUD
└── verselyr-cli/    # Terminal diagnostics and lyric lookup
```

| Path | Contents |
| :-- | :-- |
| `~/.config/verselyr/settings.json` (Windows: `%APPDATA%\verselyr\Verselyr\config\settings.json`) | Preferences, window geometry, pinned styles and per-song offsets |
| `~/.cache/verselyr/lyrics/` (Windows: `%LOCALAPPDATA%\verselyr\verselyr\cache\lyrics\`) | Cached YRC and LRC lyric data |
| `~/.local/share/verselyr/lyrics/` (Windows: `%APPDATA%\verselyr\verselyr\data\lyrics\`) | Imported lyrics saved for individual recordings |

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
  <sub>Made for Linux &amp; Windows. Built with Rust. Open to everyone.</sub>
  <p><a href="https://kaix-jr.github.io/verselyr/">Website</a> · <a href="https://github.com/KaiX-Jr/verselyr/releases">Releases</a> · <a href="https://github.com/KaiX-Jr/verselyr/issues">Issues</a></p>
</div>
