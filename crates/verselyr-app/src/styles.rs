use serde::{Deserialize, Serialize};
use verselyr_core::model::{LyricPalette, RgbColor};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TileGradient {
    pub start: RgbColor,
    pub mid: RgbColor,
    pub end: RgbColor,
    pub glow: RgbColor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LyricStyle {
    // Needle Reels 1 & 2 (8 styles)
    #[serde(alias = "DepthTunnel")]
    DepthFocus,
    #[serde(alias = "EditorialSplit", alias = "KineticPoster")]
    PosterLockup,
    #[serde(alias = "PulseRibbon", alias = "KaraokeSweep")]
    MetroPath,
    #[serde(alias = "LinerNotes", alias = "PolaroidCard")]
    MagazineStamp,
    #[serde(alias = "Spotlight")]
    SpotlightReveal,
    DuetSplit,
    #[serde(alias = "StageScroll")]
    MarqueeTape,
    #[serde(alias = "SplitFlap")]
    SplitBoard,

    // Audio-Reactive Typography (3 styles)
    #[serde(alias = "HarmonicWave")]
    WaveBaseline,
    EchoTrail,
    AudioStagger,

    // Verci 2 Kinetic Type (4 styles)
    Ship,
    Fisheye,
    Visual,
    FisheyeVisual,

    // Verci 2 Motion Scenes & Metaphors (8 styles)
    Codestyle,
    CodestyleVisual,
    Branches,
    Web,
    Constellation,
    TerminalStream,
    PianoRoll,
    OrbitalRing,

    // Verci 2 Native & Sheet (3 styles)
    #[serde(alias = "MessagesThread")]
    NativeDesign,
    NotificationStack,
    SyncedTranscript,
}

impl LyricStyle {
    pub const ALL: [Self; 26] = [
        Self::DepthFocus,
        Self::PosterLockup,
        Self::MetroPath,
        Self::MagazineStamp,
        Self::SpotlightReveal,
        Self::DuetSplit,
        Self::MarqueeTape,
        Self::SplitBoard,
        Self::WaveBaseline,
        Self::EchoTrail,
        Self::AudioStagger,
        Self::Ship,
        Self::Fisheye,
        Self::Visual,
        Self::FisheyeVisual,
        Self::Codestyle,
        Self::CodestyleVisual,
        Self::Branches,
        Self::Web,
        Self::Constellation,
        Self::TerminalStream,
        Self::PianoRoll,
        Self::OrbitalRing,
        Self::NativeDesign,
        Self::NotificationStack,
        Self::SyncedTranscript,
    ];

    /// Needle Reel 2 phrase/beat intra-song cycle pool.
    pub const REEL_CYCLE_POOL: [Self; 8] = [
        Self::PosterLockup,
        Self::MetroPath,
        Self::MagazineStamp,
        Self::DepthFocus,
        Self::SpotlightReveal,
        Self::DuetSplit,
        Self::MarqueeTape,
        Self::SplitBoard,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::DepthFocus => "Depth Focus",
            Self::PosterLockup => "Poster Lockup",
            Self::MetroPath => "Metro Path",
            Self::MagazineStamp => "Magazine Stamp",
            Self::SpotlightReveal => "Spotlight Beam",
            Self::DuetSplit => "Duet Split",
            Self::MarqueeTape => "Marquee Tape",
            Self::SplitBoard => "Split Flap",
            Self::WaveBaseline => "Wave Baseline",
            Self::EchoTrail => "Echo Trail",
            Self::AudioStagger => "Audio Equalizer",
            Self::Ship => "Ship",
            Self::Fisheye => "Fisheye",
            Self::Visual => "Visual",
            Self::FisheyeVisual => "Fisheye Visual",
            Self::Codestyle => "Codestyle",
            Self::CodestyleVisual => "Codestyle Visual",
            Self::Branches => "Branches",
            Self::Web => "Web",
            Self::Constellation => "Constellation",
            Self::TerminalStream => "Terminal Stream",
            Self::PianoRoll => "Piano Roll",
            Self::OrbitalRing => "Orbital Ring",
            Self::NativeDesign => "Native Design",
            Self::NotificationStack => "Notification Stack",
            Self::SyncedTranscript => "Synced Transcript",
        }
    }

    pub fn family(self) -> &'static str {
        match self {
            Self::DepthFocus
            | Self::PosterLockup
            | Self::MetroPath
            | Self::MagazineStamp
            | Self::SpotlightReveal
            | Self::DuetSplit
            | Self::MarqueeTape
            | Self::SplitBoard => "Needle kinetic",
            Self::WaveBaseline | Self::EchoTrail | Self::AudioStagger => "Audio kinetic",
            Self::Ship | Self::Fisheye | Self::Visual | Self::FisheyeVisual => "Kinetic type",
            Self::Codestyle
            | Self::CodestyleVisual
            | Self::Branches
            | Self::Web
            | Self::Constellation
            | Self::TerminalStream
            | Self::PianoRoll
            | Self::OrbitalRing => "Motion scenes",
            Self::NativeDesign | Self::NotificationStack | Self::SyncedTranscript => {
                "Native & sheet"
            }
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::DepthFocus => {
                "Z-depth kinetic blur with razor-sharp foreground focus and radial streaks"
            }
            Self::PosterLockup => {
                "Bold condensed type mixed with hollow strokes, italic connectors, and accent pills"
            }
            Self::MetroPath => {
                "Connected horizontal node-graph timeline lit by a traveling playhead orb"
            }
            Self::MagazineStamp => {
                "Stacked editorial typography paired with a rotated vertical accent stamp"
            }
            Self::SpotlightReveal => {
                "Etched stanza lit word-by-word beneath a gliding radial spotlight beam"
            }
            Self::DuetSplit => {
                "Flush-left and flush-right alternating call-and-response split across a thin rule"
            }
            Self::MarqueeTape => {
                "Multi-band kinetic marquee ribbons scrolling at staggered foreground and depth speeds"
            }
            Self::SplitBoard => {
                "Mechanical split-flap uppercase tiles cascading cleanly onto the active word"
            }
            Self::WaveBaseline => {
                "Live bass/mid oscilloscope ribbon carrying tilted words across its crest"
            }
            Self::EchoTrail => {
                "Beat-triggered depth ghosts scaling and fading behind each spoken word"
            }
            Self::AudioStagger => {
                "Multi-band equalizer ticks and vertical beat bounce driven per frequency band"
            }
            Self::Ship => {
                "Words land one by one on a drifting 3D wall with inverted highlight boxes"
            }
            Self::Fisheye => "Tight 5-word stack bulging across a cylindrical optical lens",
            Self::Visual => "Tiered phrase stack paired with matched vector symbols on key words",
            Self::FisheyeVisual => "Cylindrical fisheye lens combined with matched word symbols",
            Self::Codestyle => {
                "Multi-line TypeScript IDE canvas typed live with a blinking red cursor"
            }
            Self::CodestyleVisual => "Typed syntax-highlighted code lines with inline word symbols",
            Self::Branches => "An organic branching line draws itself and lights a node per word",
            Self::Web => "Each phrase spins a delicate geometric web one strand per word",
            Self::Constellation => {
                "Four-point diamond stars joined by thin lines with enlarged sung words"
            }
            Self::TerminalStream => {
                "Interactive shell prompt streaming synced lyrics with an inline audio meter"
            }
            Self::PianoRoll => {
                "Duration-scaled word capsules gliding past a glowing vertical DAW playhead"
            }
            Self::OrbitalRing => {
                "Words revolving gently around a beat-pulsing hub into the 12 o'clock slot"
            }
            Self::NativeDesign => {
                "iOS iMessage bubbles with curved tails and word-by-word highlight pops"
            }
            Self::NotificationStack => {
                "Frosted lock-screen notification cards sliding upward with cue timestamps"
            }
            Self::SyncedTranscript => {
                "Interactive scrollable lyric sheet with click-to-seek and auto-follow"
            }
        }
    }

    /// Exact Verci 2 (`verci.xyz`) & Needle radial+linear card gradients.
    pub fn tile_gradient(self) -> TileGradient {
        let hex = |s: &str| RgbColor::from_hex(s).unwrap_or(RgbColor::new(24, 24, 28));
        match self {
            Self::DepthFocus => TileGradient {
                start: hex("#0B0B0E"),
                mid: hex("#4C111B"),
                end: hex("#C81E2B"),
                glow: hex("#D4A045"),
            },
            Self::PosterLockup => TileGradient {
                start: hex("#07070C"),
                mid: hex("#1A4BFF"),
                end: hex("#D91E85"),
                glow: hex("#FF4DA6"),
            },
            Self::MetroPath => TileGradient {
                start: hex("#090C1C"),
                mid: hex("#1F3B8F"),
                end: hex("#701F88"),
                glow: hex("#FB6E90"),
            },
            Self::MagazineStamp => TileGradient {
                start: hex("#160812"),
                mid: hex("#6E1349"),
                end: hex("#C72473"),
                glow: hex("#F6A4C8"),
            },
            Self::SpotlightReveal => TileGradient {
                start: hex("#0A090F"),
                mid: hex("#3B2810"),
                end: hex("#C9892B"),
                glow: hex("#FFE08A"),
            },
            Self::DuetSplit => TileGradient {
                start: hex("#110A1D"),
                mid: hex("#4D1852"),
                end: hex("#E03E78"),
                glow: hex("#FF8CB4"),
            },
            Self::MarqueeTape => TileGradient {
                start: hex("#090B0E"),
                mid: hex("#1F2330"),
                end: hex("#4E5672"),
                glow: hex("#FB6E90"),
            },
            Self::SplitBoard => TileGradient {
                start: hex("#0D0D10"),
                mid: hex("#26221C"),
                end: hex("#8B5E1A"),
                glow: hex("#F4C04A"),
            },
            Self::WaveBaseline => TileGradient {
                start: hex("#061326"),
                mid: hex("#104A7A"),
                end: hex("#18A4B8"),
                glow: hex("#72F2EB"),
            },
            Self::EchoTrail => TileGradient {
                start: hex("#18061F"),
                mid: hex("#6B1564"),
                end: hex("#D42B7B"),
                glow: hex("#FF85C2"),
            },
            Self::AudioStagger => TileGradient {
                start: hex("#140B08"),
                mid: hex("#6E2814"),
                end: hex("#D95B26"),
                glow: hex("#FFB366"),
            },
            Self::TerminalStream => TileGradient {
                start: hex("#07120D"),
                mid: hex("#113D2B"),
                end: hex("#1D7A52"),
                glow: hex("#5FF2A8"),
            },
            Self::PianoRoll => TileGradient {
                start: hex("#0E0B22"),
                mid: hex("#2C246B"),
                end: hex("#6E4AD8"),
                glow: hex("#B69DFF"),
            },
            Self::OrbitalRing => TileGradient {
                start: hex("#081421"),
                mid: hex("#183E6B"),
                end: hex("#3479C4"),
                glow: hex("#9AD0FF"),
            },
            Self::NotificationStack => TileGradient {
                start: hex("#0C0E16"),
                mid: hex("#232B45"),
                end: hex("#43588C"),
                glow: hex("#A8C5FF"),
            },
            Self::Ship => TileGradient {
                start: hex("#0A1B33"),
                mid: hex("#123C63"),
                end: hex("#2A6C93"),
                glow: hex("#D9783F"),
            },
            Self::Fisheye => TileGradient {
                start: hex("#24093A"),
                mid: hex("#5E1A68"),
                end: hex("#B8326F"),
                glow: hex("#EE8A58"),
            },
            Self::Visual => TileGradient {
                start: hex("#062B27"),
                mid: hex("#0E6253"),
                end: hex("#2C9C80"),
                glow: hex("#E3BE62"),
            },
            Self::FisheyeVisual => TileGradient {
                start: hex("#280D2C"),
                mid: hex("#732145"),
                end: hex("#CF504B"),
                glow: hex("#EDB37C"),
            },
            Self::Codestyle => TileGradient {
                start: hex("#0B0F16"),
                mid: hex("#151A2D"),
                end: hex("#1E3759"),
                glow: hex("#A83329"),
            },
            Self::CodestyleVisual => TileGradient {
                start: hex("#0D0E19"),
                mid: hex("#211A42"),
                end: hex("#472C7C"),
                glow: hex("#B84166"),
            },
            Self::Branches => TileGradient {
                start: hex("#03130E"),
                mid: hex("#0A382A"),
                end: hex("#126646"),
                glow: hex("#74C883"),
            },
            Self::Web => TileGradient {
                start: hex("#130904"),
                mid: hex("#451D0D"),
                end: hex("#97441B"),
                glow: hex("#E99E55"),
            },
            Self::Constellation => TileGradient {
                start: hex("#040518"),
                mid: hex("#0E103B"),
                end: hex("#292872"),
                glow: hex("#8775B9"),
            },
            Self::NativeDesign => TileGradient {
                start: hex("#08172E"),
                mid: hex("#0E3870"),
                end: hex("#2876D2"),
                glow: hex("#96C6F4"),
            },
            Self::SyncedTranscript => TileGradient {
                start: hex("#0B0B0D"),
                mid: hex("#1E1E28"),
                end: hex("#3A2436"),
                glow: hex("#FB6E90"),
            },
        }
    }
}

/// Verci 2 (`verci.xyz`) 7 typeface presets + cross-platform fallbacks + CJK/Arabic coverage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LyricFont {
    #[serde(alias = "Display", alias = "Sans", alias = "LightSans")]
    SfPro,
    #[serde(alias = "Rounded")]
    SfRounded,
    #[serde(alias = "Serif", alias = "Editorial")]
    NewYork,
    HelveticaNeue,
    AvenirNext,
    #[serde(alias = "Geometric", alias = "Condensed")]
    Futura,
    #[serde(alias = "Classic", alias = "Script", alias = "Mono", alias = "MapleMono")]
    Didot,
}

impl LyricFont {
    pub const ALL: [Self; 7] = [
        Self::SfPro,
        Self::SfRounded,
        Self::NewYork,
        Self::HelveticaNeue,
        Self::AvenirNext,
        Self::Futura,
        Self::Didot,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::SfPro => "SF Pro",
            Self::SfRounded => "SF Rounded",
            Self::NewYork => "New York",
            Self::HelveticaNeue => "Helvetica Neue",
            Self::AvenirNext => "Avenir Next",
            Self::Futura => "Futura",
            Self::Didot => "Didot",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Self::SfPro => "Crisp modern sans",
            Self::SfRounded => "Soft geometric terminals",
            Self::NewYork => "Editorial serif",
            Self::HelveticaNeue => "Tight Swiss neo-grotesk",
            Self::AvenirNext => "Warm humanist geometric",
            Self::Futura => "Bold architectural display",
            Self::Didot => "High-contrast fashion serif",
        }
    }

    pub fn pango_family(self) -> &'static str {
        match self {
            Self::SfPro => "SF Pro Display, Instrument Sans, Inter, Segoe UI, Adwaita Sans, Noto Sans CJK JP, Noto Sans CJK KR, Noto Sans CJK SC, Noto Sans Arabic, Sans",
            Self::SfRounded => "SF Pro Rounded, Adwaita Sans, Nunito, Inter, Segoe UI, Noto Sans CJK JP, Noto Sans CJK SC, Sans",
            Self::NewYork => "New York, Fraunces, Noto Serif Display, Noto Serif, Georgia, Noto Serif CJK JP, Serif",
            Self::HelveticaNeue => "Helvetica Neue, Inter, Liberation Sans, Arial, Noto Sans CJK JP, Sans",
            Self::AvenirNext => "Avenir Next, Instrument Sans, Bricolage Grotesque, Inter, Segoe UI, Noto Sans CJK JP, Sans",
            Self::Futura => "Futura, Space Grotesk, Bricolage Grotesque, Nimbus Sans Narrow, Inter, Sans",
            Self::Didot => "Didot, Bodoni Moda, C059, P052, Noto Serif, Georgia, Serif",
        }
    }

    pub fn weight(self) -> gtk4::pango::Weight {
        match self {
            Self::SfPro | Self::Futura => gtk4::pango::Weight::Semibold,
            Self::Didot | Self::NewYork => gtk4::pango::Weight::Medium,
            _ => gtk4::pango::Weight::Medium,
        }
    }

    pub fn tracking_pango(self, pt: f64) -> i32 {
        let em = if pt >= 52.0 {
            match self {
                Self::SfPro | Self::Futura | Self::HelveticaNeue => -0.032,
                Self::AvenirNext | Self::SfRounded => -0.020,
                Self::NewYork | Self::Didot => -0.018,
            }
        } else if pt >= 30.0 {
            match self {
                Self::SfPro | Self::Futura | Self::HelveticaNeue => -0.020,
                Self::AvenirNext | Self::SfRounded => -0.012,
                Self::NewYork | Self::Didot => -0.010,
            }
        } else {
            0.0
        };
        (pt * em * f64::from(gtk4::pango::SCALE)).round() as i32
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BackgroundPreset {
    #[serde(alias = "AlbumSync", alias = "AmbientLight")]
    AlbumAura,
    #[serde(alias = "MidnightRose", alias = "CyanWave", alias = "Aurora")]
    NeonStage,
    #[serde(alias = "PrismaticFlow", alias = "RainGlass", alias = "Ink", alias = "Caustics")]
    SilkDrift,
    #[serde(alias = "StarfieldNebula")]
    Starfield,
    #[serde(alias = "Metaballs", alias = "MetaballsAlbumSync")]
    Metaballs,
    #[serde(alias = "EdgeGlow", alias = "SonoraPulse")]
    EdgeHorizon,
    #[serde(alias = "SolidDark")]
    PureVoid,
}

impl BackgroundPreset {
    pub const ALL: [Self; 7] = [
        Self::AlbumAura,
        Self::NeonStage,
        Self::SilkDrift,
        Self::Starfield,
        Self::Metaballs,
        Self::EdgeHorizon,
        Self::PureVoid,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::AlbumAura => "Album Aura (Reel 1)",
            Self::NeonStage => "Neon Stage (Reel 2)",
            Self::SilkDrift => "Silk Drift",
            Self::Starfield => "Starfield Streaks",
            Self::Metaballs => "Liquid Metaballs",
            Self::EdgeHorizon => "Edge Horizon",
            Self::PureVoid => "Pure Black (Verci)",
        }
    }

    pub fn accepts_pointer(self) -> bool {
        matches!(self, Self::Metaballs | Self::SilkDrift)
    }

    pub fn is_animated(self) -> bool {
        self != Self::PureVoid
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LyricColorTheme {
    #[serde(alias = "AlbumTint")]
    AlbumMatch,
    #[serde(alias = "WarmPaper")]
    CoralRose,
    WarmAmber,
    IceSlate,
    Custom,
}

impl LyricColorTheme {
    pub const PRESETS: [Self; 4] = [
        Self::AlbumMatch,
        Self::CoralRose,
        Self::WarmAmber,
        Self::IceSlate,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::AlbumMatch => "Album Match",
            Self::CoralRose => "Verci Rose",
            Self::WarmAmber => "Warm Amber",
            Self::IceSlate => "Ice Slate",
            Self::Custom => "Custom",
        }
    }

    pub fn fixed_palette(self) -> Option<LyricPalette> {
        let p = |text: (u8, u8, u8), hi: (u8, u8, u8), sec: (u8, u8, u8)| LyricPalette {
            text: RgbColor::new(text.0, text.1, text.2),
            highlight: RgbColor::new(hi.0, hi.1, hi.2),
            secondary: RgbColor::new(sec.0, sec.1, sec.2),
        };
        match self {
            Self::CoralRose => Some(p((244, 244, 245), (251, 110, 144), (161, 161, 170))),
            Self::WarmAmber => Some(p((245, 236, 214), (242, 169, 59), (182, 162, 130))),
            Self::IceSlate => Some(p((240, 244, 250), (118, 186, 255), (154, 168, 192))),
            Self::AlbumMatch | Self::Custom => None,
        }
    }
}
