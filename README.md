<div align="center">

<img src="packaging/appimage/lyrica.svg" width="64" height="64" alt="Lyrica" />

<h1>Lyrica</h1>

<p>A native Linux desktop lyrics visualizer synced word by word with your music player</p>

<p>
  <a href="https://github.com/KaiX-Jr/lyrica/releases/tag/v0.2.0-alpha"><strong>Download v0.2.0-alpha AppImage</strong></a>
  &nbsp;&middot;&nbsp;
  <a href="#styles">35 styles</a>
  &nbsp;&middot;&nbsp;
  <a href="#backgrounds">15 shader backgrounds</a>
  &nbsp;&middot;&nbsp;
  <a href="#keyboard-controls">Controls</a>
</p>

<br />

<img src="docs/showcase/vinyl-spin.png" alt="Lyrica Vinyl Spin view showing spinning record, album label, tonearm, and word-by-word lyrics" width="100%" />

</div>

<br />

Lyrica connects directly to any **MPRIS2** player on your Linux session (Spotify, YouTube Music, MPD, VLC, Chromium, Firefox), pulls millisecond word timings and high-resolution cover art, extracts colors from the active album, and draws every syllable at display refresh rate using GTK 4, OpenGL 3.3 Core shaders, and Cairo/Pango vector typography.

## Why it feels alive

- **Word-by-word vocal sync:** Queries NetEase YRC timestamps first for per-word timing, falls back to LRCLib synced lines with length-weighted word interpolation, and restores censored tokens (`b***`, `****in'`) when clean reference lyrics exist.
- **Frozen-clock drift compensation:** Uses an anchored playback clock (`350 ms` drift tolerance) so players that stop updating `Position` mid-song (including `ytm-rs`) continue gliding at 60 fps.
- **Desktop audio monitoring without microphone access:** Captures `@DEFAULT_MONITOR@` via PipeWire/PulseAudio (`parec`) so *Audio Spectrum*, *Border glow*, and album shaders react to playback transients rather than room noise.
- **Artwork & ink palette extraction:** Upgrades album thumbnails from Apple Music and Spotify, runs k-means clustering to derive readable `text`, `highlight`, and `secondary` ink colors, and tints a 2-second vocal afterglow across recently sung words.
- **Liquid Glass stage & progressive top blur:** Top chrome fades away after 3 seconds of pointer inactivity while an edge-anchored progressive blur softens lines scrolling toward the bar.
- **Wayland glyph reliability:** UI controls, menus, and buttons render through custom Cairo/Pango nodes (`CrispLabel`) so text stays intact across hybrid AMD/NVIDIA Wayland compositors.

## Visual directions

<table>
  <tr>
    <td width="50%">
      <img src="docs/showcase/native-design.png" alt="Native Design Apple OS card style" />
      <sub><strong>Native Design</strong> &mdash; Cycling Apple Maps, Wallet confirm sheets, Cash card with iMessage pop bubble, and Sync pills synced line by line</sub>
    </td>
    <td width="50%">
      <img src="docs/showcase/messages-thread.png" alt="Messages Thread dark conversation style" />
      <sub><strong>Messages Thread</strong> &mdash; Grouped dark conversation bubbles with Bezier tails, typing indicator, delivery receipt, and word Tapbacks</sub>
    </td>
  </tr>
  <tr>
    <td width="50%">
      <img src="docs/showcase/cassette.png" alt="Cassette tape deck lyric style" />
      <sub><strong>Cassette</strong> &mdash; Dual rotating hub reels proportional to track progress with a live tabular counter</sub>
    </td>
    <td width="50%">
      <img src="docs/showcase/audio-spectrum.png" alt="Audio Spectrum visualizer style" />
      <sub><strong>Audio Spectrum</strong> &mdash; 36-bar symmetric desktop-audio equalizer anchored underneath kinetic lyrics</sub>
    </td>
  </tr>
</table>

<details>
<summary>More style renders (Polaroid, Karaoke Sweep, Kinetic Poster, Codestyle, Constellation)</summary>
<br />
<table>
  <tr>
    <td width="50%">
      <img src="docs/showcase/polaroid.png" alt="Polaroid instant frame style" />
      <sub><strong>Polaroid</strong> &mdash; Archival print frame holding cover artwork and synced bottom mat text</sub>
    </td>
    <td width="50%">
      <img src="docs/showcase/karaoke-sweep.png" alt="Karaoke Sweep syllable fill style" />
      <sub><strong>Karaoke Sweep</strong> &mdash; Left-to-right clipped syllable color sweep with spring upward lift</sub>
    </td>
  </tr>
  <tr>
    <td width="50%">
      <img src="docs/showcase/kinetic-poster.png" alt="Kinetic Poster editorial layout" />
      <sub><strong>Kinetic Poster</strong> &mdash; Swiss editorial 3-word grid with active-word punch and line progress rule</sub>
    </td>
    <td width="50%">
      <img src="docs/showcase/codestyle.png" alt="Codestyle TypeScript editor lyric scene" />
      <sub><strong>Codestyle</strong> &mdash; Multi-line editor gutter with syntax colors, word icons, and blinking caret</sub>
    </td>
  </tr>
  <tr>
    <td width="50%">
      <img src="docs/showcase/visual.png" alt="Visual stacked word cards with cue marks" />
      <sub><strong>Visual</strong> &mdash; Balanced stacked phrase typography with inline outlined vector cue icons</sub>
    </td>
    <td width="50%">
      <img src="docs/showcase/constellation.png" alt="Constellation star path scene" />
      <sub><strong>Constellation</strong> &mdash; Twinkling night starfield tracing connected word nodes per line</sub>
    </td>
  </tr>
</table>
</details>

<a id="styles"></a>

## Styles

Open the visual gallery with <kbd>T</kbd> or press <kbd>S</kbd> to toggle **Auto-Shuffle**, which rotates across 25 stage styles every 5 seconds until you lock one.

| Family | Included styles |
| --- | --- |
| Visualizers | Vinyl Spin, Cassette, Polaroid, Audio Spectrum |
| OS & Messages | Native Design, Messages Thread |
| Editorial | Editorial Split, Liner Notes, Kinetic Poster |
| Typography | Stage Scroll, Karaoke Sweep, Liquid Morph, Cinema Fade, Pulse Ribbon, Neon Pulse, Depth Tunnel, Spotlight, Glitch Text, Split Flap, Dynamic Text, Shimmer Text, Typewriter, Matrix Text, Sliced Text, Synced Transcript |
| Kinetic Type & Scenes | Ship, Fisheye, Visual, Fisheye Visual, Harmonic Wave, Codestyle, Codestyle Visual, Branches, Web, Constellation |

Click any word inside **Synced Transcript** (<kbd>L</kbd>) to seek your active player directly to that moment.

<a id="backgrounds"></a>

## Backgrounds, typography & ink

| Setting | Options |
| --- | --- |
| Audio & Perimeter Shaders | `Border glow` (rotating squircle rim aura), `Album glow`, `Silk drift`, `Starfield`, `Halo rings`, `Ambient frame` |
| Interactive Physics Shaders | `Rain glass` (drag to wipe condensation droplets), `Fluid ink` (pointer velocity splashes), `Water caustics` (click ripples), `Metaballs · Crimson`, `Metaballs · Album` |
| Atmospheric Surfaces | `Wave · Rose`, `Wave · Cyan`, `Wave · Aurora`, `Ink dark` |
| Fonts (12) | Inter Display, Inter Sans, Inter Light, Adwaita Sans, Space Grotesk, Nimbus Condensed, Noto Serif, Fraunces Serif, Century Schoolbook, Chancery Script, JetBrains Mono, Maple Mono |
| Ink Themes | `Album` (extracted from cover), `Paper`, `Amber`, `Ice`, plus `Custom` (manual Lyric, Highlight & Secondary pickers) |

## Playback, sync & sharing

Click the top-right **Status Island** pill to expand full controls without cluttering the lyric canvas:

- **Interactive timeline & transport:** Click anywhere along the progress bar to seek (`MPRIS2 SetPosition` / `Seek`), or control `Previous`, `Play / Pause`, and `Next`.
- **Per-song timing sync:** Adjust offset in `±0.25 s` or `±1.0 s` steps (`-10 s` to `+10 s`); offsets are remembered per track across sessions.
- **Instant export:** Copy the active lyric line with song credit (<kbd>C</kbd>) or render a `1600x900` PNG card (<kbd>P</kbd>) directly to `~/Pictures/Lyrica/`.

<a id="keyboard-controls"></a>

## Keyboard controls

| Key | Action |
| --- | --- |
| <kbd>Space</kbd> | Play or pause the active player (or Demo mode) |
| <kbd>Ctrl</kbd> + <kbd>&larr;</kbd> / <kbd>&rarr;</kbd> | Previous or next track |
| <kbd>T</kbd> | Open or close the Styles gallery |
| <kbd>L</kbd> | Toggle scrollable Synced Transcript (click words to seek) |
| <kbd>S</kbd> | Toggle automatic Style Shuffle |
| <kbd>C</kbd> | Copy active lyric line and track credit to clipboard |
| <kbd>P</kbd> | Export a `1600x900` PNG card to `~/Pictures/Lyrica/` |
| <kbd>R</kbd> | Refresh lyrics from NetEase / LRCLib |
| <kbd>[</kbd> / <kbd>]</kbd> / <kbd>0</kbd> | Nudge lyric timing `-1.0 s` / `+1.0 s` / reset offset |
| <kbd>F</kbd> / <kbd>F11</kbd> / <kbd>Esc</kbd> | Toggle or exit pure lyrics fullscreen |

## Download & run

Get the latest standalone Linux x86_64 executable from [Releases](https://github.com/KaiX-Jr/lyrica/releases/tag/v0.2.0-alpha):

```bash
chmod +x Lyrica-0.2.0-x86_64.AppImage
sha256sum -c SHA256SUMS.txt
./Lyrica-0.2.0-x86_64.AppImage
```

**Requirements:** Linux x86_64 with GTK 4, OpenGL 3.3+, and D-Bus MPRIS2 (optional `parec` / PipeWire-Pulse for live audio reactivity). Double-click any MPRIS2 track to start; if no player is running, toggle **Demo track** inside **Aesthetics** or browse every style immediately inside **Styles** (<kbd>T</kbd>).

## Local files

| Purpose | Path |
| --- | --- |
| Saved preferences & per-song offsets | `~/.config/lyrica/settings.json` |
| Cached track lyrics | `~/.cache/lyrica/lyrics/` |
| Exported `1600x900` PNG cards | `~/Pictures/Lyrica/` |

## License

MIT &mdash; see [LICENSE](./LICENSE).
