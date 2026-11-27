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
}

