//! Preferences and the library index on disk.

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::{fs, thread};

use cartigan_core::game::Game;
use cartigan_core::user_systems::UserSystems;
use cartigan_ui::prefs::Prefs;

pub struct Files {
    root: PathBuf,
}

impl Files {
    pub fn new(root: &str) -> Self {
        Self { root: root.into() }
    }

    /// Replaces a file completely or not at all, so a sudden power loss never leaves half of it.
    fn write(&self, name: &str, bytes: &[u8]) -> io::Result<()> {
        let next = self.root.join(format!("{name}.{:?}.next", thread::current().id()));
        let mut file = fs::File::create(&next)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::rename(next, self.root.join(name))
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

    pub fn user_systems(&self) -> UserSystems {
        UserSystems::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_and_survives_damage() {
        let root = std::env::temp_dir().join(format!("cartigan-files-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let files = Files::new(root.to_str().unwrap());
        assert_eq!(files.prefs(), Prefs::default());
        assert!(files.games().is_none());

        let prefs = Prefs { columns: 5, ..Prefs::default() };
        files.save_prefs(&prefs.to_json()).unwrap();
        assert_eq!(files.prefs().columns, 5);
        let game = Game { id: "rom-1".into(), title: "One".into(), ..Game::default() };
        files.save_games(std::slice::from_ref(&game)).unwrap();
        assert_eq!(files.games(), Some(vec![game]));

        fs::write(root.join("prefs.json"), "{\"columns\":").unwrap();
        assert_eq!(files.prefs(), Prefs::default());
        assert_eq!(fs::read_to_string(root.join("prefs.json.damaged")).unwrap(), "{\"columns\":");
        fs::remove_dir_all(root).unwrap();
    }
}
