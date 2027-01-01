//! Preferences and the library index on disk.

use std::collections::HashSet;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::{fs, thread};

use cartigan_core::game::Game;
use cartigan_core::user_systems::UserSystems;
use cartigan_ui::finds::Finds;
use cartigan_ui::over;
use cartigan_ui::prefs::Prefs;
use cartigan_ui::trophies::{Account, Secret};

/// The folder with the choices from before each update, and how many of them stay.
const KEPT: &str = "before-updates";
const COPIES: usize = 5;
const UNDO: &str = "prefs.before-going-back.json";
/// There while the choices to go back to are from Rescue.java. The next update doesn't end those.
const RESCUED: &str = "rescued";

pub struct Files {
    root: PathBuf,
    /// A folder that no backup and no move to another device copies.
    secrets: PathBuf,
}

impl Files {
    pub fn new(root: &str, secrets: &str) -> Self {
        let files = Self { root: root.into(), secrets: secrets.into() };
        let _ = fs::create_dir_all(files.art());
        files
    }

    /// Replaces a file completely or not at all, so a sudden power loss never leaves half of it.
    fn write(&self, name: &str, bytes: &[u8]) -> io::Result<()> {
        replace(&self.root, name, bytes)
    }

    /// A damaged file is kept beside the new one instead of being overwritten.
    fn read<T>(&self, name: &str, parse: impl Fn(&str) -> Option<T>) -> Option<T> {
        let path: &Path = &self.root.join(name);
        let parsed = fs::read_to_string(path).ok().as_deref().and_then(parse);
        if parsed.is_none() && path.exists() {
            let _ = fs::rename(path, self.root.join(format!("{name}.damaged")));
        }
        parsed
    }

    pub fn prefs(&self) -> Prefs {
        self.read("prefs.json", |text| {
            let (prefs, migrated) = Prefs::parse_migrating(text)?;
            if migrated {
                // If saving fails, the same migration runs again at the next start.
                let _ = self.save_prefs(&prefs.to_json());
            }
            Some(prefs)
        })
        .unwrap_or_default()
    }
    pub fn save_prefs(&self, json: &str) -> io::Result<()> {
        self.write("prefs.json", json.as_bytes())
    }

    /// Tells the keyboard and the quick menu, which run without this library, how Cartigan looks.
    /// They have their usual colors without it.
    pub fn keep_over(&self, prefs: &Prefs) {
        let _ = self.write(over::FILE, over::text(prefs).as_bytes());
    }

    /// Keeps the choices that a backup is about to replace.
    pub fn keep_replaced(&self, json: &str) -> io::Result<()> {
        self.write("prefs.replaced.json", json.as_bytes())
    }

    /// The choices from just before the player went back, until they undo it or the next update.
    pub fn undo(&self) -> Option<Prefs> {
        Prefs::parse(&fs::read_to_string(self.root.join(UNDO)).ok()?)
    }
    pub fn keep_undo(&self, json: &str) -> io::Result<()> {
        self.write(UNDO, json.as_bytes())
    }
    pub fn drop_undo(&self) {
        let _ = fs::remove_file(self.root.join(UNDO));
        let _ = fs::remove_file(self.root.join(RESCUED));
    }

    /// Copies the choices on the first start of a new version, before it can change them. Returns
    /// the day of the latest copy.
    pub fn keep_before(&self, version: &str, day: i64) -> Option<i64> {
        let seen = fs::read_to_string(self.root.join("version.txt")).ok();
        if seen.as_deref() != Some(version) {
            let text = fs::read_to_string(self.root.join("prefs.json")).ok();
            let good = text.filter(|text| Prefs::parse(text).is_some());
            let saved = good.is_none_or(|text| {
                let _ = fs::create_dir_all(self.root.join(KEPT));
                replace(&self.root.join(KEPT), &format!("{day}-{version}.json"), text.as_bytes())
                    .is_ok()
            });
            // Without a copy, the next start tries again.
            if saved {
                if fs::remove_file(self.root.join(RESCUED)).is_err() {
                    self.drop_undo();
                }
                let _ = self.write("version.txt", version.as_bytes());
            }
            for (_, old) in self.copies().iter().skip(COPIES) {
                let _ = fs::remove_file(old);
            }
        }
        self.copies().first().map(|(day, _)| *day)
    }

    /// The choices from before the last update.
    pub fn kept(&self) -> Option<Prefs> {
        Prefs::parse(&fs::read_to_string(&self.copies().first()?.1).ok()?)
    }

    /// The day and the path of every copy, the latest first.
    fn copies(&self) -> Vec<(i64, PathBuf)> {
        let mut all: Vec<((i64, u64), PathBuf)> = fs::read_dir(self.root.join(KEPT))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| {
                let name = entry.file_name().to_string_lossy().into_owned();
                let (day, version) = name.strip_suffix(".json")?.rsplit_once('-')?;
                Some(((day.parse().ok()?, version.parse().ok()?), entry.path()))
            })
            .collect();
        // By version, because a clock can be wrong.
        all.sort_by_key(|((day, version), _)| std::cmp::Reverse((*version, *day)));
        all.into_iter().map(|((day, _), path)| (day, path)).collect()
    }

    pub fn games(&self) -> Option<Vec<Game>> {
        self.read("library.json", |text| serde_json::from_str(text).ok())
    }
    pub fn save_games(&self, games: &[Game]) -> io::Result<()> {
        self.write("library.json", &serde_json::to_vec(games)?)
    }

    /// The RetroAchievements account. It is in no other file, so no backup can have it.
    pub fn account(&self) -> Option<Account> {
        Account::parse(&fs::read_to_string(self.secrets.join("account.json")).ok()?)
    }
    pub fn save_account(&self, account: Option<&Account>) -> io::Result<()> {
        if let Some(account) = account {
            return replace(&self.secrets, "account.json", account.to_json().as_bytes());
        }
        self.forget("account.json")
    }

    /// Removes the Steam account that versions up to 0.37 kept, with its key.
    pub fn forget_steam(&self) {
        let _ = self.forget("steam.json");
    }

    /// The key for SteamGridDB, kept like the account.
    pub fn grid_key(&self) -> Option<Secret> {
        let key = fs::read_to_string(self.secrets.join("steamgriddb.txt")).ok()?;
        (!key.is_empty()).then_some(Secret(key))
    }
    pub fn save_grid_key(&self, key: Option<&Secret>) -> io::Result<()> {
        match key {
            Some(key) => replace(&self.secrets, "steamgriddb.txt", key.0.as_bytes()),
            None => self.forget("steamgriddb.txt"),
        }
    }

    /// The ID and the secret for IGDB. Without the secret there is nothing to keep yet.
    pub fn igdb(&self) -> Option<Account> {
        Account::parse(&fs::read_to_string(self.secrets.join("igdb.json")).ok()?)
    }
    pub fn save_igdb(&self, account: Option<&Account>) -> io::Result<()> {
        match account.filter(|account| !account.key.is_empty()) {
            Some(account) => replace(&self.secrets, "igdb.json", account.to_json().as_bytes()),
            None => self.forget("igdb.json"),
        }
    }

    /// Removes a secret, and also what a sudden power loss may have left of it.
    fn forget(&self, name: &str) -> io::Result<()> {
        for entry in fs::read_dir(&self.secrets)? {
            let entry = entry?;
            if entry.file_name().to_string_lossy().starts_with(name) {
                fs::remove_file(entry.path())?;
            }
        }
        Ok(())
    }

    fn art(&self) -> PathBuf {
        self.root.join("art")
    }

    pub fn art_root(&self) -> String {
        format!("file://{}/", self.art().display())
    }

    pub fn finds(&self) -> Finds {
        self.read("finds.json", |text| serde_json::from_str(text).ok()).unwrap_or_default()
    }
    pub fn save_finds(&self, finds: &Finds) -> io::Result<()> {
        self.write("finds.json", &serde_json::to_vec(finds)?)
    }

    /// The names of all pictures and videos that are there.
    pub fn all_art(&self) -> HashSet<String> {
        let names = fs::read_dir(self.art()).into_iter().flatten().flatten();
        names.map(|entry| entry.file_name().to_string_lossy().into_owned()).collect()
    }

    /// Removes pictures by name. Anything that isn't a plain name stays.
    pub fn drop_art(&self, files: &[String]) {
        for file in files.iter().filter(|file| !file.contains(['/', '\\'])) {
            let _ = fs::remove_file(self.art().join(file));
        }
    }

    /// Removes what no game uses, such as samples from a page that never closed.
    pub fn sweep_art(&self, used: impl Fn(&str) -> bool) {
        let unused: Vec<String> = self.all_art().into_iter().filter(|name| !used(name)).collect();
        self.drop_art(&unused);
    }

    pub fn user_systems(&self) -> UserSystems {
        UserSystems::default()
    }
}

fn replace(folder: &Path, name: &str, bytes: &[u8]) -> io::Result<()> {
    let next = folder.join(format!("{name}.{:?}.next", thread::current().id()));
    let write = || {
        let mut file = fs::File::create(&next)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::rename(&next, folder.join(name))
    };
    write().inspect_err(|_| drop(fs::remove_file(&next)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_update_keeps_the_choices_from_before_it() {
        let root = std::env::temp_dir().join(format!("cartigan-kept-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let files = Files::new(root.to_str().unwrap(), root.to_str().unwrap());
        // A new device has nothing to keep.
        assert_eq!(files.keep_before("7", 100), None);
        assert_eq!(files.kept(), None);
        let save = |columns| {
            files.save_prefs(&Prefs { columns, ..Prefs::default() }.to_json()).unwrap();
        };
        save(3);
        assert_eq!(files.keep_before("7", 101), None, "the same version");
        // The day is before 1970 while the clock isn't set.
        assert_eq!(files.keep_before("8", -2), Some(-2));
        save(5);
        assert_eq!(files.keep_before("8", 103), Some(-2));
        assert_eq!(files.kept().unwrap().columns, 3);
        assert_eq!(files.keep_before("10", 104), Some(104));
        assert_eq!(files.kept().unwrap().columns, 5);
        // An update ends going back, but not after Rescue.java did it.
        files.keep_undo(&Prefs { columns: 6, ..Prefs::default() }.to_json()).unwrap();
        fs::write(root.join(RESCUED), "").unwrap();
        // Damaged choices are no copy, and the good ones stay.
        fs::write(root.join("prefs.json"), "{").unwrap();
        assert_eq!(files.keep_before("11", 105), Some(104));
        assert_eq!(files.undo().unwrap().columns, 6);
        save(4);
        for version in 12..20 {
            files.keep_before(&version.to_string(), 106);
        }
        assert_eq!(files.undo(), None, "the update after that does");
        assert_eq!(files.copies().len(), COPIES);
        assert_eq!(files.kept().unwrap().columns, 4);
        files.keep_undo(&Prefs { columns: 6, ..Prefs::default() }.to_json()).unwrap();
        files.keep_before("19", 107);
        assert_eq!(files.undo().unwrap().columns, 6);
        files.keep_before("20", 107);
        assert_eq!(files.undo(), None, "it belongs to the update before");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn loading_saves_the_nightdrive_migration_once() {
        use cartigan_ui::prefs::Face;
        let root = std::env::temp_dir().join(format!("cartigan-nightdrive-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let files = Files::new(root.to_str().unwrap(), root.to_str().unwrap());
        fs::write(
            root.join("prefs.json"),
            r#"{"lookVersion":6,"outfit":"Nightdrive","face":"Carousel"}"#,
        )
        .unwrap();
        files.keep_before("7", 100);
        assert_eq!(files.prefs().face, Face::Tiles);
        let backup = fs::read_to_string(&files.copies()[0].1).unwrap();
        assert!(backup.contains("Carousel"));
        let text = fs::read_to_string(root.join("prefs.json")).unwrap();
        let saved: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(saved["face"], "Tiles");
        assert_eq!(saved["lookVersion"], 7);
        assert_eq!(files.prefs().face, Face::Tiles);
        assert_eq!(fs::read_to_string(root.join("prefs.json")).unwrap(), text);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn saves_and_survives_damage() {
        let root = std::env::temp_dir().join(format!("cartigan-files-{}", std::process::id()));
        let secrets = root.join("secrets");
        fs::create_dir_all(&secrets).unwrap();
        let files = Files::new(root.to_str().unwrap(), secrets.to_str().unwrap());
        assert_eq!(files.prefs(), Prefs::default());
        assert!(files.games().is_none());

        let prefs = Prefs { columns: 5, ..Prefs::default() };
        files.save_prefs(&prefs.to_json()).unwrap();
        assert_eq!(files.prefs().columns, 5);
        let game = Game { id: "rom-1".into(), title: "One".into(), ..Game::default() };
        files.save_games(std::slice::from_ref(&game)).unwrap();
        assert_eq!(files.games(), Some(vec![game]));

        let account = Account { user: "a".into(), key: "b".into() };
        files.save_account(Some(&account)).unwrap();
        assert_eq!(files.account(), Some(account));
        fs::write(secrets.join("account.json.1.next"), "b").unwrap();
        files.save_account(None).unwrap();
        files.save_account(None).unwrap();
        assert_eq!(fs::read_dir(&secrets).unwrap().count(), 0);
        assert_eq!(files.account(), None);
        let key = Secret("k".into());
        fs::write(secrets.join("steam.json"), "old").unwrap();
        fs::write(secrets.join("steam.json.1.next"), "old").unwrap();
        files.forget_steam();
        assert_eq!(fs::read_dir(&secrets).unwrap().count(), 0);
        files.save_grid_key(Some(&key)).unwrap();
        assert_eq!(files.grid_key(), Some(key));
        files.save_grid_key(None).unwrap();
        assert_eq!(files.grid_key(), None);
        let igdb = Account { user: "id".into(), key: "s".into() };
        files.save_igdb(Some(&igdb)).unwrap();
        assert_eq!(files.igdb().as_ref(), Some(&igdb));
        files.save_igdb(Some(&Account { key: String::new(), ..igdb })).unwrap();
        assert_eq!(files.igdb(), None);
        for name in ["used.webp", "try-1-0.webp"] {
            fs::write(root.join("art").join(name), "x").unwrap();
        }
        files.sweep_art(|name| name == "used.webp");
        files.drop_art(&["../library.json".into()]);
        let left: Vec<_> = fs::read_dir(root.join("art")).unwrap().flatten().collect();
        assert_eq!(left.len(), 1);
        assert_eq!(files.finds(), Finds::new());

        fs::write(root.join("prefs.json"), "{\"columns\":").unwrap();
        assert_eq!(files.prefs(), Prefs::default());
        assert_eq!(fs::read_to_string(root.join("prefs.json.damaged")).unwrap(), "{\"columns\":");
        fs::remove_dir_all(root).unwrap();
    }
}
