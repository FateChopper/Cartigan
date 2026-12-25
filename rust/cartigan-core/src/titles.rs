//! Conservative ROM name cleanup for automatic searches. Never strips arbitrary suffixes.

use std::sync::LazyLock;

use regex::Regex;
use unicode_general_category::{GeneralCategory, get_general_category};
use unicode_normalization::UnicodeNormalization;

use crate::text::{len16, trim};

static TAG: LazyLock<Regex> = LazyLock::new(|| {
    const REGION: &str = "(?:USA|U[.]S[.]A[.]|Europe|Japan|World|Australia|Canada|Asia|Brazil|\
        China|Korea|Taiwan|Hong Kong|France|Germany|Spain|Italy|Netherlands|Portugal|Sweden|\
        United Kingdom|UK|U|J|E)";
    // Only known locale tags qualify. A trailing hyphenated edition or an unsupported tag
    // invalidates the whole language group.
    const LANGUAGE: &str = "(?:En(?:-(?:US|GB|AU))?|Fr(?:-(?:CA|FR))?|Es(?:-(?:ES|MX|419))?|\
        Pt(?:-(?:BR|PT))?|Zh(?:-(?:Hans|Hant|CN|TW|HK))?|De|It|Ja|Ko|Nl|Sv|No|Fi|Da|Ru|Pl|Cs|El|\
        Tr|Ar)";
    // The title ID and version that Switch dumps carry count too. R370 left them in.
    // Some short labels are also words, so these count only inside a list.
    let item = format!("(?:{LANGUAGE}|Hu|Th|Vi|Ro|He|Id|Ms)");
    Regex::new(&format!(
        r"(?i-u)\A(?:{REGION}(?: *, *{REGION})*|{LANGUAGE}|{item}(?: *, *{item})+|Rev(?:ision)?[.]? +(?:[a-z]|[0-9]+(?:[.][0-9]+)*[a-z]?)|(?:Disc|Disk|CD) +[0-9]+(?: +of +[0-9]+)?|[0-9a-f]{{16}}|v[0-9]+|!)\z"
    ))
    .expect("valid pattern")
});
static SPACES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\p{Z}_]+").expect("valid pattern"));
static UNSAFE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[/\\\x00-\x1f\x7f\u{2028}-\u{202e}\u{2066}-\u{2069}]").expect("valid pattern")
});
// A hyphen inside a word is part of the title.
static SUBTITLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r" \p{Pd} | ?:").expect("valid pattern"));

/// Moves a No-Intro or Redump sort article back to the front of the main title.
fn restore_article(name: &str) -> String {
    let end = SUBTITLE.find(name).map_or(name.len(), |m| m.start());
    let (title, rest) = name.split_at(end);
    let article = title
        .len()
        .checked_sub(5)
        .filter(|at| *at > 0 && title.get(*at..).is_some_and(|s| s.eq_ignore_ascii_case(", The")));
    match article {
        Some(at) => format!("The {}{rest}", trim(&title[..at])),
        None => name.to_owned(),
    }
}

/// A searchable title, or an empty string if the name isn't safe to search for.
pub fn clean(raw: &str) -> String {
    if raw.is_empty() || len16(raw) > 160 || UNSAFE.is_match(raw) {
        return String::new();
    }
    let spaced = SPACES.replace_all(raw, " ");
    let mut name = trim(&spaced);
    loop {
        let open = match name.chars().next_back() {
            Some(')') => '(',
            Some(']') => '[',
            _ => break,
        };
        let Some(start) = name.rfind(open) else { break };
        if !TAG.is_match(trim(&name[start + 1..name.len() - 1])) {
            break;
        }
        name = trim(&name[..start]);
    }
    let name = restore_article(name);
    if name == "." || name == ".." { String::new() } else { name }
}

/// The title ID of a Switch game, from the 16 digits in brackets in its file name.
pub fn switch_id(path: &str) -> Option<String> {
    let name = path.rsplit('/').next()?;
    let mut parts = name.split('[').skip(1).filter_map(|part| part.split_once(']'));
    let id = parts.find(|(id, _)| id.len() == 16 && id.bytes().all(|b| b.is_ascii_hexdigit()))?;
    Some(id.0.to_ascii_uppercase())
}

/// Comparison key for a title.
///
/// Keeps word boundaries, numbers, non-Latin diacritics and edition markers such as `+`, so two
/// titles match only when they are the same.
pub fn key(raw: &str) -> String {
    let mut out = String::new();
    let (mut latin, mut pending_space) = (false, false);
    for c in clean(raw).to_lowercase().nfd() {
        let category = get_general_category(c);
        if latin && category == GeneralCategory::NonspacingMark {
            continue;
        }
        latin = c.is_ascii_lowercase();
        if matches!(c, '®' | '™' | '’' | '\'' | '‘') {
            continue;
        }
        let separator = matches!(
            category,
            GeneralCategory::SpaceSeparator
                | GeneralCategory::LineSeparator
                | GeneralCategory::ParagraphSeparator
                | GeneralCategory::DashPunctuation
        );
        if separator || c == ':' || c == ',' {
            pending_space = !out.is_empty();
            continue;
        }
        if pending_space {
            out.push(' ');
        }
        pending_space = false;
        out.push(c);
    }
    out
}

/// The number of a disc in the name of its file, and the path without it, which is the same for
/// all discs of a game.
pub fn disc_of(path: &str) -> Option<(usize, String)> {
    static DISC: LazyLock<Regex> = LazyLock::new(|| {
        let tag = r"(?i)[ _]*[(\[](?:disc|disk|cd)[ _]*([0-9]{1,2})(?:[ _]+of[ _]+[0-9]+)?[)\]]";
        Regex::new(tag).expect("a valid pattern")
    });
    let number = DISC.captures_iter(path).last()?.get(1)?.as_str().parse().ok()?;
    Some((number, DISC.replace_all(path, "").to_lowercase()))
}

#[cfg(test)]
mod tests {
    use super::disc_of;

    #[test]
    fn discs_of_one_game_share_their_name() {
        let of = |path| disc_of(path).expect("a disc");
        let first = of("psx/Far Shore (USA) (Disc 1)/Far Shore (USA) (Disc 1).cue");
        assert_eq!(first, (1, "psx/far shore (usa)/far shore (usa).cue".into()));
        assert_eq!(of("psx/Far Shore (USA) (Disc 2)/Far Shore (USA) (Disc 2).cue").1, first.1);
        assert_eq!(of("a/Far_Shore_[CD2 of 3].iso"), (2, "a/far_shore.iso".into()));
        assert_ne!(of("psx/Far Shore (Europe) (Disc 1).cue").1, first.1);
        assert_eq!(disc_of("psx/Disc 2 Fever (USA).cue"), None);
        assert_eq!(disc_of("psx/Far Shore (USA).cue"), None);
    }
}
