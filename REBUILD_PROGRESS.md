# Verselyr Full UI & Experience Rebuild — Progress & OpenCode Handoff

**Scope:** Kept `crates/verselyr-core` and `crates/verselyr-cli` intact; rebuilt `crates/verselyr-app/src/` cleanly from scratch to unify **Verci 2 (`verci.xyz`)** design language and **Needle Reels 1 & 2 (`@needlemacb` / `@needledesktop`)** kinetic lyric stage experiences.  
**Last Updated:** 2026-12-06

---

## Completed Clean-Room Modules (`crates/verselyr-app/src/`)

| Module | What Was Built | Status |
| --- | --- | --- |
| `theme.rs` | Verci 2 pure `#000000` canvas & `#0B0B0D` panels, hairline `1px` inset rings, `#FB6E90` coral-rose accent, floating capsule pills, Standby editorial serif clock & glass card CSS, minimal corner badge & gear CSS | Done |
| `styles.rs` | 15 curated `LyricStyle` presets (`DepthFocus`, `PosterLockup`, `MetroPath`, `MagazineStamp`, `Ship`, `Fisheye`, `Visual`, `FisheyeVisual`, `Codestyle`, `CodestyleVisual`, `Branches`, `Web`, `Constellation`, `NativeDesign`, `SyncedTranscript`), Verci 15 radial+linear card gradients, 7 Verci typefaces (`SF Pro`, `SF Rounded`, `New York`, `Helvetica Neue`, `Avenir Next`, `Futura`, `Didot`), 7 `BackgroundPreset` stages, `LyricColorTheme` | Done |
| `preferences.rs` | Atomic `settings.json` persistence in `ProjectDirs::from("xyz", "verselyr", "Verselyr")` with lenient serde migration for retired v0.2.1 keys | Done |
| `ambience.rs` | PipeWire/PulseAudio `@DEFAULT_MONITOR@` loopback (`parec`) computing live multi-band `AudioBands { bass, mid, treble, beat, level }` | Done |
| `picker.rs` | Rebuilt Music Picker & Diagnostics engine: `250ms` MPRIS2 loop, `worker_threads(2)`, `PlayerBrand` detection (`Spotify`, `Apple Music`, browsers, media players), Verci 4-step checklist, `-1s`/`-0.1s`/`0s`/`+0.1s`/`+1s` nudge, Reel 2 intra-song phrase switching (`resolved_render_style`), `.lrc` import, unit tests | Done |
| `backgrounds.rs` | OpenGL 3.3 Core (`glow`) shader stage (`AlbumAura` blurred full-bleed cover, `NeonStage` edge-lit indigo/magenta, `SilkDrift`, `Starfield`, `Metaballs`, `EdgeHorizon`, `PureVoid`) + additive Reel 1 Screen-Edge Aura & Radial Speed-Line Streaks passes | Done |
| `typography.rs` | `thread_local!` cached Pango `FontDescription` factory + Cairo rounded-rect, palette, artwork surface, and vector glyph helpers | Done |
| `lyrics_stage.rs` | Clean-room Cairo renderers for all 15 `LyricStyle` modes + `draw_style_tile` Verci gradient thumbnails + pixel render verification test | Done |
| `transcript.rs` | Interactive Verci/Kokonut synced lyric sheet with click-to-seek and auto-follow (`Jump to active line`) | Done |
| `chrome.rs` | Music Picker & Diagnostics popover, All Styles gallery drawer (`Select`, `Pin ★`, `Reel Auto-Cycle`, pagination dots, `<`/`>` preview arrows), Reel 1 Standby stage (`210x210` cover + editorial clock + frosted scrubbable mini-player), and `Size`/`Font`/`Screen`/`Aesthetics` overlay popovers | Done |
| `main.rs` | Unified GTK4 window shell with Verci floating bar, Reel 1 anchored top-center serif clock, Minimal Corner HUD (`M`), auto-hiding top bar, keyboard shortcuts (`Space`, `F`/`F11`, `M`, `S`, `T`, `D`, `[`/`]`, `Esc`), and throttled VSync loop | Done |

**Removed Legacy Files:** `ambient.rs`, `crisp_label.rs`, `engine.rs`, `gradient_wave.rs`, `kokonut_bg.rs`, `progressive_blur.rs`, `renderer.rs`, `status_island.rs`, `style_gallery.rs`, `transcript_view.rs`.

---

## Keyboard Shortcuts
- `Space` — Play / Pause (live player or Demo preview)
- `M` — Toggle Minimal Corner HUD (Reel 1 & 2 zero-chrome mode with tiny corner badge + bottom-right gear)
- `S` — Open / close All Styles gallery & live preview
- `T` — Toggle interactive Synced Transcript
- `D` — Toggle Demo preview track
- `[` / `]` — Nudge lyric timing `-0.5s` / `+0.5s`
- `F` / `F11` (or double-click stage) — Toggle Fullscreen
- `Esc` — Close open popover/drawer or exit Fullscreen

---

- **Verified:** `cargo test --workspace` (26 tests passing, 0 warnings), `./packaging/appimage/build_appimage.sh` (`dist/Verselyr-0.2.3-x86_64.AppImage`), and `./packaging/appimage/smoke_test.sh dist/Verselyr-0.2.3-x86_64.AppImage x11` (`AppImage launched and rendered on x11`).
- **Latest Polish Applied:**
  - Removed per-frame `LyricTrack` deep cloning (`Arc<LyricTrack>`), cached all GL uniform locations at shader link time (`ShaderProg`), throttled Music Picker UI updates (`prev_pill`/`prev_diag`), reduced `DepthFocus` ghost pass overhead + switched Cairo antialias to `Fast`, and gated animation redraws to a steady 60fps (`16ms`) cadence.
  - Added album-art-matched Screen-Edge Aura, Radial Depth Streaks, and fixed Inter Display tabular lock-screen clock (`56px` active / `86px` standby).
  - Auto-hides all HUD chrome (`topbar_shell`, `top_veil`, `corner_badge`, `corner_gear`, plus fullscreen pointer) after `2.5s` of idle activity.
  - Updated GitHub docs (`README.md`, `CHANGELOG.md`, `ROADMAP.md`, `CONTRIBUTING.md`), packaging (`deb`, `rpm`, `flatpak`), and GitHub Pages (`docs/index.html`, `docs/llms.txt`, `docs/sitemap.xml`, `docs/assets/`, `docs/showcase/`) for `v0.2.3-alpha` with fresh 1600×900 showcase screenshots.

## Next Steps (for OpenCode Continuation)
1. **Manual visual QA on real compositor** (Wayland/X11 with Spotify or browser MPRIS + live PipeWire audio): tune `DepthFocus` Z-blur offsets, `PosterLockup` connector word coverage, `MetroPath` multi-row wrap elbow geometry, and `AlbumAura` brightness/contrast across bright vs dark album covers.
2. **Additional UI Polish Ideas**:
   - Interactive lyric-card PNG export (`16:9`, `1:1`, `9:16`) using `lyrics_stage::draw_lyrics`.
   - NetEase translation/romanization secondary lyric lines (`tv=1&rv=1` in `verselyr-core`).
   - Full Windows port (`verselyr-core::media::smtc` + WASAPI loopback + ANGLE/WGL GL proc loader + `gvsbuild` CI).
3. ~~**Sync Documentation Drift**: Update `README.md` / `CHANGELOG.md` / packaging descriptions to match the rebuilt 15-style lineup and new screenshots.~~ (Completed in `v0.2.3-alpha`)

---

## Build & Verification Commands
```bash
cargo test --locked --workspace
cargo build --release --locked -p verselyr-app
./packaging/appimage/build_appimage.sh v0.2.3-alpha
./packaging/appimage/smoke_test.sh dist/Verselyr-0.2.3-x86_64.AppImage x11
```
