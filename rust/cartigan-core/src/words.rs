//! Words that finish or mend what is being typed. Nothing that the player types is kept.

use std::sync::OnceLock;

/// The most common words of English, the most common first. See `data/LICENSE.txt`.
const ENGLISH: &str = include_str!("../data/words-en.txt");
/// Suggestions at a time.
pub const MOST: usize = 3;
/// Longer than any word that somebody would type.
const LONGEST: usize = 24;

struct Entry {
    word: &'static str,
    /// In small letters and without apostrophes, so "dont" finds "don't".
    plain: Vec<u8>,
}

fn entries() -> &'static [Entry] {
    static ENTRIES: OnceLock<Vec<Entry>> = OnceLock::new();
    ENTRIES.get_or_init(|| {
        let words = ENGLISH.lines().filter(|word| !word.is_empty());
        words.map(|word| Entry { word, plain: plain(word) }).collect()
    })
}

fn plain(word: &str) -> Vec<u8> {
    word.to_lowercase().bytes().filter(|b| *b != b'\'').collect()
}

fn in_word(c: char) -> bool {
    c.is_alphanumeric() || c == '\'' || c == '’'
}

/// The unfinished word at the end of a text. A quote mark before it isn't part of it.
pub fn fragment(text: &str) -> &str {
    let letters = text.char_indices().rev().take_while(|(_, c)| in_word(*c));
    let word = &text[letters.last().map_or(text.len(), |(at, _)| at)..];
    word.trim_start_matches(['\'', '’'])
}

/// Up to three words for an unfinished one, the likeliest first, in its own capitals.
pub fn suggest(part: &str) -> Vec<String> {
    let part = &part.replace('’', "'");
    let (typed, open) = (plain(part), part.ends_with('\''));
    let letters = typed.iter().all(u8::is_ascii_alphabetic);
    if typed.len() < 2 || typed.len() > LONGEST || !letters {
        return Vec::new();
    }
    let all = entries();
    let known = all.iter().any(|entry| entry.word.eq_ignore_ascii_case(part));
    // A slip is this much less likely than an unfinished word that is as common.
    const SLIP: usize = 16;
    let mends = if known || typed.len() < 3 { 0 } else { 1 + usize::from(typed.len() > 5) };
    let mut found: Vec<(usize, &str)> = Vec::new();
    for (place, entry) in all.iter().enumerate() {
        let far = if entry.plain.starts_with(&typed) {
            1
        } else {
            match slips(&typed, &entry.plain) {
                Some(many) if many <= mends => SLIP.pow(many as u32),
                _ => continue,
            }
        };
        // After an apostrophe only words that have one there, or it could be the end of a quote.
        let fits = !open || entry.word.to_lowercase().starts_with(&part.to_lowercase());
        if fits && !entry.word.eq_ignore_ascii_case(part) {
            found.push(((place + 1) * far, entry.word));
        }
    }
    found.sort_unstable();
    found.truncate(MOST);
    found.into_iter().map(|(_, word)| dress(word, part)).collect()
}

/// How many letters are wrong, missing, too many or in each other's place, if it is no more than two.
/// The first one is right, because it nearly always is, or it changed
/// places with the second.
fn slips(typed: &[u8], word: &[u8]) -> Option<usize> {
    let begins =
        typed.first() == word.first() || typed.len() > 1 && word.starts_with(&[typed[1], typed[0]]);
    if !begins || typed.len().abs_diff(word.len()) > 2 {
        return None;
    }
    // The last three lines of a table with one line for each typed letter.
    let mut lines = [[0; LONGEST + 4]; 3];
    lines[1] = std::array::from_fn(|column| column);
    for (row, a) in typed.iter().enumerate() {
        lines[2][0] = row + 1;
        for (column, b) in word.iter().enumerate() {
            let mut best = lines[1][column] + usize::from(a != b);
            best = best.min(lines[1][column + 1] + 1).min(lines[2][column] + 1);
            if row > 0 && column > 0 && typed[row - 1] == *b && word[column - 1] == *a {
                best = best.min(lines[0][column - 1] + 1);
            }
            lines[2][column + 1] = best;
        }
        lines.rotate_left(1);
    }
    Some(lines[1][word.len()]).filter(|many| *many <= 2)
}

/// Gives a word the capitals of what was typed.
fn dress(word: &str, part: &str) -> String {
    let large = part.chars().filter(|c| c.is_uppercase()).count();
    let letters = part.chars().filter(|c| c.is_alphabetic()).count();
    let mut word = word.chars();
    match word.next() {
        Some(first) if large == letters && large > 1 => {
            first.to_uppercase().chain(word.flat_map(char::to_uppercase)).collect()
        }
        Some(first) if part.starts_with(char::is_uppercase) => {
            first.to_uppercase().chain(word).collect()
        }
        Some(first) => std::iter::once(first).chain(word).collect(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_finishes_words() {
        assert_eq!(suggest("becau")[0], "because");
        assert_eq!(suggest("Tomo")[0], "Tomorrow");
        assert_eq!(suggest("THI")[0], "THIS");
        assert!(suggest("lond").contains(&"London".to_owned()));
        assert!(suggest("dont").contains(&"don't".to_owned()));
        assert!(suggest("don’").contains(&"don't".to_owned()));
    }

    #[test]
    fn it_mends_slips() {
        for (typed, meant) in [
            ("teh", "the"),
            ("hte", "the"),
            ("becuase", "because"),
            ("freind", "friend"),
            ("tommorow", "tomorrow"),
            ("definately", "definitely"),
            ("keybord", "keyboard"),
        ] {
            assert!(suggest(typed).contains(&meant.to_owned()), "{typed}: {:?}", suggest(typed));
        }
    }

    #[test]
    fn it_stays_quiet_where_it_can_not_help() {
        for part in ["", "a", "é", "x1", "naïv", "...", "dogs'", "qqqqqq", &"a".repeat(900)] {
            assert!(suggest(part).is_empty(), "{part}: {:?}", suggest(part));
        }
    }

    #[test]
    fn it_finds_the_unfinished_word() {
        for (text, part) in [
            ("say hel", "hel"),
            ("say ", ""),
            ("", ""),
            ("ça dé", "dé"),
            ("(don't", "don't"),
            ("'hel", "hel"),
            ("'", ""),
        ] {
            assert_eq!(fragment(text), part);
        }
    }

    #[test]
    fn the_list_is_sound() {
        let words = entries();
        assert!(words.len() > 20_000);
        assert!(words.iter().all(|entry| entry.plain.iter().all(u8::is_ascii_lowercase)));
    }
}
