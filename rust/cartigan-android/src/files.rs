//! Preferences and the library index on disk.

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::{fs, thread};

use cartigan_core::game::Game;
use cartigan_core::user_systems::UserSystems;
use cartigan_ui::finds::Finds;
use cartigan_ui::prefs::Prefs;
use cartigan_ui::trophies::{Account, Secret};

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
        self.read("prefs.json", Prefs::parse).unwrap_or_default()
    }
    pub fn save_prefs(&self, json: &str) -> io::Result<()> {
        self.write("prefs.json", json.as_bytes())
    }

    /// Keeps the choices that a backup is about to replace.
    pub fn keep_replaced(&self, json: &str) -> io::Result<()> {
        self.write("prefs.replaced.json", json.as_bytes())
    }

    /// The light that is being tried, see [`crate::trial::Trial`].
    pub fn light(&self) -> Option<String> {
        fs::read_to_string(self.root.join("light.txt")).ok()
    }
    pub fn save_light(&self, note: Option<&str>) -> io::Result<()> {
        match note {
            Some(note) => self.write("light.txt", note.as_bytes()),
            None => fs::remove_file(self.root.join("light.txt")),
        }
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

    pub fn has_art(&self, file: &str) -> bool {
        self.art().join(file).is_file()
    }

    /// Removes pictures by name. Anything that isn't a plain name stays.
    pub fn drop_art(&self, files: &[String]) {
        for file in files.iter().filter(|file| !file.contains(['/', '\\'])) {
            let _ = fs::remove_file(self.art().join(file));
        }
    }

    /// Removes what no game uses, such as samples from a page that never closed.
    pub fn sweep_art(&self, used: impl Fn(&str) -> bool) {
        let names = fs::read_dir(self.art()).into_iter().flatten().flatten();
        let names = names.map(|entry| entry.file_name().to_string_lossy().into_owned());
        let unused: Vec<String> = names.filter(|name| !used(name)).collect();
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
        files.save_grid_key(Some(&key)).unwrap();
        assert_eq!(files.grid_key(), Some(key));
        files.save_grid_key(None).unwrap();
        assert_eq!(files.grid_key(), None);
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
