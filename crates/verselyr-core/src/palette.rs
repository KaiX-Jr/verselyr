use std::io::Cursor;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use image::imageops::FilterType;
use image::{DynamicImage, ImageReader, Limits};
use reqwest::redirect::Policy;
use reqwest::{Client, Url};
use serde::Deserialize;
use tokio::io::AsyncReadExt;

const MAX_ARTWORK_BYTES: usize = 16 * 1024 * 1024;
const MAX_ARTWORK_DIM: u32 = 8192;
const MAX_ARTWORK_DECODE_ALLOC: u64 = 128 * 1024 * 1024;
const MAX_ARTWORK_REDIRECTS: usize = 4;

use crate::model::{LyricPalette, RgbColor};
use crate::normalize::{normalize_title, primary_artist};

pub struct ArtworkData {
    pub palette: LyricPalette,
    pub rgba: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone)]
pub struct ArtworkLookup {
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    pub mpris_art_url: Option<String>,
    pub track_id: Option<String>,
}

/// Resolve album artwork from Apple Music and Spotify servers (with `mpris:artUrl` fallback).
pub async fn resolve_artwork_data(client: &Client, req: &ArtworkLookup) -> Option<ArtworkData> {
    let mut candidates = Vec::new();

    if let Some(url) = fetch_spotify_artwork_url(client, req).await {
        candidates.push(url);
    }
    if let Some(url) = fetch_apple_music_artwork_url(client, req).await {
        candidates.push(url);
    }
    if let Some(mpris) = req.mpris_art_url.as_deref() {
        let upgraded = upgrade_spotify_image_url(mpris);
        if !candidates.contains(&upgraded) {
            candidates.push(upgraded);
        }
    }

    for url in candidates {
        if let Some(art) = fetch_artwork_data(client, &url).await {
            return Some(art);
        }
    }
    None
}

/// Fetch `mpris:artUrl` (or remote CDN URL), extract its palette, and retain a cover up to 960px.
pub async fn fetch_artwork_data(_client: &Client, url: &str) -> Option<ArtworkData> {
    let url = Url::parse(url).ok()?;
    let bytes = match url.scheme() {
        "file" => read_safe_local_artwork(url.to_file_path().ok()?).await?,
        "http" | "https" => fetch_safe_remote_artwork(url).await?,
        _ => return None,
    };

    let mut reader = ImageReader::new(Cursor::new(&bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_ARTWORK_DIM);
    limits.max_image_height = Some(MAX_ARTWORK_DIM);
    limits.max_alloc = Some(MAX_ARTWORK_DECODE_ALLOC);
    reader.limits(limits);
    let img = reader.decode().ok()?;

    let palette = extract_palette(&img);
    let cover = if img.width().max(img.height()) > 960 {
        img.resize(960, 960, FilterType::Lanczos3)
    } else {
        img
    }
    .to_rgba8();
    let (width, height) = cover.dimensions();
    Some(ArtworkData {
        palette,
        rgba: cover.into_raw(),
        width,
        height,
    })
}

fn artwork_http_client() -> &'static Client {
    static ARTWORK_CLIENT: OnceLock<Client> = OnceLock::new();
    ARTWORK_CLIENT.get_or_init(|| {
        #[cfg(target_os = "windows")]
        const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) Verselyr/0.2";
        #[cfg(not(target_os = "windows"))]
        const UA: &str = "Mozilla/5.0 (X11; Linux x86_64) Verselyr/0.1";
        Client::builder()
            .user_agent(UA)
            .redirect(Policy::none())
            .timeout(Duration::from_secs(8))
            .build()
            .unwrap_or_else(|_| Client::new())
    })
}

async fn read_safe_local_artwork(raw_path: PathBuf) -> Option<Vec<u8>> {
    let canon = tokio::fs::canonicalize(&raw_path).await.ok()?;
    if !is_safe_local_art_path(&canon) {
        return None;
    }
    let meta = tokio::fs::metadata(&canon).await.ok()?;
    if !meta.is_file() || meta.len() > MAX_ARTWORK_BYTES as u64 {
        return None;
    }
    let file = tokio::fs::File::open(&canon).await.ok()?;
    let mut buf = Vec::with_capacity((meta.len() as usize).min(MAX_ARTWORK_BYTES));
    file.take(MAX_ARTWORK_BYTES as u64 + 1)
        .read_to_end(&mut buf)
        .await
        .ok()?;
    if buf.len() > MAX_ARTWORK_BYTES {
        return None;
    }
    Some(buf)
}

fn is_safe_local_art_path(canon: &Path) -> bool {
    const FORBIDDEN_DIRS: &[&str] = &[
        ".ssh",
        ".gnupg",
        ".aws",
        ".kube",
        ".docker",
        ".pki",
        ".password-store",
    ];
    for comp in canon.components() {
        if let Component::Normal(name) = comp {
            if let Some(s) = name.to_str() {
                let lower = s.to_ascii_lowercase();
                if FORBIDDEN_DIRS.contains(&lower.as_str()) {
                    return false;
                }
            }
        }
    }

    let mut allowed_roots: Vec<PathBuf> = vec![std::env::temp_dir()];
    #[cfg(not(target_os = "windows"))]
    {
        allowed_roots.push(PathBuf::from("/tmp"));
        allowed_roots.push(PathBuf::from("/var/tmp"));
    }
    #[cfg(target_os = "windows")]
    let env_keys = ["USERPROFILE", "LOCALAPPDATA", "APPDATA", "TEMP", "TMP"];
    #[cfg(not(target_os = "windows"))]
    let env_keys = ["HOME", "XDG_CACHE_HOME", "XDG_DATA_HOME", "XDG_RUNTIME_DIR"];

    for env_key in env_keys {
        if let Ok(val) = std::env::var(env_key) {
            if !val.is_empty() {
                allowed_roots.push(PathBuf::from(val));
            }
        }
    }

    allowed_roots.into_iter().any(|root| {
        let canon_root = std::fs::canonicalize(&root).unwrap_or(root);
        #[cfg(target_os = "windows")]
        {
            strip_windows_verbatim(canon)
                .starts_with(strip_windows_verbatim(&canon_root))
        }
        #[cfg(not(target_os = "windows"))]
        {
            canon.starts_with(&canon_root)
        }
    })
}

#[cfg(target_os = "windows")]
fn strip_windows_verbatim(path: &Path) -> PathBuf {
    let raw = path.to_string_lossy();
    let stripped = raw
        .strip_prefix(r"\\?\")
        .filter(|rest| {
            let bytes = rest.as_bytes();
            bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'\\'
        })
        .unwrap_or(&raw);
    PathBuf::from(stripped.to_ascii_lowercase())
}

fn validate_remote_artwork_url(url: &Url) -> Option<(&str, u16)> {
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    if !url.username().is_empty() || url.password().is_some() {
        return None;
    }
    let host = url.host_str()?;
    let host_norm = host
        .trim_end_matches('.')
        .trim_start_matches('[')
        .trim_end_matches(']');
    if host_norm.is_empty() {
        return None;
    }

    if let Ok(ip) = host_norm.parse::<IpAddr>() {
        if !is_public_ip(ip) {
            return None;
        }
    } else {
        let lower = host_norm.to_ascii_lowercase();
        if lower == "localhost"
            || lower.ends_with(".localhost")
            || lower.ends_with(".local")
            || lower.ends_with(".internal")
            || lower.ends_with(".home.arpa")
            || !lower.contains('.')
        {
            return None;
        }
    }

    let port = url.port_or_known_default()?;
    Some((host_norm, port))
}

fn is_public_ipv4(v4: Ipv4Addr) -> bool {
    let octets = v4.octets();
    let is_cgnat = octets[0] == 100 && (octets[1] & 0xC0) == 64;
    let is_ietf_prot = octets[0] == 192 && octets[1] == 0 && octets[2] == 0;
    !v4.is_private()
        && !v4.is_loopback()
        && !v4.is_link_local()
        && !v4.is_broadcast()
        && !v4.is_documentation()
        && !v4.is_unspecified()
        && !v4.is_multicast()
        && !is_cgnat
        && !is_ietf_prot
}

fn is_public_ipv6(v6: Ipv6Addr) -> bool {
    if let Some(mapped) = v6.to_ipv4_mapped() {
        return is_public_ipv4(mapped);
    }
    let segs = v6.segments();
    let is_doc = segs[0] == 0x2001 && segs[1] == 0x0db8;
    !v6.is_loopback()
        && !v6.is_unspecified()
        && !v6.is_multicast()
        && !v6.is_unique_local()
        && !v6.is_unicast_link_local()
        && !is_doc
}

fn is_public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_public_ipv4(v4),
        IpAddr::V6(v6) => is_public_ipv6(v6),
    }
}

async fn fetch_safe_remote_artwork(initial_url: Url) -> Option<Vec<u8>> {
    let client = artwork_http_client();
    let mut current_url = initial_url;

    for _ in 0..=MAX_ARTWORK_REDIRECTS {
        let (host, port) = {
            let (h, p) = validate_remote_artwork_url(&current_url)?;
            (h.to_string(), p)
        };
        let addrs: Vec<_> = tokio::net::lookup_host((host.as_str(), port))
            .await
            .ok()?
            .collect();
        if addrs.is_empty() || addrs.iter().any(|addr| !is_public_ip(addr.ip())) {
            return None;
        }

        let mut resp = client
            .get(current_url.clone())
            .timeout(Duration::from_secs(8))
            .send()
            .await
            .ok()?;

        if resp.status().is_redirection() {
            let location = resp.headers().get(reqwest::header::LOCATION)?.to_str().ok()?;
            current_url = current_url.join(location).ok()?;
            continue;
        }

        resp = resp.error_for_status().ok()?;
        if resp
            .content_length()
            .is_some_and(|len| len > MAX_ARTWORK_BYTES as u64)
        {
            return None;
        }

        let mut buf = Vec::new();
        while let Some(chunk) = resp.chunk().await.ok()? {
            if buf.len().saturating_add(chunk.len()) > MAX_ARTWORK_BYTES {
                return None;
            }
            buf.extend_from_slice(&chunk);
        }
        return Some(buf);
    }

    None
}

#[derive(Deserialize)]
struct ItunesResponse {
    results: Vec<ItunesItem>,
}

#[derive(Deserialize)]
struct ItunesItem {
    #[serde(rename = "trackName")]
    track_name: Option<String>,
    #[serde(rename = "artistName")]
    artist_name: Option<String>,
    #[serde(rename = "collectionName")]
    collection_name: Option<String>,
    #[serde(rename = "artworkUrl100")]
    artwork_url_100: Option<String>,
    #[serde(rename = "artworkUrl60")]
    artwork_url_60: Option<String>,
}

#[derive(Deserialize)]
struct SpotifyOembedResponse {
    thumbnail_url: Option<String>,
}

#[derive(Deserialize)]
struct SpotifyTokenResponse {
    access_token: String,
}

#[derive(Deserialize)]
struct SpotifySearchResponse {
    tracks: Option<SpotifyTrackPage>,
}

#[derive(Deserialize)]
struct SpotifyTrackPage {
    items: Vec<SpotifyTrackItem>,
}

#[derive(Deserialize)]
struct SpotifyTrackItem {
    name: String,
    artists: Vec<SpotifyArtist>,
    album: SpotifyAlbum,
}

#[derive(Deserialize)]
struct SpotifyArtist {
    name: String,
}

#[derive(Deserialize)]
struct SpotifyAlbum {
    name: String,
    images: Vec<SpotifyImage>,
}

#[derive(Deserialize)]
struct SpotifyImage {
    url: String,
}

/// Query public Apple Music / iTunes search servers and return a high-resolution cover URL (`1000x1000bb`).
pub async fn fetch_apple_music_artwork_url(
    client: &Client,
    req: &ArtworkLookup,
) -> Option<String> {
    let clean_title = normalize_title(&req.title);
    let clean_artist = primary_artist(&req.artist);
    let query = format!("{} {}", clean_artist, clean_title).trim().to_string();
    if query.is_empty() {
        return None;
    }

    for params in [
        vec![
            ("term", query.as_str()),
            ("entity", "musicTrack"),
            ("country", "US"),
            ("limit", "8"),
        ],
        vec![
            ("term", query.as_str()),
            ("entity", "musicTrack"),
            ("limit", "8"),
        ],
    ] {
        let Ok(url) = Url::parse_with_params("https://itunes.apple.com/search", &params) else {
            continue;
        };
        let Ok(resp) = client.get(url).timeout(Duration::from_secs(6)).send().await else {
            continue;
        };
        let Ok(ok_resp) = resp.error_for_status() else {
            continue;
        };
        if let Ok(parsed) = ok_resp.json::<ItunesResponse>().await {
            if let Some(best) = pick_best_itunes_url(&parsed.results, req) {
                return Some(best);
            }
        }
    }
    None
}

/// Query Spotify servers (upgraded `scdn.co` / `spotifycdn.com` CDN URL, `open.spotify.com/oembed`,
/// or Spotify Web API search when `VERSELYR_SPOTIFY_CLIENT_ID` + `VERSELYR_SPOTIFY_CLIENT_SECRET` are set).
pub async fn fetch_spotify_artwork_url(client: &Client, req: &ArtworkLookup) -> Option<String> {
    if let Some(mpris_url) = req.mpris_art_url.as_deref() {
        if mpris_url.contains("scdn.co/") || mpris_url.contains("spotifycdn.com/") {
            return Some(upgrade_spotify_image_url(mpris_url));
        }
    }

    if let Some(track_id) = extract_spotify_track_id(req.track_id.as_deref(), req.mpris_art_url.as_deref()) {
        let track_url = format!("https://open.spotify.com/track/{track_id}");
        if let Ok(oembed_url) = Url::parse_with_params(
            "https://open.spotify.com/oembed",
            &[("url", track_url.as_str())],
        ) {
            if let Ok(resp) = client
                .get(oembed_url)
                .timeout(Duration::from_secs(6))
                .send()
                .await
            {
                if let Ok(ok_resp) = resp.error_for_status() {
                    if let Ok(parsed) = ok_resp.json::<SpotifyOembedResponse>().await {
                        if let Some(thumb) = parsed.thumbnail_url {
                            return Some(upgrade_spotify_image_url(&thumb));
                        }
                    }
                }
            }
        }
    }

    let (client_id, client_secret) = spotify_credentials()?;
    let token_resp: SpotifyTokenResponse = client
        .post("https://accounts.spotify.com/api/token")
        .basic_auth(client_id, Some(client_secret))
        .form(&[("grant_type", "client_credentials")])
        .timeout(Duration::from_secs(6))
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .json()
        .await
        .ok()?;

    let clean_title = normalize_title(&req.title);
    let clean_artist = primary_artist(&req.artist);
    let query = format!("track:{clean_title} artist:{clean_artist}").trim().to_string();
    let search_url = Url::parse_with_params(
        "https://api.spotify.com/v1/search",
        &[("q", query.as_str()), ("type", "track"), ("limit", "5")],
    )
    .ok()?;

    let resp: SpotifySearchResponse = client
        .get(search_url)
        .bearer_auth(token_resp.access_token)
        .timeout(Duration::from_secs(6))
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .json()
        .await
        .ok()?;

    pick_best_spotify_url(resp.tracks?.items, req)
}

fn spotify_credentials() -> Option<(String, String)> {
    let id = std::env::var("VERSELYR_SPOTIFY_CLIENT_ID")
        .or_else(|_| std::env::var("SPOTIFY_CLIENT_ID"))
        .ok()?;
    let secret = std::env::var("VERSELYR_SPOTIFY_CLIENT_SECRET")
        .or_else(|_| std::env::var("SPOTIFY_CLIENT_SECRET"))
        .ok()?;
    (!id.trim().is_empty() && !secret.trim().is_empty()).then_some((id, secret))
}

pub fn extract_spotify_track_id(track_id: Option<&str>, art_url: Option<&str>) -> Option<String> {
    for raw in [track_id, art_url].into_iter().flatten() {
        if let Some(rest) = raw.strip_prefix("spotify:track:") {
            let id = rest.split([':', '?', '/']).next().unwrap_or("");
            if !id.is_empty() {
                return Some(id.to_string());
            }
        }
        if let Some(pos) = raw.find("/track/") {
            let id = raw[pos + 7..].split(['?', '/', '&']).next().unwrap_or("");
            if !id.is_empty() {
                return Some(id.to_string());
            }
        }
    }
    None
}

pub fn upgrade_spotify_image_url(url: &str) -> String {
    url.replace("ab67616d00001e02", "ab67616d0000b273")
        .replace("ab67616d00004851", "ab67616d0000b273")
}

pub fn upgrade_apple_artwork_url(url: &str) -> String {
    for pat in ["100x100bb", "60x60bb", "30x30bb", "200x200bb", "300x300bb"] {
        if url.contains(pat) {
            return url.replace(pat, "1000x1000bb");
        }
    }
    url.to_string()
}

fn pick_best_itunes_url(items: &[ItunesItem], req: &ArtworkLookup) -> Option<String> {
    let want_title = normalize_cmp(&normalize_title(&req.title));
    let want_artist = normalize_cmp(&primary_artist(&req.artist));
    let want_album = req.album.as_deref().map(normalize_cmp).unwrap_or_default();

    let mut best: Option<(i32, String)> = None;
    for item in items {
        let Some(raw_url) = item
            .artwork_url_100
            .as_deref()
            .or(item.artwork_url_60.as_deref())
        else {
            continue;
        };
        let got_title = normalize_cmp(item.track_name.as_deref().unwrap_or(""));
        let got_artist = normalize_cmp(item.artist_name.as_deref().unwrap_or(""));
        let got_album = normalize_cmp(item.collection_name.as_deref().unwrap_or(""));

        let score = score_candidate(
            &want_title,
            &want_artist,
            &want_album,
            &got_title,
            &got_artist,
            &got_album,
        );
        if score >= 3 && best.as_ref().is_none_or(|(b, _)| score > *b) {
            best = Some((score, upgrade_apple_artwork_url(raw_url)));
        }
    }
    best.map(|(_, url)| url)
}

fn pick_best_spotify_url(items: Vec<SpotifyTrackItem>, req: &ArtworkLookup) -> Option<String> {
    let want_title = normalize_cmp(&normalize_title(&req.title));
    let want_artist = normalize_cmp(&primary_artist(&req.artist));
    let want_album = req.album.as_deref().map(normalize_cmp).unwrap_or_default();

    let mut best: Option<(i32, String)> = None;
    for item in items {
        let Some(img) = item.album.images.first() else {
            continue;
        };
        let got_title = normalize_cmp(&item.name);
        let got_artist = normalize_cmp(item.artists.first().map_or("", |a| a.name.as_str()));
        let got_album = normalize_cmp(&item.album.name);
        let score = score_candidate(
            &want_title,
            &want_artist,
            &want_album,
            &got_title,
            &got_artist,
            &got_album,
        );
        if score >= 3 && best.as_ref().is_none_or(|(b, _)| score > *b) {
            best = Some((score, upgrade_spotify_image_url(&img.url)));
        }
    }
    best.map(|(_, url)| url)
}

fn score_candidate(
    want_title: &str,
    want_artist: &str,
    want_album: &str,
    got_title: &str,
    got_artist: &str,
    got_album: &str,
) -> i32 {
    let mut score = 0;
    if !want_title.is_empty() && !got_title.is_empty() {
        if got_title == want_title {
            score += 4;
        } else if got_title.contains(want_title) || want_title.contains(got_title) {
            score += 2;
        }
    }
    if !want_artist.is_empty() && !got_artist.is_empty() {
        if got_artist == want_artist {
            score += 4;
        } else if got_artist.contains(want_artist) || want_artist.contains(got_artist) {
            score += 2;
        }
    }
    if !want_album.is_empty() && (got_album == want_album || got_album.contains(want_album)) {
        score += 1;
    }
    score
}

fn normalize_cmp(raw: &str) -> String {
    raw.to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Fetch `mpris:artUrl` (`file://` or `http(s)://`) and derive a high-contrast lyric palette.
pub async fn palette_from_artwork_url(client: &Client, url: &str) -> Option<LyricPalette> {
    fetch_artwork_data(client, url).await.map(|d| d.palette)
}

/// Quantize `img` into dominant colors and pick readable `text`, `highlight`, and `secondary`.
pub fn extract_palette(img: &DynamicImage) -> LyricPalette {
    let thumb = img.thumbnail(48, 48).to_rgb8();
    let samples: Vec<[f32; 3]> = thumb
        .pixels()
        .map(|p| {
            [
                p[0] as f32 / 255.0,
                p[1] as f32 / 255.0,
                p[2] as f32 / 255.0,
            ]
        })
        .collect();

    if samples.is_empty() {
        return LyricPalette::default();
    }

    let clusters = kmeans(&samples, 5, 8);
    let mut best_highlight: Option<(f32, [f32; 3])> = None;
    let mut best_secondary: Option<(f32, [f32; 3])> = None;

    for (rgb, count) in clusters {
        let (_h, s, l) = rgb_to_hsl(rgb);
        let weight = (count as f32).sqrt();
        // Score vivid mid-bright tones for active lyric highlight.
        let lum_penalty = if !(0.28..=0.82).contains(&l) {
            0.35
        } else {
            1.0
        };
        let hi_score = s * lum_penalty * weight;
        if best_highlight.as_ref().is_none_or(|(b, _)| hi_score > *b) {
            best_highlight = Some((hi_score, rgb));
        }

        let sec_score = (1.0 - (l - 0.62).abs()) * (0.4 + 0.6 * s) * weight;
        if best_secondary.as_ref().is_none_or(|(b, _)| sec_score > *b) {
            best_secondary = Some((sec_score, rgb));
        }
    }

    let raw_hi = best_highlight.map(|(_, c)| c).unwrap_or([0.91, 0.55, 0.35]);
    let raw_sec = best_secondary.map(|(_, c)| c).unwrap_or([0.65, 0.62, 0.58]);

    // When a cover is near-monochrome, give it one deliberate warm tungsten or cool slate tone
    // instead of washed-out grey-on-white or artificial neon hues.
    let (_, hi_sat, _) = rgb_to_hsl(raw_hi);
    let (hi_base, sec_base) = if hi_sat < 0.16 {
        if raw_hi[0] >= raw_hi[2] {
            ([0.92, 0.62, 0.36], [0.68, 0.61, 0.52])
        } else {
            ([0.48, 0.72, 0.96], [0.58, 0.66, 0.78])
        }
    } else {
        (boost_saturation(raw_hi, 0.28), boost_saturation(raw_sec, 0.18))
    };

    let highlight_rgb = ensure_min_luminance(hi_base, 0.54);
    let secondary_rgb = ensure_min_luminance(sec_base, 0.50);

    // Keep base lyric ink clean, readable, and gently warmed/cooled by the album world.
    let text_rgb = [
        0.82 + 0.18 * highlight_rgb[0],
        0.82 + 0.18 * highlight_rgb[1],
        0.82 + 0.18 * highlight_rgb[2],
    ];

    LyricPalette {
        text: to_rgb(text_rgb),
        highlight: to_rgb(highlight_rgb),
        secondary: to_rgb(secondary_rgb),
    }
}

fn boost_saturation(rgb: [f32; 3], min_boost: f32) -> [f32; 3] {
    let luma = 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2];
    let scale = 1.0 + min_boost;
    [
        (luma + (rgb[0] - luma) * scale).clamp(0.0, 1.0),
        (luma + (rgb[1] - luma) * scale).clamp(0.0, 1.0),
        (luma + (rgb[2] - luma) * scale).clamp(0.0, 1.0),
    ]
}

fn kmeans(samples: &[[f32; 3]], k: usize, iters: usize) -> Vec<([f32; 3], usize)> {
    let step = (samples.len() / k.max(1)).max(1);
    let mut centroids: Vec<[f32; 3]> = samples.iter().step_by(step).take(k).copied().collect();
    if centroids.is_empty() {
        return Vec::new();
    }
    let mut counts = vec![0usize; centroids.len()];

    for _ in 0..iters {
        let mut sums = vec![[0.0f32; 3]; centroids.len()];
        counts.fill(0);
        for &px in samples {
            let mut best_idx = 0;
            let mut best_dist = f32::MAX;
            for (ci, c) in centroids.iter().enumerate() {
                let d = (px[0] - c[0]).powi(2) + (px[1] - c[1]).powi(2) + (px[2] - c[2]).powi(2);
                if d < best_dist {
                    best_dist = d;
                    best_idx = ci;
                }
            }
            sums[best_idx][0] += px[0];
            sums[best_idx][1] += px[1];
            sums[best_idx][2] += px[2];
            counts[best_idx] += 1;
        }
        for (ci, c) in centroids.iter_mut().enumerate() {
            if counts[ci] > 0 {
                let n = counts[ci] as f32;
                *c = [sums[ci][0] / n, sums[ci][1] / n, sums[ci][2] / n];
            }
        }
    }

    centroids.into_iter().zip(counts).collect()
}

fn rgb_to_hsl(rgb: [f32; 3]) -> (f32, f32, f32) {
    let max = rgb[0].max(rgb[1]).max(rgb[2]);
    let min = rgb[0].min(rgb[1]).min(rgb[2]);
    let l = (max + min) * 0.5;
    if (max - min).abs() < 1e-5 {
        return (0.0, 0.0, l);
    }
    let d = max - min;
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let h = if (max - rgb[0]).abs() < 1e-5 {
        (rgb[1] - rgb[2]) / d + if rgb[1] < rgb[2] { 6.0 } else { 0.0 }
    } else if (max - rgb[1]).abs() < 1e-5 {
        (rgb[2] - rgb[0]) / d + 2.0
    } else {
        (rgb[0] - rgb[1]) / d + 4.0
    };
    (h / 6.0, s, l)
}

fn ensure_min_luminance(rgb: [f32; 3], target_luma: f32) -> [f32; 3] {
    let luma = 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2];
    if luma >= target_luma {
        return rgb;
    }
    let blend = ((target_luma - luma) / (1.0 - luma).max(0.01)).clamp(0.0, 1.0);
    [
        rgb[0] + (1.0 - rgb[0]) * blend,
        rgb[1] + (1.0 - rgb[1]) * blend,
        rgb[2] + (1.0 - rgb[2]) * blend,
    ]
}

fn to_rgb(c: [f32; 3]) -> RgbColor {
    RgbColor::new(
        (c[0].clamp(0.0, 1.0) * 255.0).round() as u8,
        (c[1].clamp(0.0, 1.0) * 255.0).round() as u8,
        (c[2].clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageBuffer, Rgb};

    #[test]
    fn extracts_readable_highlight_from_cover() {
        let buf = ImageBuffer::from_fn(32, 32, |x, _| {
            if x < 16 {
                Rgb([220u8, 40, 110])
            } else {
                Rgb([15u8, 20, 45])
            }
        });
        let palette = extract_palette(&DynamicImage::ImageRgb8(buf));
        assert!(palette.text.r > 200 && palette.text.g > 200);
        assert!(palette.highlight.r > palette.highlight.g);
    }

    #[test]
    fn upgrades_apple_and_spotify_artwork_urls() {
        assert_eq!(
            upgrade_apple_artwork_url("https://is1-ssl.mzstatic.com/image/thumb/Music/v4/foo/100x100bb.jpg"),
            "https://is1-ssl.mzstatic.com/image/thumb/Music/v4/foo/1000x1000bb.jpg"
        );
        assert_eq!(
            upgrade_spotify_image_url("https://i.scdn.co/image/ab67616d00001e02abcd"),
            "https://i.scdn.co/image/ab67616d0000b273abcd"
        );
        assert_eq!(
            extract_spotify_track_id(Some("spotify:track:4cOdK2wGLETKBW3PvgPWqT"), None).as_deref(),
            Some("4cOdK2wGLETKBW3PvgPWqT")
        );
    }

    #[test]
    fn selects_best_itunes_artwork_match() {
        let req = ArtworkLookup {
            title: "Blinding Lights (Remastered)".into(),
            artist: "The Weeknd".into(),
            album: Some("After Hours".into()),
            mpris_art_url: None,
            track_id: None,
        };
        let items = vec![
            ItunesItem {
                track_name: Some("Blinding Lights (Karaoke)".into()),
                artist_name: Some("Cover Band".into()),
                collection_name: Some("Karaoke Hits".into()),
                artwork_url_100: Some("https://is1-ssl.mzstatic.com/wrong/100x100bb.jpg".into()),
                artwork_url_60: None,
            },
            ItunesItem {
                track_name: Some("Blinding Lights".into()),
                artist_name: Some("The Weeknd".into()),
                collection_name: Some("After Hours".into()),
                artwork_url_100: Some("https://is1-ssl.mzstatic.com/right/100x100bb.jpg".into()),
                artwork_url_60: None,
            },
        ];
        assert_eq!(
            pick_best_itunes_url(&items, &req).as_deref(),
            Some("https://is1-ssl.mzstatic.com/right/1000x1000bb.jpg")
        );
    }

    #[test]
    fn blocks_ssrf_and_unsafe_local_art_paths() {
        for blocked in [
            "http://127.0.0.1/art.png",
            "http://169.254.169.254/latest/meta-data/",
            "http://10.0.0.1/art.png",
            "http://[::1]/art.png",
            "http://[::ffff:127.0.0.1]/art.png",
            "http://metadata.google.internal/computeMetadata/v1/",
            "http://localhost:8080/art.png",
            "http://internal-service/art.png",
            "https://user:pass@i.scdn.co/image/123",
        ] {
            let url = Url::parse(blocked).expect("valid URL syntax");
            assert!(
                validate_remote_artwork_url(&url).is_none(),
                "expected blocked SSRF target: {blocked}"
            );
        }

        let allowed = Url::parse("https://i.scdn.co/image/ab67616d0000b273abcd").unwrap();
        assert_eq!(validate_remote_artwork_url(&allowed), Some(("i.scdn.co", 443)));

        #[cfg(not(target_os = "windows"))]
        {
            assert!(!is_safe_local_art_path(Path::new("/etc/passwd")));
            assert!(!is_safe_local_art_path(Path::new("/proc/self/environ")));
            assert!(!is_safe_local_art_path(Path::new("/home/user/.ssh/id_rsa")));
            assert!(is_safe_local_art_path(Path::new("/tmp/verselyr-cover.jpg")));
        }
        #[cfg(target_os = "windows")]
        {
            assert!(!is_safe_local_art_path(Path::new(r"C:\Windows\System32\drivers\etc\hosts")));
            let ssh_art = std::env::temp_dir().join(".SSH").join("id_rsa");
            assert!(!is_safe_local_art_path(&ssh_art));
            let safe_art = std::env::temp_dir().join("verselyr-cover.jpg");
            assert!(is_safe_local_art_path(&safe_art));
        }
    }
}
