//! The places that are asked for the games that the free collections don't have: RetroAchievements
//! and IGDB with the player's own account, small scans of GameTDB, and Steam's store.

use cartigan_core::scrape::{self, Names, Wanted, escaped};
use serde_json::Value;

use crate::app::App;
use crate::finds::region_of;

pub(crate) const MEDALS: &str = "https://retroachievements.org/API/";
const MEDAL_ART: &str = "https://media.retroachievements.org";
pub(crate) const IGDB: &str = "https://api.igdb.com/v4/games";
/// Gives a pass for IGDB in exchange for the ID and the secret of the player.
pub(crate) const PASS: &str = "https://id.twitch.tv/oauth2/token";
const IGDB_ART: &str = "https://images.igdb.com/igdb/image/upload/";
/// Where Steam's store looks for games by name. It needs no account.
const STORE: &str = "https://store.steampowered.com/api/storesearch/?l=english&cc=US&term=";
const DISCS: &str = "https://www.gametdb.com/wiitdb.txt?LANG=EN";
const CASES: &str = "https://art.gametdb.com/wii/cover/";
/// Pages that are asked for at most. The longest list, for Switch, has fewer.
const PAGES: usize = 60;
/// Achievements for games whose box nobody added have a stand-in with one of the first numbers.
const FIRST_PICTURE: u32 = 100;

/// Where a game is looked for after the free collections, in this order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Turn {
    Book,
    Listed(Site),
    Grids,
    Store,
    /// The last resort: a picture of its screen, if there is one.
    Screen,
}

/// A site that gives the whole list of a system, so it never learns which games the player has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Site {
    Medals,
    Igdb,
    /// Scans of GameTDB that are too small to come first.
    Small,
}

pub(crate) const TURNS: [Turn; 7] = [
    // It has nearly every game, and the box of the right country.
    Turn::Book,
    // Its covers are twice as large as those of RetroAchievements.
    Turn::Listed(Site::Igdb),
    Turn::Listed(Site::Medals),
    Turn::Grids,
    Turn::Store,
    Turn::Listed(Site::Small),
    Turn::Screen,
];

/// The server of ArcadeDB.
pub(crate) const CABINETS: &str = "adb.arcadeitalia.net";

/// Systems whose games go by the names of MAME.
pub(crate) fn in_arcade(system: &str) -> bool {
    system == "Arcade"
}

/// The question about an arcade game, by the name of its file.
pub(crate) fn cabinet(path: &str) -> Option<String> {
    let set = scrape::stem(path);
    let fits = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_';
    (!set.is_empty() && set.len() <= 20 && set.bytes().all(fits)).then(|| {
        format!("https://{CABINETS}/service_scraper.php?ajax=query_mame&lang=en&game_name={set}")
    })
}

/// Systems whose games are often on Steam as well, under the same name.
pub(crate) fn on_steam(system: &str) -> bool {
    use cartigan_core::systems::{PC, PEANUTS, VITA, XBOX_360};
    [PC, PEANUTS, "Switch", "Wii U", "PS3", VITA, XBOX_360].contains(&system)
}

impl Site {
    /// The address of a page of a system's list, or nothing after the last one. `full` says that
    /// the page before had as many games as fit.
    pub fn link(self, system: &str, page: usize, full: bool) -> Option<String> {
        match self {
            Self::Medals => {
                let number = scrape::medal_numbers(system).get(page)?;
                Some(format!("{MEDALS}API_GetGameList.php?i={number}"))
            }
            Self::Igdb => {
                let numbers = platforms(system)?;
                let from = page * scrape::PAGE;
                (page < PAGES && (page == 0 || full)).then(|| {
                    format!(
                        "{IGDB}?fields name,cover.image_id,alternative_names.name,summary,total_rating,\
                         total_rating_count,first_release_date,game_modes.name,\
                         screenshots.image_id,artworks.image_id; \
                         where platforms = ({numbers}) & cover != null; \
                         sort id asc; limit {}; offset {from};",
                        scrape::PAGE
                    )
                })
            }
            Self::Small => {
                (page == 0 && matches!(system, "Wii" | "GameCube")).then(|| DISCS.into())
            }
        }
    }

    /// The entry for a game in the pages of a list.
    pub fn find(self, system: &str, pages: &[Names], game: &mut Wanted) -> Option<String> {
        // Any page can have the very same title, and then nothing is guessed from another.
        pages.iter().for_each(|page| page.settle(game));
        let fits = |value: &&str| match (self, system) {
            // One list for both. The discs of the GameCube start with a letter of their own.
            (Self::Small, "GameCube") => value.len() == 6 && value.starts_with('G'),
            (Self::Small, _) => !(value.len() == 6 && value.starts_with('G')),
            _ => true,
        };
        let first = |page: &Names| {
            let all = page.all(game);
            all.into_iter().map(|(value, _)| value).find(fits).map(str::to_owned)
        };
        let mut found = pages.iter().filter_map(first);
        let one = found.next()?;
        // Guesses that lead to different games are worth nothing.
        (game.is_certain() || found.all(|other| other == one)).then_some(one)
    }
}

fn platforms(system: &str) -> Option<String> {
    let numbers: Vec<String> =
        scrape::igdb_numbers(system).iter().map(ToString::to_string).collect();
    (!numbers.is_empty()).then(|| numbers.join(","))
}

/// Asks IGDB for one game of a system, for the page where the player picks a cover.
pub(crate) fn igdb_search(system: &str, title: &str) -> Option<String> {
    let title: String = title.chars().filter(|c| !matches!(c, '"' | '\\' | ';')).collect();
    let numbers = platforms(system)?;
    Some(format!(
        "{IGDB}?search \"{title}\"; fields name,cover.image_id; \
         where platforms = ({numbers}) & cover != null; limit 4;"
    ))
}

/// A cover at IGDB. 528 by 704 pixels are the most that it cuts to this shape.
pub(crate) fn igdb_cover(picture: &str) -> String {
    format!("{IGDB_ART}t_cover_big_2x/{picture}.jpg")
}

/// A picture from a game at IGDB, or art for behind it.
pub(crate) fn igdb_wide(picture: &str) -> String {
    format!("{IGDB_ART}t_1080p/{picture}.jpg")
}

/// The first lines of an article, by its name in an address.
pub(crate) fn article(name: &str) -> String {
    format!("https://en.wikipedia.org/api/rest_v1/page/summary/{name}")
}

pub(crate) fn small_cover(id: &str) -> String {
    format!("{CASES}{}/{id}.png", region_of(id))
}

/// Asks RetroAchievements about a game, because its list has no pictures of boxes.
pub(crate) fn medal_question(number: &str) -> String {
    format!("{MEDALS}API_GetGame.php?i={number}")
}

/// The box of a game in the answer.
pub(crate) fn medal_cover(answer: &Value) -> Option<String> {
    let place = answer["ImageBoxArt"].as_str()?;
    let number = place.strip_prefix("/Images/")?.strip_suffix(".png")?;
    let real = number.bytes().all(|b| b.is_ascii_digit())
        && number.parse::<u32>().is_ok_and(|number| number >= FIRST_PICTURE);
    real.then(|| format!("{MEDAL_ART}{place}"))
}

pub(crate) fn store_search(title: &str) -> String {
    format!("{STORE}{}", escaped(title))
}

/// The number of the game with exactly this title in the store.
pub(crate) fn store_match(answer: &Value, title: &str) -> Option<u32> {
    let own = crate::finds::bare_key(title);
    let games = answer["items"].as_array()?;
    let named = |game: &&Value| {
        game["name"].as_str().is_some_and(|name| crate::finds::bare_key(name) == own)
    };
    u32::try_from(games.iter().find(named)?["id"].as_u64()?).ok()
}

/// The pass in the answer of [`PASS`].
pub(crate) fn pass_in(answer: &Value) -> Option<String> {
    let pass = answer["access_token"].as_str()?;
    let fits = !pass.is_empty() && pass.bytes().all(|b| b.is_ascii_alphanumeric());
    fits.then(|| pass.to_owned())
}

impl App {
    /// Whether a site can be asked at all.
    pub(crate) fn site_works(&self, site: Site) -> bool {
        let able = match site {
            Site::Medals => self.signed_in(),
            Site::Igdb => self.igdb_ready(),
            Site::Small => true,
        };
        able && !self.scraper.closed.contains(&site)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn only_real_pictures_count() {
        let art = |place: &str| medal_cover(&json!({ "ImageBoxArt": place }));
        assert_eq!(
            art("/Images/051872.png").as_deref(),
            Some("https://media.retroachievements.org/Images/051872.png")
        );
        assert_eq!(art("/Images/000002.png"), None);
        assert_eq!(art("/Images/../x.png"), None);
        assert_eq!(art("@evil.example/051872.png"), None);
    }

    #[test]
    fn a_list_ends_with_its_last_page() {
        assert!(Site::Medals.link("NES", 1, false).is_some());
        assert!(Site::Medals.link("NES", 2, true).is_none());
        assert!(Site::Igdb.link("Switch", 1, true).unwrap().ends_with("offset 500;"));
        assert!(Site::Igdb.link("Switch", 1, false).is_none());
        assert!(Site::Igdb.link("Switch", PAGES, true).is_none());
        assert!(Site::Igdb.link("PC", 0, false).is_none());
        assert!(Site::Small.link("SNES", 0, false).is_none());
        assert!(igdb_search("GBA", "A \"b\"; where").unwrap().contains("search \"A b where\";"));
    }

    #[test]
    fn a_disc_never_gets_the_cover_of_the_other_console() {
        let pages = [Names::titles("GNFE01 = Night Ferry\nRNFE01 = Night Ferry\n")];
        let find = |system| {
            Site::Small.find(system, &pages, &mut Wanted::new("Night Ferry.iso", "Night Ferry"))
        };
        assert_eq!(find("GameCube").as_deref(), Some("GNFE01"));
        assert_eq!(find("Wii").as_deref(), Some("RNFE01"));
        assert_eq!(small_cover("RNFP01"), "https://art.gametdb.com/wii/cover/EN/RNFP01.png");
    }

    #[test]
    fn guesses_must_agree() {
        let page = |names: &[(&str, &str)]| {
            let list: Vec<Value> = names
                .iter()
                .map(|(name, id)| json!({"name": name, "cover": {"image_id": id}}))
                .collect();
            Names::covers(&Value::Array(list)).0
        };
        let find = |pages: &[Names]| {
            Site::Igdb.find("Switch", pages, &mut Wanted::new("Night Ferry.nsp", "Night Ferry"))
        };
        let (one, two) = (("Night Ferry: Low Water", "a"), ("Night Ferry: High Water", "b"));
        assert_eq!(find(&[page(&[one])]).as_deref(), Some("a"));
        assert_eq!(find(&[page(&[one]), page(&[two])]), None);
        let real = ("Night Ferry", "c");
        assert_eq!(find(&[page(&[one]), page(&[real])]).as_deref(), Some("c"));
    }
}
