//! Finds the cover image for a game among the files in its folder.

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;

use crate::text::len16;

const FORMATS: [&str; 4] = ["png", "webp", "jpg", "jpeg"];

/// The images of one folder. Prefers PNG, WebP, JPG, JPEG, then the lowest URI.
#[derive(Debug, Default)]
pub struct Covers {
    by_stem: HashMap<String, (usize, String)>,
}

fn rank(name: &str) -> Option<usize> {
    let file = name.rsplit(['/', '\\']).next()?;
    let (stem, extension) = file.rsplit_once('.')?;
    let extension = extension.to_lowercase();
    FORMATS.iter().position(|format| !stem.is_empty() && *format == extension)
}

fn stem(name: &str) -> String {
    match name.rfind('.') {
        Some(dot) if dot > 0 => name[..dot].to_lowercase(),
        _ => name.to_lowercase(),
    }
}

// Match only explicit language lists. A single word such as "(It)" could be part of the title,
// and a mixed list could name an edition.
static TERRITORY: LazyLock<Regex> = LazyLock::new(|| {
    const REGION: &str = "(?:usa|europe|world|japan|asia|australia|brazil|canada|china|france|\
        germany|italy|korea|spain|taiwan|united kingdom)";
    Regex::new(&format!(r"\A{REGION}(?:, ?{REGION}){{0,3}}\z")).expect("valid pattern")
});
static REVISION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\Arev(?:ision)?[.]? (?:[a-z]|[0-9]{1,3})\z").expect("valid pattern")
});
static LANGUAGES: LazyLock<Regex> = LazyLock::new(|| {
    const LANGUAGE: &str = "(?:en(?:-(?:us|gb|au))?|fr(?:-(?:ca|fr))?|es(?:-(?:es|mx|419))?|\
        pt(?:-(?:br|pt))?|zh(?:-(?:hans|hant|cn|tw|hk))?|de|it|ja|ko|nl|sv|no|fi|da|ru|pl|cs|el|\
        tr|ar|hu|th|vi|ro|he|id|ms)";
    Regex::new(&format!(r"\A{LANGUAGE}(?:, ?{LANGUAGE}){{1,19}}\z")).expect("valid pattern")
});

impl Covers {
    pub fn is_image(name: &str) -> bool {
        rank(name).is_some()
    }

    pub fn add(&mut self, name: &str, uri: &str) {
        let Some(rank) = rank(name) else { return };
        if uri.is_empty() {
            return;
        }
        let candidate = (rank, uri.to_owned());
        self.by_stem
            .entry(stem(name))
            .and_modify(|best| {
                if candidate < *best {
                    best.clone_from(&candidate);
                }
            })
            .or_insert(candidate);
    }

    /// The image with the game's name, or with its region, revision and languages removed.
    ///
    /// Never guesses between regional covers or drops a disc, edition or hack.
    pub fn find(&self, game_file: &str) -> Option<&str> {
        let lookup = |key: &str| self.by_stem.get(key).map(|(_, uri)| uri.as_str());
        if game_file.is_empty() || self.by_stem.is_empty() {
            return None;
        }
        let full = stem(game_file);
        if let Some(uri) = lookup(&full) {
            return Some(uri);
        }
        // Bound the extra work even if a document provider returns a very long name.
        if len16(&full) > 512 {
            return None;
        }
        let mut key = full.as_str();
        let mut unused = vec![&*TERRITORY, &*REVISION, &*LANGUAGES];
        while !unused.is_empty() {
            let open = match key.chars().next_back()? {
                ')' => '(',
                ']' => '[',
                _ => return None,
            };
            let start = key.rfind(open)?;
            let tag = &key[start + 1..key.len() - 1];
            if len16(tag) > 67 || !key[..start].ends_with(' ') {
                return None;
            }
            let kind = unused.iter().position(|pattern| pattern.is_match(tag))?;
            unused.remove(kind);
            key = crate::text::trim(&key[..start]);
            if key.is_empty() {
                return None;
            }
            if let Some(uri) = lookup(key) {
                return Some(uri);
            }
        }
        None
    }
}
