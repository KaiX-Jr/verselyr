use regex::Regex;
use std::sync::OnceLock;

struct TitlePatterns {
    soundtrack: Regex,
    edition: Regex,
    suffix: Regex,
    spaces: Regex,
}

fn patterns() -> &'static TitlePatterns {
    static PATTERNS: OnceLock<TitlePatterns> = OnceLock::new();
    PATTERNS.get_or_init(|| TitlePatterns {
        soundtrack: Regex::new(r"(?i)\((from|theme from|music from)[^)]*\)").unwrap(),
        edition: Regex::new(
            r"(?i)\((\d{4} )?(re-?master(ed)?|deluxe|bonus|explicit|single|album|radio)[^)]*\)",
        )
        .unwrap(),
        suffix: Regex::new(
            r"(?i)\s-\s.*(remix|version|edit|mix|remaster|acoustic|live|instrumental).*$",
        )
        .unwrap(),
        spaces: Regex::new(r"\s+").unwrap(),
    })
}

/// Strip soundtrack/remaster/edition suffixes to improve lyric provider hit rate.
pub fn normalize_title(raw: &str) -> String {
    let p = patterns();
    let s = p.soundtrack.replace_all(raw, "");
    let s = p.edition.replace_all(&s, "");
    let s = p.suffix.replace_all(&s, "");
    p.spaces.replace_all(s.trim(), " ").into_owned()
}

/// Remove presentation labels without collapsing live, acoustic, remix or edit
/// versions into the studio recording.
pub(crate) fn recording_title(raw: &str) -> String {
    static LABELS: OnceLock<Regex> = OnceLock::new();
    let labels = LABELS.get_or_init(|| {
        Regex::new(
            r"(?i)[\[(](?:(?:[0-9]{4} )?re-?master(?:ed)?(?: [0-9]{4})?|official(?: music)? (?:video|audio)|lyrics?(?: video)?)[\])]",
        )
        .unwrap()
    });
    let title = labels.replace_all(raw, "");
    patterns().spaces.replace_all(title.trim(), " ").into_owned()
}

pub(crate) fn recording_title_key(raw: &str) -> String {
    let title = recording_title(raw);
    let words: Vec<_> = title
        .split(|c: char| c.is_whitespace() || matches!(c, '(' | ')' | '[' | ']' | '–' | '—' | '-'))
        .filter(|part| !part.is_empty())
        .collect();
    words.join(" ").to_lowercase()
}

pub(crate) fn recording_artist_key(raw: &str) -> String {
    let artist = raw.trim().to_lowercase();
    let artist = artist.strip_suffix(" - topic").unwrap_or(&artist);
    comparison_key(&primary_artist(artist))
}

pub(crate) fn comparison_key(raw: &str) -> String {
    raw.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// Normalize artist strings (taking primary artist if comma/feat separated).
pub fn primary_artist(raw: &str) -> String {
    let base = raw
        .split([',', ';'])
        .next()
        .unwrap_or(raw)
        .split(" feat.")
        .next()
        .unwrap_or(raw)
        .split(" ft.")
        .next()
        .unwrap_or(raw);
    patterns().spaces.replace_all(base.trim(), " ").into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_edition_and_remaster_tags() {
        assert_eq!(
            normalize_title("Blinding Lights (2020 Remastered)"),
            "Blinding Lights"
        );
        assert_eq!(
            normalize_title("Sunflower (From \"Spider-Man\")"),
            "Sunflower"
        );
        assert_eq!(
            normalize_title("Midnight City - Acoustic Version"),
            "Midnight City"
        );
    }

    #[test]
    fn extracts_primary_artist() {
        assert_eq!(primary_artist("Daft Punk, Pharrell Williams"), "Daft Punk");
        assert_eq!(primary_artist("The Weeknd feat. Daft Punk"), "The Weeknd");
    }

    #[test]
    fn retains_recording_qualifiers_while_removing_upload_labels() {
        assert_eq!(recording_title("Signal - Live (Official Video)"), "Signal - Live");
        assert_eq!(recording_title_key("Signal (2020 Remastered)"), "signal");
        assert_ne!(recording_title_key("Signal (Radio Edit)"), recording_title_key("Signal"));
        assert_eq!(recording_title_key("Signal (Live)"), recording_title_key("Signal - Live"));
        assert_eq!(recording_artist_key("Björk - Topic"), "björk");
    }
}
