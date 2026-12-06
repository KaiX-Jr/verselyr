/// Verci 2 (`verci.xyz`) + Needle (`@needlemacb` / `@needledesktop`) GTK4 CSS Design System.
///
/// Tokens:
/// - Pure black canvas (`#000000`) & elevated panels (`#0B0B0D`)
/// - Hairline inset rings (`rgba(255, 255, 255, 0.08)` / `0.18`)
/// - Coral-rose Verci accent (`#FB6E90`) + crisp white pills (`#FFFFFF` / `#18181B`)
/// - Ink hierarchy: `#FFFFFF` -> `#F4F4F5` -> `#A1A1AA` -> `#6B6B73`
pub const APP_CSS: &str = r#"
window.verselyr-root {
    background-color: #000000;
    color: #f4f4f5;
    font-family: "Instrument Sans", "Inter", "SF Pro Text", "Adwaita Sans", "Segoe UI", sans-serif;
}
window.verselyr-root .titlebar {
    background: #050507;
    color: #f4f4f5;
    border-bottom: 1px solid rgba(255, 255, 255, 0.06);
}
window.verselyr-root button:focus-visible,
window.verselyr-root switch:focus-visible,
window.verselyr-root scale:focus-visible slider {
    outline: 2px solid #fb6e90;
    outline-offset: 2px;
}

.topbar-veil {
    background-image: linear-gradient(
        to bottom,
        rgba(0, 0, 0, 0.62) 0%,
        rgba(0, 0, 0, 0.24) 52%,
        rgba(0, 0, 0, 0.0) 100%
    );
    opacity: 1;
    transition: opacity 260ms cubic-bezier(0.16, 1, 0.3, 1);
}
.topbar-veil.is-idle {
    opacity: 0;
}

.topbar-shell {
    padding: 16px 22px 10px;
    opacity: 1;
    transition: opacity 240ms cubic-bezier(0.16, 1, 0.3, 1);
}
.topbar-shell.is-idle {
    opacity: 0;
}

.reduce-motion .topbar-shell,
.reduce-motion .topbar-veil,
.reduce-motion .corner-badge,
.reduce-motion .verci-pill > button,
.reduce-motion .verci-pill > togglebutton,
.reduce-motion .corner-gear {
    transition: none;
}

.verci-pill {
    background-color: rgba(11, 11, 13, 0.72);
    border-radius: 9999px;
    box-shadow:
        inset 0 0 0 1px rgba(255, 255, 255, 0.14),
        0 14px 36px rgba(0, 0, 0, 0.55);
    padding: 4px;
}
.verci-pill > button,
.verci-pill > togglebutton {
    background: transparent;
    color: #d4d4d8;
    border: none;
    box-shadow: none;
    border-radius: 9999px;
    min-height: 30px;
    min-width: 30px;
    padding: 4px 13px;
    font-size: 13px;
    font-weight: 500;
    letter-spacing: -0.01em;
    transition: background-color 160ms ease, color 160ms ease;
}
.verci-pill > button:hover,
.verci-pill > togglebutton:hover {
    background-color: rgba(255, 255, 255, 0.09);
    color: #ffffff;
}
.verci-pill > togglebutton:checked,
.verci-pill > button.is-active {
    background-color: #ffffff;
    color: #18181b;
    font-weight: 600;
}
.verci-pill > button.icon-pill {
    padding: 4px 9px;
}

.picker-trigger {
    background-color: rgba(11, 11, 13, 0.72);
    border: none;
    border-radius: 9999px;
    box-shadow:
        inset 0 0 0 1px rgba(255, 255, 255, 0.14),
        0 14px 36px rgba(0, 0, 0, 0.55);
    padding: 4px 12px;
    min-height: 38px;
    color: #f4f4f5;
    transition: background-color 160ms ease;
}
.picker-trigger:hover,
.picker-trigger.is-open {
    background-color: rgba(24, 24, 29, 0.90);
    box-shadow:
        inset 0 0 0 1px rgba(255, 255, 255, 0.24),
        0 14px 36px rgba(0, 0, 0, 0.65);
}

.corner-badge {
    background-color: rgba(11, 11, 13, 0.62);
    border-radius: 9999px;
    box-shadow:
        inset 0 0 0 1px rgba(255, 255, 255, 0.12),
        0 10px 28px rgba(0, 0, 0, 0.48);
    padding: 4px 12px 4px 5px;
    min-height: 32px;
    opacity: 1;
    transition: opacity 240ms cubic-bezier(0.16, 1, 0.3, 1);
}
.corner-badge.is-idle {
    opacity: 0;
}
.corner-title {
    font-size: 12.5px;
    font-weight: 600;
    color: #f4f4f5;
}
.corner-artist {
    font-size: 11.5px;
    color: #a1a1aa;
}

.corner-gear {
    background-color: rgba(11, 11, 13, 0.68);
    color: #e4e4e7;
    border: none;
    border-radius: 9999px;
    min-width: 36px;
    min-height: 36px;
    padding: 0;
    box-shadow:
        inset 0 0 0 1px rgba(255, 255, 255, 0.15),
        0 10px 28px rgba(0, 0, 0, 0.52);
    opacity: 1;
    transition: opacity 240ms cubic-bezier(0.16, 1, 0.3, 1), background-color 160ms ease, color 160ms ease;
}
.corner-gear.is-idle {
    opacity: 0;
}
.corner-gear:hover {
    background-color: rgba(255, 255, 255, 0.16);
    color: #ffffff;
}

.verci-panel {
    background-color: rgba(11, 11, 13, 0.94);
    border-radius: 20px;
    box-shadow:
        inset 0 0 0 1px rgba(255, 255, 255, 0.12),
        0 24px 64px rgba(0, 0, 0, 0.78);
    padding: 18px;
}

.verci-eyebrow {
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.14em;
    color: #fb6e90;
}
.verci-heading {
    font-family: "Bricolage Grotesque", "Instrument Sans", "Inter", sans-serif;
    font-size: 18px;
    font-weight: 700;
    letter-spacing: -0.02em;
    color: #ffffff;
}
.verci-muted {
    font-size: 12.5px;
    color: #a1a1aa;
}
.verci-dim {
    font-size: 11.5px;
    color: #71717a;
}

.verci-btn {
    background-color: rgba(255, 255, 255, 0.08);
    color: #f4f4f5;
    border: none;
    border-radius: 9999px;
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.12);
    padding: 6px 14px;
    min-height: 30px;
    font-size: 12.5px;
    font-weight: 500;
}
.verci-btn:hover {
    background-color: rgba(255, 255, 255, 0.15);
    color: #ffffff;
}
.verci-btn.is-primary {
    background-color: #ffffff;
    color: #18181b;
    font-weight: 600;
    box-shadow: none;
}
.verci-btn.is-primary:hover {
    background-color: #f4f4f5;
}
.verci-btn.is-accent {
    background-color: #fb6e90;
    color: #2a0b14;
    font-weight: 600;
    box-shadow: none;
}

.option-row {
    background-color: rgba(255, 255, 255, 0.035);
    color: #e4e4e7;
    border: none;
    border-radius: 12px;
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.06);
    padding: 9px 12px;
}
.option-row:hover {
    background-color: rgba(255, 255, 255, 0.08);
    color: #ffffff;
}
.option-row.is-selected {
    background-color: rgba(251, 110, 144, 0.14);
    box-shadow: inset 0 0 0 1px rgba(251, 110, 144, 0.48);
    color: #ffffff;
}

.diag-card {
    background-color: rgba(255, 255, 255, 0.035);
    border-radius: 14px;
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.07);
    padding: 11px 13px;
}

.standby-date {
    font-family: "Inter Display", "SF Pro Display", "Adwaita Sans", "Inter", sans-serif;
    font-size: 15px;
    font-weight: 600;
    letter-spacing: 0.04em;
    margin-bottom: 2px;
    color: rgba(255, 255, 255, 0.78);
    text-shadow: 0 2px 14px rgba(0, 0, 0, 0.45);
}
.standby-clock {
    font-family: "Inter Display", "SF Pro Display", "Adwaita Sans", "Inter", sans-serif;
    font-size: 86px;
    font-weight: 700;
    letter-spacing: -0.02em;
    line-height: 0.94;
    font-feature-settings: "tnum" 1, "case" 1;
    color: #ffffff;
    text-shadow: 0 8px 32px rgba(0, 0, 0, 0.50);
}
.standby-clock-compact {
    font-family: "Inter Display", "SF Pro Display", "Adwaita Sans", "Inter", sans-serif;
    font-size: 56px;
    font-weight: 700;
    letter-spacing: -0.015em;
    line-height: 0.95;
    font-feature-settings: "tnum" 1, "case" 1;
    color: rgba(255, 255, 255, 0.92);
    text-shadow: 0 4px 20px rgba(0, 0, 0, 0.45);
}
.standby-glass {
    background-color: rgba(14, 14, 18, 0.56);
    border-radius: 20px;
    box-shadow:
        inset 0 0 0 1px rgba(255, 255, 255, 0.16),
        0 24px 60px rgba(0, 0, 0, 0.62);
    padding: 14px 18px;
    min-width: 300px;
}
.standby-title {
    font-size: 15px;
    font-weight: 600;
    color: #ffffff;
}
.standby-artist {
    font-size: 12.5px;
    color: rgba(244, 244, 245, 0.66);
}

.style-drawer {
    background-color: rgba(6, 6, 8, 0.92);
    border-top: 1px solid rgba(255, 255, 255, 0.08);
    padding: 14px 20px 18px;
}
.style-tile {
    background-color: rgba(255, 255, 255, 0.035);
    border: none;
    border-radius: 14px;
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.07);
    padding: 6px;
}
.style-tile:hover {
    background-color: rgba(255, 255, 255, 0.08);
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.18);
}
.style-tile.is-selected {
    background-color: rgba(255, 255, 255, 0.10);
    box-shadow: inset 0 0 0 1.5px #ffffff;
}
.style-tile.is-pinned {
    box-shadow: inset 0 0 0 1px rgba(251, 110, 144, 0.45);
}
.style-tile.is-selected.is-pinned {
    box-shadow: inset 0 0 0 1.5px #fb6e90;
}

.style-nav-arrow {
    background-color: rgba(11, 11, 13, 0.72);
    color: #ffffff;
    border: none;
    border-radius: 9999px;
    min-width: 38px;
    min-height: 38px;
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.16);
}
.style-nav-arrow:hover {
    background-color: rgba(255, 255, 255, 0.18);
}

.style-dot {
    min-width: 8px;
    min-height: 8px;
    padding: 4px;
    border-radius: 9999px;
    background: transparent;
    border: none;
}
.style-dot > box {
    min-width: 6px;
    min-height: 6px;
    border-radius: 9999px;
    background-color: rgba(255, 255, 255, 0.25);
}
.style-dot.is-selected > box {
    min-width: 18px;
    background-color: #fb6e90;
}

.toast-pill {
    background-color: rgba(11, 11, 13, 0.90);
    color: #f4f4f5;
    border-radius: 9999px;
    box-shadow:
        inset 0 0 0 1px rgba(255, 255, 255, 0.16),
        0 14px 36px rgba(0, 0, 0, 0.58);
    padding: 8px 16px;
    font-size: 12.5px;
    font-weight: 500;
}

.transcript-sheet {
    background-color: rgba(11, 11, 13, 0.78);
    border-radius: 22px;
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.08);
    padding: 18px 22px;
}
.transcript-row {
    background: transparent;
    border: none;
    border-radius: 12px;
    padding: 10px 14px;
}
.transcript-row:hover {
    background-color: rgba(255, 255, 255, 0.055);
}
.transcript-row.is-active {
    background-color: rgba(251, 110, 144, 0.12);
    box-shadow: inset 0 0 0 1px rgba(251, 110, 144, 0.28);
}

switch {
    background-color: rgba(255, 255, 255, 0.14);
    border-radius: 9999px;
    min-width: 40px;
    min-height: 22px;
}
switch:checked {
    background-color: #fb6e90;
}
switch slider {
    background-color: #ffffff;
    border-radius: 9999px;
    min-width: 18px;
    min-height: 18px;
    margin: 2px;
}

scale trough {
    background-color: rgba(255, 255, 255, 0.14);
    border-radius: 9999px;
    min-height: 5px;
}
scale highlight {
    background-color: #fb6e90;
    border-radius: 9999px;
}
scale slider {
    background-color: #ffffff;
    border-radius: 9999px;
    min-width: 16px;
    min-height: 16px;
    box-shadow: 0 2px 8px rgba(0, 0, 0, 0.45);
}
"#;
