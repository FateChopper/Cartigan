//! Preferences and the library index on disk.

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::{fs, thread};

use cartigan_core::game::Game;
use cartigan_core::user_systems::UserSystems;
use cartigan_ui::prefs::Prefs;
use cartigan_ui::trophies::Account;

pub struct Files {
    root: PathBuf,
    /// A folder that no backup and no move to another device copies.
    secrets: PathBuf,
}

impl Files {
    pub fn new(root: &str, secrets: &str) -> Self {
        Self { root: root.into(), secrets: secrets.into() }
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
        // Also what a sudden power loss may have left of it.
        for entry in fs::read_dir(&self.secrets)? {
            let entry = entry?;
            if entry.file_name().to_string_lossy().starts_with("account.json") {
                fs::remove_file(entry.path())?;
            }
        }
        Ok(())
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

        fs::write(root.join("prefs.json"), "{\"columns\":").unwrap();
        assert_eq!(files.prefs(), Prefs::default());
        assert_eq!(fs::read_to_string(root.join("prefs.json.damaged")).unwrap(), "{\"columns\":");
        fs::remove_dir_all(root).unwrap();
    }
}
