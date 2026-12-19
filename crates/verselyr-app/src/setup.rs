use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use gtk4::prelude::*;
use gtk4::{
    Align, Box as GtkBox, Button, FlowBox, GLArea, Label, Orientation, ScrolledWindow,
    SelectionMode, Switch,
};

use crate::picker::AppState;
use crate::styles::LyricStyle;

/// Supported Linux package-manager families for first-run dependency instructions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DistroFamily {
    Debian,
    Fedora,
    Arch,
    OpenSuse,
}

impl DistroFamily {
    pub const ALL: [Self; 4] = [Self::Debian, Self::Fedora, Self::Arch, Self::OpenSuse];

    pub fn label(self) -> &'static str {
        match self {
            Self::Debian => "Ubuntu / Debian",
            Self::Fedora => "Fedora / RPM",
            Self::Arch => "Arch / CachyOS",
            Self::OpenSuse => "openSUSE",
        }
    }

    pub fn install_command(self) -> &'static str {
        match self {
            Self::Debian => {
                "sudo apt update && sudo apt install -y libgtk-4-1 libepoxy0 libgl1 libegl1 pipewire-pulse pulseaudio-utils"
            }
            Self::Fedora => {
                "sudo dnf install -y gtk4 libepoxy mesa-libGL mesa-libEGL pipewire-utils"
            }
            Self::Arch => {
                "sudo pacman -S --needed gtk4 libepoxy libglvnd pango cairo glib2 graphene pipewire-pulse"
            }
            Self::OpenSuse => {
                "sudo zypper install -y libgtk-4-1 libepoxy0 Mesa-libGL1 Mesa-libEGL1 pipewire-pulseaudio"
            }
        }
    }

    pub fn fonts_command(self) -> &'static str {
        match self {
            Self::Debian => "sudo apt install -y fonts-inter fonts-noto-core",
            Self::Fedora => "sudo dnf install -y rsms-inter-fonts google-noto-sans-fonts",
            Self::Arch => "sudo pacman -S --needed inter-font noto-fonts",
            Self::OpenSuse => "sudo zypper install -y inter-fonts noto-sans-fonts",
        }
    }

    pub fn detect_from_os_release(raw: &str) -> Self {
        let lower = raw.to_ascii_lowercase();
        if lower.contains("arch") || lower.contains("cachyos") || lower.contains("manjaro") || lower.contains("endeavour") {
            Self::Arch
        } else if lower.contains("fedora") || lower.contains("rhel") || lower.contains("nobara") || lower.contains("bazzite") {
            Self::Fedora
        } else if lower.contains("suse") || lower.contains("tumbleweed") || lower.contains("leap") {
            Self::OpenSuse
        } else {
            Self::Debian
        }
    }

    pub fn detect() -> Self {
        std::fs::read_to_string("/etc/os-release")
            .map(|raw| Self::detect_from_os_release(&raw))
            .unwrap_or(Self::Debian)
    }
}

/// Verification status for an individual desktop dependency check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckStatus {
    Pass,
    Warn,
    Fail,
}

impl CheckStatus {
    pub fn symbol(self) -> &'static str {
        match self {
            Self::Pass => "✓",
            Self::Warn => "!",
            Self::Fail => "✕",
        }
    }

    pub fn css_class(self) -> &'static str {
        match self {
            Self::Pass => "setup-icon-ok",
            Self::Warn => "setup-icon-warn",
            Self::Fail => "setup-icon-fail",
        }
    }
}

/// Result of checking a single runtime dependency.
#[derive(Debug, Clone)]
pub struct DepCheck {
    pub name: &'static str,
    pub required: bool,
    pub status: CheckStatus,
    pub detail: String,
    pub help: &'static str,
}

/// Complete environment diagnostic report produced by [`probe_system`].
#[derive(Debug, Clone)]
pub struct SetupReport {
    pub checks: Vec<DepCheck>,
    pub detected_distro: DistroFamily,
}

impl SetupReport {
    pub fn all_required_ok(&self) -> bool {
        self.checks
            .iter()
            .filter(|c| c.required)
            .all(|c| c.status != CheckStatus::Fail)
    }

    pub fn any_issues(&self) -> bool {
        self.checks.iter().any(|c| c.status != CheckStatus::Pass)
    }
}

#[cfg(not(target_os = "windows"))]
pub fn find_binary_in_path(bin: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(bin);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

#[cfg(not(target_os = "windows"))]
fn find_shared_library(names: &[&str]) -> bool {
    if let Some(ld_paths) = std::env::var_os("LD_LIBRARY_PATH") {
        for dir in std::env::split_paths(&ld_paths) {
            if names.iter().any(|name| dir.join(name).exists()) {
                return true;
            }
        }
    }
    let dirs = [
        "/usr/lib",
        "/usr/lib64",
        "/lib",
        "/lib64",
        "/usr/lib/x86_64-linux-gnu",
        "/usr/lib/aarch64-linux-gnu",
        "/run/opengl-driver/lib",
        "/usr/local/lib",
    ];
    dirs.iter()
        .any(|dir| names.iter().any(|name| std::path::Path::new(dir).join(name).exists()))
}

#[cfg(not(target_os = "windows"))]
fn audio_socket_active() -> bool {
    let Some(runtime) = std::env::var_os("XDG_RUNTIME_DIR") else {
        return false;
    };
    let base = PathBuf::from(runtime);
    base.join("pipewire-0").exists() || base.join("pulse/native").exists()
}

#[cfg(not(target_os = "windows"))]
fn has_session_bus(live_players: usize) -> bool {
    if live_players > 0 || std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_some() {
        return true;
    }
    std::env::var_os("XDG_RUNTIME_DIR")
        .is_some_and(|dir| PathBuf::from(dir).join("bus").exists())
}

#[cfg(not(target_os = "windows"))]
fn detected_display_server() -> &'static str {
    let backend = std::env::var("GDK_BACKEND").unwrap_or_default();
    if backend.eq_ignore_ascii_case("x11") {
        "X11"
    } else if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        "Wayland"
    } else if std::env::var_os("DISPLAY").is_some() {
        "X11"
    } else {
        "Linux Desktop"
    }
}

#[cfg(target_os = "windows")]
fn find_windows_dll(names: &[&str]) -> bool {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            dirs.push(parent.to_path_buf());
        }
    }
    if let Some(path_var) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&path_var));
    }
    if let Some(sys_root) = std::env::var_os("SystemRoot") {
        dirs.push(PathBuf::from(sys_root).join("System32"));
    }
    dirs.iter()
        .any(|dir| names.iter().any(|name| dir.join(name).is_file()))
}

#[cfg(target_os = "windows")]
pub fn probe_system(
    gl_error: Option<&str>,
    pango_ctx: Option<&gtk4::pango::Context>,
    live_players: usize,
) -> SetupReport {
    let gtk_maj = gtk4::major_version();
    let gtk_min = gtk4::minor_version();
    let gtk_mic = gtk4::micro_version();
    let gtk_ok = (gtk_maj, gtk_min) >= (4, 14);
    let gtk_check = DepCheck {
        name: "GTK 4 Display Toolkit (>= 4.14)",
        required: true,
        status: if gtk_ok { CheckStatus::Pass } else { CheckStatus::Fail },
        detail: format!("Detected GTK {gtk_maj}.{gtk_min}.{gtk_mic}"),
        help: "Powers the borderless desktop stage, drawers, and floating controls.",
    };

    let has_epoxy = find_windows_dll(&["libepoxy-0.dll", "epoxy-0.dll"]);
    let has_gl = find_windows_dll(&["opengl32.dll"]);
    let (gl_status, gl_detail) = match gl_error {
        Some(err) => (CheckStatus::Fail, format!("OpenGL initialization error: {err}")),
        None if has_gl && has_epoxy => (
            CheckStatus::Pass,
            "OpenGL 3.3 Core / WGL & libepoxy verified".to_string(),
        ),
        None if has_gl => (
            CheckStatus::Pass,
            "OpenGL 3.3 Core / WGL (opengl32.dll) verified".to_string(),
        ),
        None => (
            CheckStatus::Warn,
            "OpenGL runtime active (DLL path check inconclusive)".to_string(),
        ),
    };
    let gl_check = DepCheck {
        name: "OpenGL 3.3 Core & WGL",
        required: true,
        status: gl_status,
        detail: gl_detail,
        help: "Drives Screen-Edge Aura, Radial Streaks, Album Aura, and Kinetic Word Bloom shaders.",
    };

    let pango_ver = gtk4::pango::version_string();
    let matched_fonts = pango_ctx
        .map(|ctx| {
            let names: Vec<String> = ctx
                .list_families()
                .iter()
                .map(|f| f.name().to_ascii_lowercase())
                .collect();
            ["inter", "segoe ui", "space grotesk", "fraunces", "noto sans", "adwaita"]
                .iter()
                .filter(|needle| names.iter().any(|f| f.contains(**needle)))
                .count()
        })
        .unwrap_or(0);
    let typo_check = DepCheck {
        name: "Pango · Cairo · GLib 2 · Graphene + Fonts",
        required: true,
        status: if matched_fonts >= 1 {
            CheckStatus::Pass
        } else {
            CheckStatus::Warn
        },
        detail: format!("Pango {pango_ver} active · {matched_fonts}/6 recommended font families found"),
        help: "Renders kinetic typography and smooth lock-screen clocks cleanly.",
    };

    let audio_check = DepCheck {
        name: "Desktop Audio Loopback (WASAPI)",
        required: false,
        status: CheckStatus::Pass,
        detail: "Windows Core Audio (WASAPI) loopback built in — no extra tools required".to_string(),
        help: "Fuels Wave Baseline, Echo Trail, Audio Equalizer, and beat bloom without mic access.",
    };

    let smtc_check = DepCheck {
        name: "Windows Media Sync (SMTC)",
        required: false,
        status: CheckStatus::Pass,
        detail: if live_players > 0 {
            format!("Windows Desktop · SMTC active ({live_players} media session(s) detected)")
        } else {
            "Windows Desktop · SMTC ready (start Spotify, Apple Music, Edge, or Chrome anytime)".to_string()
        },
        help: "Follows active songs automatically, or enable Demo mode below to explore offline.",
    };

    SetupReport {
        checks: vec![gtk_check, gl_check, typo_check, audio_check, smtc_check],
        detected_distro: DistroFamily::detect(),
    }
}

/// Probes GTK, OpenGL/libepoxy, typography/font families, `parec` loopback, and D-Bus MPRIS2 availability.
#[cfg(not(target_os = "windows"))]
pub fn probe_system(
    gl_error: Option<&str>,
    pango_ctx: Option<&gtk4::pango::Context>,
    live_players: usize,
) -> SetupReport {
    let gtk_maj = gtk4::major_version();
    let gtk_min = gtk4::minor_version();
    let gtk_mic = gtk4::micro_version();
    let gtk_ok = (gtk_maj, gtk_min) >= (4, 14);
    let gtk_check = DepCheck {
        name: "GTK 4 Display Toolkit (>= 4.14)",
        required: true,
        status: if gtk_ok { CheckStatus::Pass } else { CheckStatus::Fail },
        detail: format!("Detected GTK {gtk_maj}.{gtk_min}.{gtk_mic}"),
        help: "Powers the borderless desktop stage, drawers, and floating controls.",
    };

    let has_epoxy = find_shared_library(&["libepoxy.so.0", "libepoxy.so"]);
    let has_gl = find_shared_library(&["libGL.so.1", "libEGL.so.1", "libGLX.so.0"]);
    let (gl_status, gl_detail) = match gl_error {
        Some(err) => (CheckStatus::Fail, format!("OpenGL initialization error: {err}")),
        None if has_epoxy && has_gl => (
            CheckStatus::Pass,
            "OpenGL 3.3 Core / EGL & libepoxy verified".to_string(),
        ),
        None => (
            CheckStatus::Warn,
            "OpenGL runtime active (standard libGL/libepoxy path check inconclusive)".to_string(),
        ),
    };
    let gl_check = DepCheck {
        name: "OpenGL 3.3 Core & libepoxy",
        required: true,
        status: gl_status,
        detail: gl_detail,
        help: "Drives Screen-Edge Aura, Radial Streaks, Album Aura, and Kinetic Word Bloom shaders.",
    };

    let pango_ver = gtk4::pango::version_string();
    let matched_fonts = pango_ctx
        .map(|ctx| {
            let names: Vec<String> = ctx
                .list_families()
                .iter()
                .map(|f| f.name().to_ascii_lowercase())
                .collect();
            ["inter", "adwaita", "sf pro", "space grotesk", "fraunces", "noto sans"]
                .iter()
                .filter(|needle| names.iter().any(|f| f.contains(**needle)))
                .count()
        })
        .unwrap_or(0);
    let typo_check = DepCheck {
        name: "Pango · Cairo · GLib 2 · Graphene + Fonts",
        required: true,
        status: if matched_fonts >= 2 {
            CheckStatus::Pass
        } else {
            CheckStatus::Warn
        },
        detail: format!("Pango {pango_ver} active · {matched_fonts}/6 recommended font families found"),
        help: "Renders kinetic typography and smooth lock-screen clocks cleanly.",
    };

    let has_parec = find_binary_in_path("parec").is_some();
    let has_socket = audio_socket_active();
    let (audio_status, audio_detail) = match (has_parec, has_socket) {
        (true, true) => (
            CheckStatus::Pass,
            "parec & PipeWire/PulseAudio monitor ready".to_string(),
        ),
        (true, false) => (
            CheckStatus::Warn,
            "parec installed, but PipeWire/Pulse user socket is inactive".to_string(),
        ),
        (false, _) => (
            CheckStatus::Warn,
            "Optional: parec not found — install pipewire-pulse or pulseaudio-utils".to_string(),
        ),
    };
    let audio_check = DepCheck {
        name: "Desktop Audio Loopback (parec)",
        required: false,
        status: audio_status,
        detail: audio_detail,
        help: "Optional: fuels Wave Baseline, Echo Trail, Audio Equalizer, and beat bloom without mic access.",
    };

    let display_srv = detected_display_server();
    let dbus_ok = has_session_bus(live_players);
    let mpris_check = DepCheck {
        name: "Session Bus & MPRIS2 Player Sync",
        required: false,
        status: if dbus_ok { CheckStatus::Pass } else { CheckStatus::Warn },
        detail: if live_players > 0 {
            format!("{display_srv} · D-Bus active ({live_players} player(s) detected)")
        } else if dbus_ok {
            format!("{display_srv} · D-Bus active (start Spotify, YouTube Music, or VLC anytime)")
        } else {
            format!("{display_srv} · D-Bus session bus not detected (optional offline preview ready)")
        },
        help: "Follows active songs automatically, or enable Demo mode below to explore offline.",
    };

    SetupReport {
        checks: vec![gtk_check, gl_check, typo_check, audio_check, mpris_check],
        detected_distro: DistroFamily::detect(),
    }
}

/// Handles to the first-run dependency check & onboarding overlay.
pub struct SetupOverlayHandle {
    pub root: GtkBox,
    pub refresh: Rc<dyn Fn()>,
}

/// Builds the full-window first-run setup overlay with live system checks,
/// distro-specific install guides, quick-start style selection, and a Persist/Continue gate.
pub fn create_setup_overlay(
    state: Arc<Mutex<AppState>>,
    bg_area: &GLArea,
    on_complete: impl Fn() + 'static,
) -> SetupOverlayHandle {
    let root = GtkBox::new(Orientation::Vertical, 0);
    root.add_css_class("setup-backdrop");
    root.set_hexpand(true);
    root.set_vexpand(true);
    root.set_valign(Align::Fill);
    root.set_halign(Align::Fill);
    root.set_visible(false);

    let center_wrap = GtkBox::new(Orientation::Vertical, 0);
    center_wrap.set_halign(Align::Center);
    center_wrap.set_valign(Align::Center);
    center_wrap.set_hexpand(true);
    center_wrap.set_vexpand(true);
    center_wrap.set_margin_top(16);
    center_wrap.set_margin_bottom(16);
    center_wrap.set_margin_start(20);
    center_wrap.set_margin_end(20);

    let card = GtkBox::new(Orientation::Vertical, 14);
    card.add_css_class("setup-card");
    card.set_size_request(860, -1);

    let eyebrow = Label::new(Some("FIRST-TIME SETUP · VERSELYR v0.2.5-alpha"));
    eyebrow.add_css_class("verci-eyebrow");
    eyebrow.set_xalign(0.0);

    let title = Label::new(Some("Welcome to Verselyr"));
    title.add_css_class("setup-title");
    title.set_xalign(0.0);

    let subtitle = Label::new(Some(
        "Before starting the stage, Verselyr checks your desktop graphics, fonts, audio loopback, and player sync.",
    ));
    subtitle.add_css_class("verci-muted");
    subtitle.set_xalign(0.0);
    subtitle.set_wrap(true);

    let summary_row = GtkBox::new(Orientation::Horizontal, 10);
    let summary_badge = Label::new(Some("Checking environment…"));
    summary_badge.add_css_class("setup-badge-ok");
    summary_row.append(&summary_badge);

    card.append(&eyebrow);
    card.append(&title);
    card.append(&subtitle);
    card.append(&summary_row);

    let body_scroller = ScrolledWindow::new();
    body_scroller.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    body_scroller.set_propagate_natural_height(true);
    body_scroller.set_max_content_height(460);
    body_scroller.set_vexpand(true);

    let columns = GtkBox::new(Orientation::Horizontal, 16);
    columns.set_homogeneous(false);
    body_scroller.set_child(Some(&columns));
    card.append(&body_scroller);

    // Left column: Live Dependency Checks
    let checks_col = GtkBox::new(Orientation::Vertical, 8);
    checks_col.set_hexpand(true);
    let checks_hdr = Label::new(Some("SYSTEM DEPENDENCY CHECK"));
    checks_hdr.add_css_class("verci-eyebrow");
    checks_hdr.set_xalign(0.0);
    checks_col.append(&checks_hdr);
    let checks_box = GtkBox::new(Orientation::Vertical, 7);
    checks_col.append(&checks_box);
    columns.append(&checks_col);

    // Right column: Distro Install Steps + Quick Start
    let right_col = GtkBox::new(Orientation::Vertical, 10);
    right_col.set_size_request(370, -1);
    columns.append(&right_col);

    let guide_btn = Button::with_label("Hide install guide");
    guide_btn.add_css_class("verci-btn");

    let guide_box = GtkBox::new(Orientation::Vertical, 8);
    guide_box.add_css_class("diag-card");
    let guide_hdr = Label::new(Some(if cfg!(target_os = "windows") {
        "OPTIONAL WINDOWS FONTS & RUNTIME"
    } else {
        "INSTALL MISSING DEPENDENCIES"
    }));
    guide_hdr.add_css_class("verci-eyebrow");
    guide_hdr.set_xalign(0.0);
    guide_box.append(&guide_hdr);

    let distro_tabs = FlowBox::new();
    distro_tabs.add_css_class("setup-flow");
    distro_tabs.set_selection_mode(SelectionMode::None);
    distro_tabs.set_max_children_per_line(2);
    distro_tabs.set_column_spacing(6);
    distro_tabs.set_row_spacing(6);
    distro_tabs.set_homogeneous(true);
    let selected_distro = Rc::new(std::cell::Cell::new(DistroFamily::detect()));
    let mut tab_btns = Vec::new();
    for d in DistroFamily::ALL {
        let btn = Button::with_label(d.label());
        btn.add_css_class("verci-btn");
        if d == selected_distro.get() {
            btn.add_css_class("is-accent");
        }
        distro_tabs.insert(&btn, -1);
        tab_btns.push((d, btn));
    }
    if !cfg!(target_os = "windows") {
        guide_box.append(&distro_tabs);
    }

    let steps_lbl = Label::new(Some(if cfg!(target_os = "windows") {
        "Windows includes WASAPI loopback audio and SMTC media sync out of the box. Optionally install the Inter font from Google Fonts for editorial lyric styles, then click Re-check."
    } else {
        "1. Open your terminal and run the command below.\n2. (Optional fonts) Run the font line for crisp editorial styles.\n3. Return here and click Re-check Dependencies."
    }));
    steps_lbl.add_css_class("verci-muted");
    steps_lbl.set_xalign(0.0);
    steps_lbl.set_wrap(true);
    guide_box.append(&steps_lbl);

    let cmd_lbl = Label::new(Some(if cfg!(target_os = "windows") {
        "https://fonts.google.com/specimen/Inter"
    } else {
        selected_distro.get().install_command()
    }));
    cmd_lbl.add_css_class("setup-code");
    cmd_lbl.set_xalign(0.0);
    cmd_lbl.set_wrap(true);
    cmd_lbl.set_selectable(true);
    guide_box.append(&cmd_lbl);

    let font_cmd_lbl = Label::new(Some(selected_distro.get().fonts_command()));
    font_cmd_lbl.add_css_class("setup-code");
    font_cmd_lbl.set_xalign(0.0);
    font_cmd_lbl.set_wrap(true);
    font_cmd_lbl.set_selectable(true);
    if !cfg!(target_os = "windows") {
        guide_box.append(&font_cmd_lbl);
    }

    let copy_row = GtkBox::new(Orientation::Horizontal, 8);
    let copy_btn = Button::with_label(if cfg!(target_os = "windows") {
        "Copy Font Link"
    } else {
        "Copy Install Command"
    });
    copy_btn.add_css_class("verci-btn");
    let copy_fonts_btn = Button::with_label("Copy Font Command");
    copy_fonts_btn.add_css_class("verci-btn");
    let copy_status = Label::new(Some(""));
    copy_status.add_css_class("verci-dim");
    copy_row.append(&copy_btn);
    if !cfg!(target_os = "windows") {
        copy_row.append(&copy_fonts_btn);
    }
    copy_row.append(&copy_status);
    guide_box.append(&copy_row);

    right_col.append(&guide_box);

    // Quick Onboarding Vibe Choices
    let vibe_card = GtkBox::new(Orientation::Vertical, 8);
    vibe_card.add_css_class("diag-card");
    let vibe_hdr = Label::new(Some("QUICK START OPTIONS"));
    vibe_hdr.add_css_class("verci-eyebrow");
    vibe_hdr.set_xalign(0.0);
    vibe_card.append(&vibe_hdr);

    let style_row = FlowBox::new();
    style_row.add_css_class("setup-flow");
    style_row.set_selection_mode(SelectionMode::None);
    style_row.set_max_children_per_line(3);
    style_row.set_column_spacing(6);
    style_row.set_row_spacing(6);
    style_row.set_homogeneous(false);
    let cur_style = state.lock().unwrap().style;
    let starter_styles = [
        LyricStyle::DepthFocus,
        LyricStyle::PosterLockup,
        LyricStyle::SplitBoard,
        LyricStyle::WaveBaseline,
        LyricStyle::PianoRoll,
    ];
    let mut style_btns = Vec::new();
    for s in starter_styles {
        let b = Button::with_label(s.name());
        b.add_css_class("verci-btn");
        if s == cur_style {
            b.add_css_class("is-accent");
        }
        style_row.insert(&b, -1);
        style_btns.push((s, b));
    }
    for &(s, ref btn) in &style_btns {
        let st = Arc::clone(&state);
        let all = style_btns.clone();
        btn.connect_clicked(move |_| {
            {
                let mut g = st.lock().unwrap();
                g.style = s;
                g.save_preferences();
            }
            for (rs, rb) in &all {
                if *rs == s {
                    rb.add_css_class("is-accent");
                } else {
                    rb.remove_css_class("is-accent");
                }
            }
        });
    }
    vibe_card.append(&style_row);

    let demo_row = GtkBox::new(Orientation::Horizontal, 10);
    let demo_lbl = Label::new(Some("Preview with built-in demo song (Midnight Signals)"));
    demo_lbl.set_xalign(0.0);
    demo_lbl.set_hexpand(true);
    let demo_sw = Switch::new();
    demo_sw.set_active({
        let g = state.lock().unwrap();
        g.demo_mode || g.players.is_empty()
    });
    demo_row.append(&demo_lbl);
    demo_row.append(&demo_sw);
    vibe_card.append(&demo_row);
    right_col.append(&vibe_card);

    // Pinned Bottom Footer Actions (never scrolled off screen)
    let actions = GtkBox::new(Orientation::Horizontal, 8);
    actions.add_css_class("setup-footer");
    let recheck_btn = Button::with_label("Re-check");
    recheck_btn.add_css_class("verci-btn");
    let spacer = GtkBox::new(Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    let continue_btn = Button::with_label("Continue to Verselyr →");
    continue_btn.add_css_class("verci-btn");
    continue_btn.add_css_class("is-primary");
    actions.append(&recheck_btn);
    actions.append(&guide_btn);
    actions.append(&spacer);
    actions.append(&continue_btn);
    card.append(&actions);

    center_wrap.append(&card);
    root.append(&center_wrap);

    // Distro tab wiring
    for (d, btn) in &tab_btns {
        let d = *d;
        let sel = Rc::clone(&selected_distro);
        let all = tab_btns.clone();
        let cl = cmd_lbl.clone();
        let fl = font_cmd_lbl.clone();
        let st_lbl = copy_status.clone();
        btn.connect_clicked(move |_| {
            sel.set(d);
            cl.set_label(d.install_command());
            fl.set_label(d.fonts_command());
            st_lbl.set_label("");
            for (rd, rb) in &all {
                if *rd == d {
                    rb.add_css_class("is-accent");
                } else {
                    rb.remove_css_class("is-accent");
                }
            }
        });
    }

    wire_copy_button(&copy_btn, &selected_distro, &root, &copy_status, |d| {
        if cfg!(target_os = "windows") {
            ("https://fonts.google.com/specimen/Inter", "Copied font link ✓")
        } else {
            (d.install_command(), "Copied install command ✓")
        }
    });
    wire_copy_button(&copy_fonts_btn, &selected_distro, &root, &copy_status, |d| {
        (d.fonts_command(), "Copied font command ✓")
    });

    {
        let gb = guide_box.clone();
        guide_btn.connect_clicked(move |btn| {
            let show = !gb.is_visible();
            gb.set_visible(show);
            btn.set_label(if show { "Hide install guide" } else { "Show install guide" });
        });
    }

    let refresh: Rc<dyn Fn()> = {
        let st = Arc::clone(&state);
        let bg = bg_area.clone();
        let c_box = checks_box.clone();
        let s_badge = summary_badge.clone();
        let g_box = guide_box.clone();
        let g_btn = guide_btn.clone();
        let cont = continue_btn.clone();
        let d_sw = demo_sw.clone();
        let s_btns = style_btns.clone();
        let sc = body_scroller.clone();
        Rc::new(move || {
            sc.vadjustment().set_value(0.0);
            cont.grab_focus();
            while let Some(child) = c_box.first_child() {
                c_box.remove(&child);
            }
            let (players_len, cur_style, want_demo) = {
                let g = st.lock().unwrap();
                (g.players.len(), g.style, g.demo_mode || g.players.is_empty())
            };
            if d_sw.is_active() != want_demo {
                d_sw.set_active(want_demo);
            }
            for (rs, rb) in &s_btns {
                if *rs == cur_style {
                    rb.add_css_class("is-accent");
                } else {
                    rb.remove_css_class("is-accent");
                }
            }
            let err_str = bg.error().map(|e| e.to_string());
            let pango_ctx = bg.pango_context();
            let report = probe_system(err_str.as_deref(), Some(&pango_ctx), players_len);

            for cls in ["setup-badge-ok", "setup-badge-warn", "setup-badge-fail"] {
                s_badge.remove_css_class(cls);
            }
            let platform_lbl = if cfg!(target_os = "windows") {
                "Windows"
            } else {
                report.detected_distro.label()
            };
            if !report.all_required_ok() {
                s_badge.add_css_class("setup-badge-fail");
                s_badge.set_label(&format!(
                    "✕ Missing required runtime packages · {platform_lbl}"
                ));
                cont.set_label("Continue anyway (Limited) →");
                g_box.set_visible(true);
                g_btn.set_label("Hide install guide");
            } else if report.any_issues() {
                s_badge.add_css_class("setup-badge-warn");
                s_badge.set_label(&format!(
                    "! Core ready · Optional audio/font packages recommended · {platform_lbl}"
                ));
                cont.set_label("Continue to Verselyr →");
                g_box.set_visible(true);
                g_btn.set_label("Hide install guide");
            } else {
                s_badge.add_css_class("setup-badge-ok");
                s_badge.set_label(&format!(
                    "✓ All system dependencies verified · {platform_lbl}"
                ));
                cont.set_label("Continue to Verselyr →");
                g_box.set_visible(false);
                g_btn.set_label("Show install guide");
            }

            for dep in &report.checks {
                let row = GtkBox::new(Orientation::Horizontal, 10);
                row.add_css_class("setup-dep-row");

                let icon = Label::new(Some(dep.status.symbol()));
                icon.add_css_class(dep.status.css_class());
                icon.set_valign(Align::Start);

                let text_col = GtkBox::new(Orientation::Vertical, 1);
                text_col.set_hexpand(true);
                let top = Label::new(Some(dep.name));
                top.set_xalign(0.0);
                top.add_css_class("corner-title");
                let det = Label::new(Some(&dep.detail));
                det.set_xalign(0.0);
                det.set_wrap(true);
                det.add_css_class("setup-dep-detail");
                let hlp = Label::new(Some(dep.help));
                hlp.set_xalign(0.0);
                hlp.set_wrap(true);
                hlp.add_css_class("verci-dim");

                text_col.append(&top);
                text_col.append(&det);
                text_col.append(&hlp);

                row.append(&icon);
                row.append(&text_col);
                c_box.append(&row);
            }
        })
    };

    {
        let r = Rc::clone(&refresh);
        recheck_btn.connect_clicked(move |_| r());
    }

    let on_complete = Rc::new(on_complete);
    {
        let st = Arc::clone(&state);
        let r_c = root.clone();
        let d_sw = demo_sw.clone();
        let done = Rc::clone(&on_complete);
        continue_btn.connect_clicked(move |_| {
            {
                let mut g = st.lock().unwrap();
                g.setup_completed = true;
                g.demo_mode = d_sw.is_active();
                g.save_preferences();
            }
            r_c.set_visible(false);
            done();
        });
    }

    refresh();

    SetupOverlayHandle { root, refresh }
}

fn wire_copy_button(
    btn: &Button,
    selected_distro: &Rc<std::cell::Cell<DistroFamily>>,
    root: &GtkBox,
    status_lbl: &Label,
    command_fn: fn(DistroFamily) -> (&'static str, &'static str),
) {
    let sel = Rc::clone(selected_distro);
    let root_c = root.clone();
    let st_lbl = status_lbl.clone();
    btn.connect_clicked(move |_| {
        let (cmd, status) = command_fn(sel.get());
        let disp = WidgetExt::display(&root_c);
        disp.clipboard().set_text(cmd);
        st_lbl.set_label(status);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_distro_families_from_os_release() {
        assert_eq!(
            DistroFamily::detect_from_os_release("NAME=\"CachyOS Linux\"\nID=cachyos\nID_LIKE=arch"),
            DistroFamily::Arch
        );
        assert_eq!(
            DistroFamily::detect_from_os_release("ID=ubuntu\nID_LIKE=debian"),
            DistroFamily::Debian
        );
        assert_eq!(
            DistroFamily::detect_from_os_release("NAME=Fedora\nID=fedora"),
            DistroFamily::Fedora
        );
        assert_eq!(
            DistroFamily::detect_from_os_release("NAME=\"openSUSE Tumbleweed\"\nID=\"opensuse-tumbleweed\""),
            DistroFamily::OpenSuse
        );
    }

    #[test]
    fn probe_reports_required_failure_when_gl_errors() {
        let rep = probe_system(Some("No GL 3.3 context"), None, 0);
        assert!(!rep.all_required_ok());
        assert!(rep.any_issues());
    }
}
