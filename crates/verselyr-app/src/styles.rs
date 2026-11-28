use std::time::{SystemTime, UNIX_EPOCH};

use verselyr_core::model::{LyricPalette, RgbColor};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LyricStyle {
    Ship,
    Fisheye,
    Visual,
    Codestyle,
    Constellation,
    NativeDesign,
    MessagesThread,
    Glitch,
    SplitFlap,
    DynamicText,
    ShimmerText,
    Typewriter,
    MatrixText,
    SlicedText,
    LiquidMorph,
    NeonPulse,
    DepthTunnel,
    Spotlight,
    SyncedTranscript,
    AppleScroll,
    EditorialSplit,
    WaveRider,
    CinemaFade,
    LinerNotes,
    PulseRibbon,
    VinylSpin,
    CassetteTape,
    PolaroidCard,
    SpectrumStage,
    KaraokeSweep,
    KineticPoster,
    FisheyeVisual,
    CodestyleVisual,
    Branches,
    Web,
}

impl LyricStyle {
    pub const ALL: [Self; 35] = [
        Self::AppleScroll,
        Self::NativeDesign,
        Self::MessagesThread,
        Self::VinylSpin,
        Self::KaraokeSweep,
        Self::KineticPoster,
        Self::PolaroidCard,
        Self::CassetteTape,
        Self::SpectrumStage,
        Self::LiquidMorph,
        Self::EditorialSplit,
        Self::CinemaFade,
        Self::LinerNotes,
        Self::PulseRibbon,
        Self::WaveRider,
        Self::NeonPulse,
        Self::DepthTunnel,
        Self::Spotlight,
        Self::Glitch,
        Self::SplitFlap,
        Self::DynamicText,
        Self::ShimmerText,
        Self::Typewriter,
        Self::MatrixText,
        Self::SlicedText,
        Self::SyncedTranscript,
        Self::Ship,
        Self::Fisheye,
        Self::Visual,
        Self::FisheyeVisual,
        Self::Codestyle,
        Self::CodestyleVisual,
        Self::Branches,
        Self::Web,
        Self::Constellation,
    ];

    /// Immersive text and stage styles used in automatic shuffle mode.
    pub const SHUFFLE_POOL: [Self; 25] = [
        Self::AppleScroll,
        Self::NativeDesign,
        Self::MessagesThread,
        Self::VinylSpin,
        Self::KaraokeSweep,
        Self::KineticPoster,
        Self::PolaroidCard,
        Self::CassetteTape,
        Self::SpectrumStage,
        Self::LiquidMorph,
        Self::EditorialSplit,
        Self::CinemaFade,
        Self::LinerNotes,
        Self::PulseRibbon,
        Self::WaveRider,
        Self::NeonPulse,
        Self::DepthTunnel,
        Self::Spotlight,
        Self::Glitch,
        Self::SplitFlap,
        Self::DynamicText,
        Self::ShimmerText,
        Self::Typewriter,
        Self::MatrixText,
        Self::SlicedText,
    ];

    /// Pick a pseudo-random style from `SHUFFLE_POOL`, avoiding `avoid` when provided.
    pub fn pick_shuffled(avoid: Option<Self>, salt: u64) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0u64, |d| d.as_nanos() as u64);
        let mut x = nanos ^ salt.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        x ^= x >> 30;
        x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x ^= x >> 27;
        x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^= x >> 31;

        let len = Self::SHUFFLE_POOL.len();
        let mut idx = (x as usize) % len;
        if let Some(prev) = avoid {
            if Self::SHUFFLE_POOL[idx] == prev {
                let step = 1 + ((x >> 16) as usize % (len - 1));
                idx = (idx + step) % len;
            }
        }
        Self::SHUFFLE_POOL[idx]
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Ship => "Ship",
            Self::Fisheye => "Fisheye",
            Self::Visual => "Visual",
            Self::FisheyeVisual => "Fisheye Visual",
            Self::Codestyle => "Codestyle",
            Self::CodestyleVisual => "Codestyle Visual",
            Self::Branches => "Branches",
            Self::Web => "Web",
            Self::Constellation => "Constellation",
            Self::NativeDesign => "Native Design",
            Self::MessagesThread => "Messages Thread",
            Self::Glitch => "Glitch Text",
            Self::SplitFlap => "Split Flap",
            Self::DynamicText => "Dynamic Text",
            Self::ShimmerText => "Shimmer Text",
            Self::Typewriter => "Typewriter",
            Self::MatrixText => "Matrix Text",
            Self::SlicedText => "Sliced Text",
            Self::LiquidMorph => "Liquid Morph",
            Self::NeonPulse => "Neon Pulse",
            Self::DepthTunnel => "Depth Tunnel",
            Self::Spotlight => "Spotlight",
            Self::SyncedTranscript => "Synced Transcript",
            Self::AppleScroll => "Stage Scroll",
            Self::EditorialSplit => "Editorial Split",
            Self::WaveRider => "Harmonic Wave",
            Self::CinemaFade => "Cinema Fade",
            Self::LinerNotes => "Liner Notes",
            Self::PulseRibbon => "Pulse Ribbon",
            Self::VinylSpin => "Vinyl Spin",
            Self::CassetteTape => "Cassette",
            Self::PolaroidCard => "Polaroid",
            Self::SpectrumStage => "Audio Spectrum",
            Self::KaraokeSweep => "Karaoke Sweep",
            Self::KineticPoster => "Kinetic Poster",
        }
    }

    pub fn family(self) -> &'static str {
        match self {
            Self::Ship | Self::Fisheye | Self::Visual | Self::FisheyeVisual | Self::WaveRider => {
                "Kinetic type"
            }
            Self::VinylSpin
            | Self::CassetteTape
            | Self::PolaroidCard
            | Self::SpectrumStage => "Visualizers",
            Self::Codestyle
            | Self::CodestyleVisual
            | Self::Branches
            | Self::Web
            | Self::Constellation => "Motion scenes",
            Self::NativeDesign | Self::MessagesThread => "Messages",
            Self::EditorialSplit | Self::LinerNotes | Self::KineticPoster => "Editorial",
            Self::AppleScroll
            | Self::CinemaFade
            | Self::PulseRibbon
            | Self::KaraokeSweep
            | Self::Glitch
            | Self::SplitFlap
            | Self::DynamicText
            | Self::ShimmerText
            | Self::Typewriter
            | Self::MatrixText
            | Self::SlicedText
            | Self::LiquidMorph
            | Self::NeonPulse
            | Self::DepthTunnel
            | Self::Spotlight
            | Self::SyncedTranscript => "Typography",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Ship => "Words land one by one as the stack settles into view",
            Self::Fisheye => "Stacked words curve gently across a cylindrical lens",
            Self::Visual => "Balanced vertical word stack with subtle cue marks",
            Self::FisheyeVisual => "Curved word stack paired with quiet cue marks",
            Self::Codestyle => "Lyrics type across a quiet editor canvas with a blinking caret",
            Self::CodestyleVisual => "Typed lines paired with minimal inline symbol cues",
            Self::Branches => "Words connect sequentially along a branching path",
            Self::Web => "Each word links into a delicate geometric web",
            Self::Constellation => "Each lyric line traces a quiet star path",
            Self::NativeDesign => "Floating Apple OS cards, Maps, Wallet sheets, and iMessage bubbles",
            Self::MessagesThread => "Dark iMessage conversation with word highlights and Tapbacks",
            Self::VinylSpin => "Spinning micro-groove vinyl disc with live album label and synced lyrics",
            Self::CassetteTape => "Analog cassette deck with turning reels, tape counter, and lyrics",
            Self::PolaroidCard => "Tactile instant-print album frame paired with synced lyric captions",
            Self::SpectrumStage => "Live audio-reactive equalizer bars anchored beneath active lyrics",
            Self::KaraokeSweep => "Smooth syllable-timed color fill sweeping left to right per word",
            Self::KineticPoster => "Swiss editorial stacked poster with punchy active-word scale",
            Self::Glitch => "Crisp stepped horizontal slices settling on beat changes",
            Self::SplitFlap => "Departure-board hinged tiles flipping cleanly per beat",
            Self::DynamicText => "Shared characters glide across while new words drop in",
            Self::ShimmerText => "A soft highlight sweep moves across each active phrase",
            Self::Typewriter => "Characters reveal smoothly in time beside a steady cursor",
            Self::MatrixText => "Characters resolve cleanly from glyph noise into the active word",
            Self::SlicedText => "Split horizon reveal that aligns crisply on each word",
            Self::LiquidMorph => "Gentle spring emphasis with a subtle album-tinted backdrop",
            Self::NeonPulse => "Crisp vector outline and baseline progress track per word",
            Self::DepthTunnel => "Upcoming lines glide smoothly toward the center plane",
            Self::Spotlight => "Soft directional light follows the active word across the line",
            Self::SyncedTranscript => "Scrollable song sheet with active highlight and click-to-seek",
            Self::AppleScroll => "Multi-line vertical stage with smooth active line glide",
            Self::EditorialSplit => "Asymmetric Swiss grid phrase paired with a live timecode rule",
            Self::WaveRider => "Words trace a gentle harmonic arc across the active beat",
            Self::CinemaFade => "Understated title-card dissolve with generous breathing room",
            Self::LinerNotes => "Numbered vinyl-sleeve index alongside crisp synced lyrics",
            Self::PulseRibbon => "Centered phrase anchored over a live word-by-word timeline",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LyricFont {
    Display,
    Sans,
    LightSans,
    Rounded,
    Geometric,
    Condensed,
    Serif,
    Editorial,
    Classic,
    Script,
    Mono,
    MapleMono,
}

impl LyricFont {
    pub const ALL: [Self; 12] = [
        Self::Display,
        Self::Sans,
        Self::LightSans,
        Self::Rounded,
        Self::Geometric,
        Self::Condensed,
        Self::Serif,
        Self::Editorial,
        Self::Classic,
        Self::Script,
        Self::Mono,
        Self::MapleMono,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Display => "Inter Display",
            Self::Sans => "Inter Sans",
            Self::LightSans => "Inter Light",
            Self::Rounded => "Adwaita Sans",
            Self::Geometric => "Space Grotesk",
            Self::Condensed => "Nimbus Condensed",
            Self::Serif => "Noto Serif",
            Self::Editorial => "Fraunces Serif",
            Self::Classic => "Century Schoolbook",
            Self::Script => "Chancery Script",
            Self::Mono => "JetBrains Mono",
            Self::MapleMono => "Maple Mono",
        }
    }

    pub fn pango_family(self) -> &'static str {
        match self {
            Self::Display => "Inter Display, Inter, Adwaita Sans, Noto Sans CJK JP, Noto Sans CJK KR, Noto Sans CJK SC, Noto Sans Arabic, Sans",
            Self::Sans | Self::LightSans => "Inter, Adwaita Sans, Noto Sans CJK JP, Noto Sans CJK KR, Noto Sans CJK SC, Noto Sans Arabic, Sans",
            Self::Rounded => "Adwaita Sans, Inter, Noto Sans CJK JP, Noto Sans CJK KR, Noto Sans CJK SC, Noto Sans Arabic, Sans",
            Self::Geometric => "Space Grotesk, Inter, Adwaita Sans, Noto Sans CJK JP, Noto Sans Arabic, Sans",
            Self::Condensed => "Nimbus Sans Narrow, Inter, Adwaita Sans, Noto Sans CJK JP, Sans",
            Self::Serif => "Noto Serif, Noto Serif CJK JP, Serif",
            Self::Editorial => "Fraunces, Noto Serif Display, Noto Serif CJK JP, Serif",
            Self::Classic => "C059, P052, Noto Serif, Noto Serif CJK JP, Serif",
            Self::Script => "Z003, Fraunces, Noto Serif, Serif",
            Self::Mono => "JetBrainsMono Nerd Font, FiraCode Nerd Font, Monospace",
            Self::MapleMono => "Maple Mono NF, Adwaita Mono, JetBrainsMono Nerd Font, Monospace",
        }
    }

    pub fn weight(self) -> gtk4::pango::Weight {
        match self {
            Self::Display | Self::Condensed => gtk4::pango::Weight::Semibold,
            Self::LightSans => gtk4::pango::Weight::Light,
            _ => gtk4::pango::Weight::Medium,
        }
    }

    /// Deliberate display-only tracking in Pango units; avoids negative tracking on small text.
    pub fn tracking_pango(self, pt: f64) -> i32 {
        let em = if pt >= 56.0 {
            match self {
                Self::Display | Self::Geometric => -0.028,
                Self::Sans | Self::Rounded => -0.022,
                Self::LightSans | Self::Condensed => -0.012,
                Self::Serif | Self::Editorial | Self::Classic => -0.015,
                Self::Script => 0.0,
                Self::Mono | Self::MapleMono => -0.008,
            }
        } else if pt >= 36.0 {
            match self {
                Self::Display | Self::Geometric => -0.020,
                Self::Sans | Self::Rounded => -0.015,
                Self::LightSans | Self::Condensed => -0.008,
                Self::Serif | Self::Editorial | Self::Classic => -0.010,
                Self::Script => 0.0,
                Self::Mono | Self::MapleMono => 0.0,
            }
        } else {
            0.0
        };
        (pt * em * gtk4::pango::SCALE as f64).round() as i32
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BackgroundPreset {
    AlbumSync,
    PrismaticFlow,
    StarfieldNebula,
    SonoraPulse,
    Metaballs,
    MetaballsAlbumSync,
    RainGlass,
    Ink,
    Caustics,
    MidnightRose,
    CyanWave,
    Aurora,
    EdgeGlow,
    SolidDark,
    AmbientLight,
}

impl BackgroundPreset {
    pub const ALL: [Self; 15] = [
        Self::AlbumSync,
        Self::PrismaticFlow,
        Self::StarfieldNebula,
        Self::SonoraPulse,
        Self::Metaballs,
        Self::MetaballsAlbumSync,
        Self::RainGlass,
        Self::Ink,
        Self::Caustics,
        Self::MidnightRose,
        Self::CyanWave,
        Self::Aurora,
        Self::EdgeGlow,
        Self::SolidDark,
        Self::AmbientLight,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::AlbumSync => "Album glow",
            Self::PrismaticFlow => "Silk drift",
            Self::StarfieldNebula => "Starfield",
            Self::SonoraPulse => "Halo rings",
            Self::Metaballs => "Metaballs · Crimson",
            Self::MetaballsAlbumSync => "Metaballs · Album",
            Self::RainGlass => "Rain glass",
            Self::Ink => "Fluid ink",
            Self::Caustics => "Water caustics",
            Self::MidnightRose => "Wave · Rose",
            Self::CyanWave => "Wave · Cyan",
            Self::Aurora => "Wave · Aurora",
            Self::EdgeGlow => "Border glow",
            Self::SolidDark => "Ink dark",
            Self::AmbientLight => "Ambient frame",
        }
    }

    pub fn is_metaballs(self) -> bool {
        matches!(self, Self::Metaballs | Self::MetaballsAlbumSync)
    }

    pub fn accepts_pointer(self) -> bool {
        matches!(self, Self::RainGlass | Self::Ink | Self::Caustics) || self.is_metaballs()
    }

    pub fn is_dynamic_shader(self) -> bool {
        matches!(
            self,
            Self::AlbumSync
                | Self::PrismaticFlow
                | Self::StarfieldNebula
                | Self::SonoraPulse
                | Self::EdgeGlow
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LyricColorTheme {
    AlbumTint,
    WarmPaper,
    WarmAmber,
    IceSlate,
    Custom,
}

impl LyricColorTheme {
    pub const PRESETS: [Self; 4] = [
        Self::AlbumTint,
        Self::WarmPaper,
        Self::WarmAmber,
        Self::IceSlate,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::AlbumTint => "Album",
            Self::WarmPaper => "Paper",
            Self::WarmAmber => "Amber",
            Self::IceSlate => "Ice",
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
            Self::WarmPaper => Some(p((239, 233, 222), (232, 139, 90), (170, 163, 152))),
            Self::WarmAmber => Some(p((243, 231, 204), (242, 169, 59), (184, 160, 122))),
            Self::IceSlate => Some(p((238, 240, 245), (108, 178, 250), (150, 168, 196))),
            Self::AlbumTint | Self::Custom => None,
        }
    }
}
