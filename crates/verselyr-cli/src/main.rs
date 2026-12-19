use std::io::{stdout, Write};
use std::time::{Duration, Instant};

use clap::{Parser, Subcommand};
use crossterm::event::{self, Event, KeyCode};
use crossterm::terminal::{self, ClearType};
use crossterm::{cursor, execute, style::Color, style::SetForegroundColor, style::ResetColor};
use serde::Deserialize;

use verselyr_core::cache::LyricCache;
use verselyr_core::clock::PlaybackClock;
use verselyr_core::model::{
    LyricLine, LyricPalette, LyricSource, LyricTrack, PlaybackStatus, PlayerChecklist, RgbColor,
    TimingMode,
};
use verselyr_core::mpris::MprisMonitor;
use verselyr_core::providers::{LookupRequest, LyricsResolver};
use verselyr_core::visuals::WordVisualResolver;

const DEMO_TRACK_JSON: &str = include_str!("../../../assets/demo_track.json");

#[derive(Parser)]
#[command(name = "verselyr-cli", about = "Headless synced-lyrics engine & terminal preview")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Play the built-in demo track word-by-word in the terminal
    Demo,
    /// Watch active media players (MPRIS2 on Linux, SMTC on Windows) and render synced lyrics
    Watch,
    /// Query NetEase YRC + LRCLIB directly for a track
    Lookup {
        #[arg(long)]
        title: String,
        #[arg(long, default_value = "")]
        artist: String,
        #[arg(long)]
        album: Option<String>,
        #[arg(long)]
        duration_ms: Option<u64>,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Deserialize)]
struct DemoFile {
    title: String,
    artist: String,
    duration_ms: u64,
    palette: DemoPalette,
    lines: Vec<LyricLine>,
}

#[derive(Deserialize)]
struct DemoPalette {
    text: String,
    highlight: String,
    secondary: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let cli = Cli::parse();
    match cli.command {
        Commands::Demo => run_demo().await?,
        Commands::Watch => run_watch().await?,
        Commands::Lookup {
            title,
            artist,
            album,
            duration_ms,
            json,
        } => run_lookup(title, artist, album, duration_ms, json).await?,
    }
    Ok(())
}

async fn run_lookup(
    title: String,
    artist: String,
    album: Option<String>,
    duration_ms: Option<u64>,
    as_json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let resolver = LyricsResolver::new(LyricCache::open_default());
    let visuals = WordVisualResolver::default();
    let outcome = resolver
        .resolve(
            &LookupRequest {
                title,
                artist,
                album,
                duration_ms,
                force_refresh: false,
                prefer_uncensored: true,
            },
            Some(&visuals),
        )
        .await;

    if as_json {
        println!("{}", serde_json::to_string_pretty(&outcome.track)?);
        return Ok(());
    }

    println!("Status: {}", outcome.status_label);
    if let Some(track) = outcome.track {
        println!(
            "Track: {} - {} ({:?} / {:?}, gap={}ms)",
            track.artist, track.title, track.source, track.timing_mode, track.duration_gap_ms
        );
        for line in &track.lines {
            println!("  [{:>6}ms -> {:>6}ms] {}", line.start_ms, line.end_ms, line.plain_text());
        }
    }
    Ok(())
}

async fn run_demo() -> Result<(), Box<dyn std::error::Error>> {
    let demo: DemoFile = serde_json::from_str(DEMO_TRACK_JSON)?;
    let visuals = WordVisualResolver::default();
    let mut track = LyricTrack {
        title: demo.title,
        artist: demo.artist,
        source: LyricSource::Demo,
        timing_mode: TimingMode::WordLevel,
        duration_gap_ms: 0,
        lines: demo.lines,
    };
    visuals.annotate_track(&mut track);

    let palette = LyricPalette {
        text: RgbColor::from_hex(&demo.palette.text).unwrap_or(LyricPalette::default().text),
        highlight: RgbColor::from_hex(&demo.palette.highlight)
            .unwrap_or(LyricPalette::default().highlight),
        secondary: RgbColor::from_hex(&demo.palette.secondary)
            .unwrap_or(LyricPalette::default().secondary),
    };

    let mut clock = PlaybackClock::default();
    let mut playing = true;
    clock.reset_for_track(0, PlaybackStatus::Playing, Instant::now());

    let _raw = RawModeGuard::enter()?;
    loop {
        let now = Instant::now();
        if clock.raw_position_ms(now) >= demo.duration_ms {
            clock.reset_for_track(0, PlaybackStatus::Playing, now);
        }

        let pos = clock.effective_position_ms(now);
        let checklist = PlayerChecklist {
            player_open: true,
            player_name: Some("Demo Engine".into()),
            metadata_readable: true,
            track_summary: Some(format!("{} — {}", track.artist, track.title)),
            lyrics_status: "Lyrics found, timed word by word".into(),
            nudge_ms: clock.nudge_ms(),
        };
        render_frame(&checklist, Some(&track), palette, pos, "[Space] pause  [+/-] nudge 1s  [0] reset  [q] quit")?;

        if event::poll(Duration::from_millis(33))? {
            if let Event::Key(k) = event::read()? {
                match k.code {
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    KeyCode::Char(' ') => {
                        playing = !playing;
                        clock.set_status(
                            if playing { PlaybackStatus::Playing } else { PlaybackStatus::Paused },
                            Instant::now(),
                        );
                    }
                    KeyCode::Char('+') | KeyCode::Char('=') => {
                        clock.nudge_by(1_000);
                    }
                    KeyCode::Char('-') => {
                        clock.nudge_by(-1_000);
                    }
                    KeyCode::Char('0') => clock.reset_nudge(),
                    _ => {}
                }
            }
        }
    }
    Ok(())
}

async fn run_watch() -> Result<(), Box<dyn std::error::Error>> {
    let monitor = MprisMonitor::connect().await?;
    let resolver = LyricsResolver::new(LyricCache::open_default());
    let visuals = WordVisualResolver::default();

    let mut clock = PlaybackClock::default();
    let mut active_key: Option<String> = None;
    let mut active_track: Option<LyricTrack> = None;
    let mut active_art: Option<String> = None;
    let mut palette = LyricPalette::default();
    let mut lyrics_status = "Waiting for player...".to_string();
    let mut last_poll = Instant::now() - Duration::from_secs(10);
    let mut checklist = PlayerChecklist {
        player_open: false,
        player_name: None,
        metadata_readable: false,
        track_summary: None,
        lyrics_status: lyrics_status.clone(),
        nudge_ms: 0,
    };

    let _raw = RawModeGuard::enter()?;
    loop {
        let now = Instant::now();
        let mut force_refetch = false;

        if event::poll(Duration::from_millis(33))? {
            if let Event::Key(k) = event::read()? {
                match k.code {
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    KeyCode::Char('+') | KeyCode::Char('=') => {
                        clock.nudge_by(1_000);
                    }
                    KeyCode::Char('-') => {
                        clock.nudge_by(-1_000);
                    }
                    KeyCode::Char('0') => clock.reset_nudge(),
                    KeyCode::Char('r') => force_refetch = true,
                    _ => {}
                }
            }
        }

        if force_refetch || now.duration_since(last_poll) >= Duration::from_millis(750) {
            last_poll = now;
            if let Ok(Some(snap)) = monitor.sample_active().await {
                let key = snap.track.identity_key();
                let track_changed = active_key.as_ref() != Some(&key);

                if track_changed {
                    active_key = Some(key);
                    clock.reset_for_track(snap.position_ms, snap.status, now);
                } else {
                    clock.sync_sample(snap.position_ms, snap.status, now);
                }

                if track_changed || force_refetch {
                    checklist.lyrics_status = "Looking for lyrics...".into();
                    let _ = render_frame(
                        &checklist,
                        active_track.as_ref(),
                        palette,
                        clock.effective_position_ms(Instant::now()),
                        "[+/-] nudge 1s  [0] reset  [r] refresh lyrics  [q] quit",
                    );
                    let outcome = resolver
                        .resolve(
                            &LookupRequest {
                                title: snap.track.title.clone(),
                                artist: snap.track.artist.clone(),
                                album: Some(snap.track.album.clone()),
                                duration_ms: snap.track.duration_ms,
                                force_refresh: force_refetch,
                                prefer_uncensored: true,
                            },
                            Some(&visuals),
                        )
                        .await;
                    active_track = outcome.track;
                    lyrics_status = outcome.status_label;

                    if snap.track.artwork_url != active_art {
                        active_art = snap.track.artwork_url.clone();
                        if let Some(url) = &active_art {
                            if let Some(p) = verselyr_core::palette::palette_from_artwork_url(
                                resolver.http_client(),
                                url,
                            )
                            .await
                            {
                                palette = p;
                            }
                        } else {
                            palette = LyricPalette::default();
                        }
                    }
                }

                checklist = PlayerChecklist {
                    player_open: true,
                    player_name: Some(snap.track.player_name.clone()),
                    metadata_readable: !snap.track.title.is_empty(),
                    track_summary: Some(format!("{} — {}", snap.track.artist, snap.track.title)),
                    lyrics_status: lyrics_status.clone(),
                    nudge_ms: clock.nudge_ms(),
                };
            } else {
                checklist = PlayerChecklist {
                    player_open: false,
                    player_name: None,
                    metadata_readable: false,
                    track_summary: None,
                    lyrics_status: if cfg!(target_os = "windows") {
                        "No playing or paused SMTC media session found".into()
                    } else {
                        "No playing or paused MPRIS2 player found".into()
                    },
                    nudge_ms: 0,
                };
            }
        } else {
            checklist.nudge_ms = clock.nudge_ms();
        }

        let pos = clock.effective_position_ms(Instant::now());
        render_frame(
            &checklist,
            active_track.as_ref(),
            palette,
            pos,
            "[+/-] nudge 1s  [0] reset  [r] refresh lyrics  [q] quit",
        )?;
    }
    Ok(())
}

fn render_frame(
    checklist: &PlayerChecklist,
    track: Option<&LyricTrack>,
    palette: LyricPalette,
    position_ms: u64,
    controls: &str,
) -> std::io::Result<()> {
    let mut out = stdout();
    execute!(
        out,
        cursor::MoveTo(0, 0),
        terminal::Clear(ClearType::All)
    )?;

    let check = |ok: bool| if ok { "✓" } else { "·" };
    write!(out, "Verselyr Headless Preview\r\n")?;
    write!(
        out,
        "  [{}] Player: {}   [{}] Metadata: {}\r\n",
        check(checklist.player_open),
        checklist.player_name.as_deref().unwrap_or("none"),
        check(checklist.metadata_readable),
        checklist.track_summary.as_deref().unwrap_or("—")
    )?;
    write!(
        out,
        "  [{}] {}   (nudge: {:+.1}s, pos: {:.2}s)\r\n\r\n",
        check(track.is_some()),
        checklist.lyrics_status,
        checklist.nudge_ms as f64 / 1000.0,
        position_ms as f64 / 1000.0
    )?;

    if let Some(t) = track {
        if let Some((active_line, active_word)) = t.active_at(position_ms) {
            let start = active_line.saturating_sub(1);
            let end = (active_line + 3).min(t.lines.len());
            for idx in start..end {
                let line = &t.lines[idx];
                write!(out, "  ")?;
                for (w_idx, w) in line.words.iter().enumerate() {
                    let is_current = idx == active_line && active_word == Some(w_idx);
                    let is_sung = idx < active_line
                        || (idx == active_line && active_word.is_some_and(|aw| w_idx < aw));

                    let rgb = if is_current {
                        palette.highlight
                    } else if is_sung {
                        palette.text
                    } else {
                        palette.secondary
                    };
                    execute!(
                        out,
                        SetForegroundColor(Color::Rgb {
                            r: rgb.r,
                            g: rgb.g,
                            b: rgb.b
                        })
                    )?;
                    write!(out, "{}", w.text)?;
                    if is_current {
                        if let Some(emoji) = &w.icon_emoji {
                            write!(out, " {emoji}")?;
                        }
                    }
                }
                execute!(out, ResetColor)?;
                write!(out, "\r\n")?;
            }
        } else {
            execute!(
                out,
                SetForegroundColor(Color::Rgb {
                    r: palette.secondary.r,
                    g: palette.secondary.g,
                    b: palette.secondary.b,
                })
            )?;
            write!(out, "  (waiting for first lyric line...)\r\n")?;
            execute!(out, ResetColor)?;
        }
    }

    write!(out, "\r\n{}\r\n", controls)?;
    out.flush()
}

struct RawModeGuard;

impl RawModeGuard {
    fn enter() -> std::io::Result<Self> {
        terminal::enable_raw_mode()?;
        execute!(stdout(), cursor::Hide)?;
        Ok(Self)
    }
}

impl Drop for RawModeGuard {
    fn drop(&mut self) {
        let _ = execute!(stdout(), ResetColor, cursor::Show);
        let _ = terminal::disable_raw_mode();
    }
}

