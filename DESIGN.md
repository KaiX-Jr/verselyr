# Verselyr Design System (`DESIGN.md`)

Inspired by [Spotify DESIGN.md](https://github.com/VoltAgent/awesome-design-md) ("content-first darkness") and [Linear DESIGN.md](https://github.com/VoltAgent/awesome-design-md) (achromatic charcoal craft tokens, hairline hierarchy, restrained weights), verified against **unslop**.

## 1. Visual Philosophy
- **Content-first darkness:** Chrome recedes into neutral charcoal surfaces so album artwork and synchronized lyric typography carry 100% of the color and emotional energy.
- **No decorative slop:** No background hue washes on chrome, no neon glows or box-shadow halos, no gradient text, no emoji status badges, and no arbitrary pixel offsets.

## 2. Charcoal Neutral Ramp & Color Tokens
| Role | Hex / RGBA | Usage |
| --- | --- | --- |
| Deepest surface | `#090a0d` | Styles drawer bar, sunken keycaps |
| Page canvas | `#0e1014` | Root window background underneath active scene |
| Card surface | `#14161c` | Toolbar capsules, popovers, style cards, transcript sheet |
| Raised surface | `#1c1f27` | Hover states, active menu rows, secondary controls |
| Raised hover | `#242832` | Interactive hover/active control fill |
| Hairline border | `rgba(245, 246, 248, 0.08)` | 1px card, toolbar, popover, and sheet dividers |
| Focus / active border | `rgba(245, 246, 248, 0.36)` | Active card outline and keyboard focus indicators |
| Primary ink | `#f5f6f8` | Headlines, active labels, primary CTA fill (`#090a0d` text) |
| Secondary ink | `#a3a8b6` | Descriptions, inactive toolbar labels, artist names |
| Muted ink | `#767c8c` | Telemetry metadata, timestamps (`tnum=1`), captions |

Semantic accent comes dynamically from the active album artwork (`LyricPalette::highlight`) and appears only in the lyric stage, active transcript word marker, and the corner telemetry dot.

## 3. Typography & Script Support
- **Interface & Display:** `Inter Display` / `Inter` / `Adwaita Sans` with CJK & Arabic fallback (`Noto Sans CJK JP`, `Noto Sans CJK KR`, `Noto Sans CJK SC`, `Noto Sans Arabic`).
- **Editorial Serif:** `Noto Serif` (`Serif` lyric font preset).
- **Telemetry & Timecodes:** `JetBrains Mono` with OpenType `tnum=1` tabular figures enabled.
- **Weights:** `400` body/descriptions, `500` navigation/buttons/headers, `600` max on large display lyrics.
- **Tracking:** `0` below `36pt`; `-0.015em` to `-0.028em` reserved for display headings and large stage lyrics.

## 4. Spacing, Radii & Controls
- **Grid:** Strict `4px` spacing rhythm (`4`, `8`, `12`, `16`, `24`, `32`).
- **Nested Radii:**
  - Toolbar capsule `10px` -> inner button `6px` (`4px` padding).
  - Style card `12px` -> inner thumbnail `8px` (`4px` padding).
  - Popovers `14px` -> option rows `8px`.
  - Transcript sheet `16px` -> highlight marker `8px`.
  - Keycaps `4px`, pill indicators `2px`.
- **Accessibility:** Visible `:focus-visible` outlines (`2px solid rgba(245, 246, 248, 0.45)`, `2px` offset) and accessible labels on all icon controls.

