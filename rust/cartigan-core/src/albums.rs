//! Finds the cover of an album: what to ask MusicBrainz, and which of its answers is the album.
//! The pictures are in the Cover Art Archive, under the number that MusicBrainz gives an album.

use crate::scrape::escaped;

/// So many pictures are tried for an album, because not every edition has one.
const TRIES: usize = 3;

/// A name without what differs between two ways to write it: case, signs, spaces and "The".
fn bare(name: &str) -> String {
    let name = name.to_lowercase().replace('&', " and ");
    let name = name.trim().strip_prefix("the ").unwrap_or(name.trim());
    let letters: String = name.chars().filter(|c| c.is_alphanumeric()).collect();
    // A name such as "÷" has only signs.
    if letters.is_empty() { name.to_owned() } else { letters }
}

/// The title without a note at its end: "Waves (Deluxe Edition)" and "Waves [Disc 2]" are "Waves".
fn title(album: &str) -> &str {
    const NOTES: [&str; 12] = [
        "deluxe",
        "remaster",
        "edition",
        "disc",
        "cd",
        "bonus",
        "version",
        "expanded",
        "anniversary",
        "explicit",
        "reissue",
        "vinyl",
    ];
    let mut name = album.trim();
    while let Some(open) = name.rfind(['(', '[']) {
        let note = name[open..].to_lowercase();
        let known = note
            .split(|c: char| !c.is_alphabetic())
            .any(|word| NOTES.contains(&word) || word == "remastered");
        if open == 0 || !known || !name.ends_with([')', ']']) {
            break;
        }
        name = name[..open].trim_end();
    }
    name
}

/// The address that looks for an album, or `None` if its name or its artist is missing.
pub fn question(artist: &str, album: &str) -> Option<String> {
    let (artist, album) = (artist.trim(), title(album));
    if artist.is_empty() || album.is_empty() {
        return None;
    }
    let quoted = |text: &str| text.replace('\\', "\\\\").replace('"', "\\\"");
    let query = format!("releasegroup:\"{}\" AND artist:\"{}\"", quoted(album), quoted(artist));
    let query = escaped(&query);
    Some(format!("https://musicbrainz.org/ws/2/release-group/?fmt=json&limit=10&query={query}"))
}

/// Where the cover can be, the likeliest first. Empty if no answer is surely this album.
pub fn covers(answer: &str, artist: &str, album: &str) -> Vec<String> {
    let answer: serde_json::Value = serde_json::from_str(answer).unwrap_or_default();
    let (artist, whole, short) = (bare(artist), bare(album), bare(title(album)));
    let mut found = Vec::new();
    for group in answer["release-groups"].as_array().into_iter().flatten() {
        let (Some(id), Some(name)) = (group["id"].as_str(), group["title"].as_str()) else {
            continue;
        };
        let number = id.len() == 36 && id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-');
        let exact = bare(name) == whole;
        if !number || !(exact || bare(name) == short || bare(title(name)) == short) {
            continue;
        }
        let credits = group["artist-credit"].as_array().map(Vec::as_slice).unwrap_or_default();
        let mut all = String::new();
        let mut one = false;
        for credit in credits {
            let names = [&credit["name"], &credit["artist"]["name"]];
            one |= names.iter().any(|name| name.as_str().is_some_and(|name| bare(name) == artist));
            all += names[0].as_str().or(names[1].as_str()).unwrap_or_default();
            all += credit["joinphrase"].as_str().unwrap_or_default();
        }
        if !one && bare(&all) != artist {
            continue;
        }
        // A single often has the name of its album, and another cover.
        let kind = match group["primary-type"].as_str() {
            Some("Album") => 0,
            Some("EP") => 1,
            _ => 2,
        };
        found.push(((!exact, kind), id));
    }
    found.sort_by_key(|(order, _)| *order);
    let link = |id| format!("https://coverartarchive.org/release-group/{id}/front-1200");
    found.into_iter().take(TRIES).map(|(_, id)| link(id)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(number: u32, name: &str, artists: &[&str], kind: &str) -> serde_json::Value {
        let last = artists.len() - 1;
        let credits: Vec<_> = artists
            .iter()
            .enumerate()
            .map(|(at, name)| {
                let join = if at < last { " & " } else { "" };
                serde_json::json!({"name": name, "joinphrase": join, "artist": {"name": name}})
            })
            .collect();
        serde_json::json!({"id": format!("{number:08}-0000-4000-8000-000000000000"),
            "title": name, "primary-type": kind, "artist-credit": credits})
    }
    fn picked(groups: &[serde_json::Value], artist: &str, album: &str) -> Vec<u32> {
        let answer = serde_json::json!({"release-groups": groups}).to_string();
        let number = |link: String| {
            let id =
                link.strip_prefix("https://coverartarchive.org/release-group/").expect("a link");
            assert!(id.ends_with("/front-1200"));
            id[..8].parse().expect("a number")
        };
        covers(&answer, artist, album).into_iter().map(number).collect()
    }

    #[test]
    fn a_question_has_the_plain_name_of_the_album() {
        let ask = question("Sam \"S\" Lee", "Waves (Deluxe Edition) [Disc 2]").expect("a question");
        let query = ask.split("query=").nth(1).expect("a query");
        assert_eq!(
            query,
            "releasegroup%3A%22Waves%22%20AND%20artist%3A%22Sam%20%5C%22S%5C%22%20Lee%22"
        );
        assert_eq!((question("", "Waves"), question("Sam", " ")), (None, None));
        assert_eq!(title("Hello (Goodbye)"), "Hello (Goodbye)", "part of the name");
        assert_eq!(title("(Version)"), "(Version)");
    }

    #[test]
    fn only_the_same_album_by_the_same_artist_counts() {
        let all = [
            group(1, "Waves", &["Somebody Else"], "Album"),
            group(2, "Waves and Wind", &["The Shore"], "Album"),
            group(3, "Waves", &["The Shore"], "Single"),
            group(4, "Waves", &["The Shore"], "Album"),
        ];
        assert_eq!(picked(&all, "Shore", "waves"), [4, 3], "the album comes before its single");
        assert_eq!(picked(&all, "The Shore", "Waves (Remastered 2011)"), [4, 3]);
        assert_eq!(picked(&all, "Shore", "Wave"), [] as [u32; 0]);
        assert_eq!(picked(&all[..1], "The Shore", "Waves"), [] as [u32; 0]);
    }

    #[test]
    fn artists_who_made_it_together_count_alone_and_together() {
        let all = [group(5, "Duets", &["Ann", "Bo"], "Album")];
        for artist in ["Ann", "bo", "Ann & Bo", "Ann and Bo"] {
            assert_eq!(picked(&all, artist, "Duets"), [5], "{artist}");
        }
        assert_eq!(picked(&all, "Cy", "Duets"), [] as [u32; 0]);
    }

    #[test]
    fn a_strange_answer_finds_nothing() {
        for answer in ["", "null", "[]", r#"{"release-groups": 3}"#, r#"{"release-groups": [{}]}"#]
        {
            assert!(covers(answer, "Ann", "Duets").is_empty());
        }
        let odd = r#"{"release-groups": [{"id": "../../elsewhere", "title": "Duets",
            "artist-credit": [{"name": "Ann"}]}]}"#;
        assert!(covers(odd, "Ann", "Duets").is_empty());
    }
}
