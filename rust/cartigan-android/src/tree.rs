//! The folders the player picked, seen as one library.

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{self, Read};

use cartigan_core::scan::{Document, Library};

/// What the platform must do for a scan.
pub trait Provider {
    /// Lists a folder as id, name and whether it is a folder. Fails rather than list half of it.
    fn list(&self, tree: &str, folder: &str) -> io::Result<Vec<Document>>;
    fn open(&self, uri: &str) -> io::Result<Box<dyn Read>>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tree {
    /// The link that grants access to the folder.
    pub uri: String,
    /// The folder's own document id.
    pub id: String,
    pub name: String,
}

impl Tree {
    /// Whether a document was found in this folder.
    pub fn holds(&self, uri: &str) -> bool {
        uri.strip_prefix(&self.uri).is_some_and(|rest| rest.starts_with("/document/"))
    }
}

/// Document id of the folder above all picked folders. No provider uses an empty id.
const TOP: &str = "";

pub struct Trees<'a> {
    provider: &'a dyn Provider,
    trees: Vec<Tree>,
    authority: String,
    /// Which tree a document was found in.
    owner: RefCell<HashMap<String, usize>>,
}

impl<'a> Trees<'a> {
    pub fn new(provider: &'a dyn Provider, trees: Vec<Tree>) -> Self {
        let authority = trees.first().and_then(|tree| tree.uri.strip_prefix("content://"));
        let authority = authority.and_then(|rest| rest.split('/').next()).unwrap_or_default();
        Self { provider, authority: authority.to_owned(), trees, owner: RefCell::default() }
    }
}

impl Library for Trees<'_> {
    fn authority(&self) -> &str {
        &self.authority
    }

    fn root(&self) -> Document {
        Document { id: TOP.into(), name: String::new(), is_folder: true }
    }

    fn list(&self, folder: &str) -> io::Result<Vec<Document>> {
        let mut owner = self.owner.borrow_mut();
        if folder == TOP {
            return Ok(self
                .trees
                .iter()
                .enumerate()
                .map(|(index, tree)| {
                    owner.insert(tree.id.clone(), index);
                    // Two folders are often both called ROMs. A made-up folder around the second
                    // keeps their gamelists apart.
                    let name = tree.name.to_lowercase();
                    let taken = self.trees[..index].iter().any(|t| t.name.to_lowercase() == name);
                    let name = &tree.name;
                    let name = if taken { format!("{}/{name}", index + 1) } else { name.clone() };
                    Document { id: tree.id.clone(), name, is_folder: true }
                })
                .collect());
        }
        let index = owner.get(folder).copied().unwrap_or(0);
        let documents = self.provider.list(&self.trees[index].uri, folder)?;
        for document in &documents {
            owner.entry(document.id.clone()).or_insert(index);
        }
        Ok(documents)
    }

    fn uri(&self, document: &str) -> String {
        let index = self.owner.borrow().get(document).copied().unwrap_or(0);
        format!("{}/document/{}", self.trees[index].uri, encode(document))
    }

    fn open(&self, uri: &str) -> io::Result<Box<dyn Read>> {
        self.provider.open(uri)
    }
}

/// Percent encoding with the same exceptions as Android's `Uri.encode`.
fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"_-!.~'()*".contains(&byte) {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// Turns a document id of Android's own storage provider into a path. RetroArch and a few others
/// open paths only.
pub fn file_path(document: &str) -> Option<String> {
    let (volume, path) = document.split_once(':')?;
    if path.split('/').any(|part| part == "..") || volume.contains('/') {
        return None;
    }
    let volume = if volume == "primary" { "emulated/0" } else { volume };
    Some(format!("/storage/{volume}/{path}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cartigan_core::scan::scan;
    use cartigan_core::user_systems::UserSystems;

    struct Card;
    impl Provider for Card {
        fn list(&self, tree: &str, folder: &str) -> io::Result<Vec<Document>> {
            let entries: &[(&str, bool)] = match (tree, folder) {
                ("content://a/tree/1234-ABCD%3AROMs", "1234-ABCD:ROMs") => &[("snes", true)],
                (_, "1234-ABCD:ROMs/snes") => &[("Moss & Marble.sfc", false)],
                ("content://a/tree/primary%3AES-DE", "primary:ES-DE") => {
                    &[("downloaded_media", true)]
                }
                (_, "primary:ES-DE/downloaded_media") => &[("snes", true)],
                (_, "primary:ES-DE/downloaded_media/snes") => &[("covers", true)],
                (_, "primary:ES-DE/downloaded_media/snes/covers") => {
                    &[("Moss & Marble.png", false)]
                }
                _ => return Err(io::ErrorKind::NotFound.into()),
            };
            Ok(entries
                .iter()
                .map(|(name, is_folder)| Document {
                    id: format!("{folder}/{name}"),
                    name: (*name).into(),
                    is_folder: *is_folder,
                })
                .collect())
        }
        fn open(&self, _: &str) -> io::Result<Box<dyn Read>> {
            Err(io::ErrorKind::NotFound.into())
        }
    }

    #[test]
    fn joins_roms_on_a_card_with_es_de_on_the_device() {
        let trees = vec![
            Tree {
                uri: "content://a/tree/1234-ABCD%3AROMs".into(),
                id: "1234-ABCD:ROMs".into(),
                name: "ROMs".into(),
            },
            Tree {
                uri: "content://a/tree/primary%3AES-DE".into(),
                id: "primary:ES-DE".into(),
                name: "ES-DE".into(),
            },
        ];
        let library = Trees::new(&Card, trees);
        let games = scan(&library, &UserSystems::default(), &HashMap::new(), 7, &|| false).unwrap();
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].system, "SNES");
        assert_eq!(
            games[0].uri,
            "content://a/tree/1234-ABCD%3AROMs/document/1234-ABCD%3AROMs%2Fsnes%2FMoss%20%26%20Marble.sfc"
        );
        assert_eq!(
            games[0].adjacent.as_deref(),
            Some(
                "content://a/tree/primary%3AES-DE/document/\
                 primary%3AES-DE%2Fdownloaded_media%2Fsnes%2Fcovers%2FMoss%20%26%20Marble.png"
            )
        );
    }

    /// Two folders with the same name, each with a game and a gamelist.
    struct Twins;

    impl Provider for Twins {
        fn list(&self, _: &str, folder: &str) -> io::Result<Vec<Document>> {
            let mark = if folder.starts_with("primary") { "One" } else { "Two" };
            let entries: Vec<(String, bool)> = if folder.ends_with("/snes") {
                vec![(format!("{mark}.sfc"), false), ("gamelist.xml".into(), false)]
            } else {
                vec![("snes".into(), true)]
            };
            let id = |name: &str| format!("{folder}/{name}");
            let document =
                |(name, is_folder): (String, bool)| Document { id: id(&name), name, is_folder };
            Ok(entries.into_iter().map(document).collect())
        }
        fn open(&self, uri: &str) -> io::Result<Box<dyn Read>> {
            let mark = if uri.contains("primary") { "One" } else { "Two" };
            let row = format!("<game><path>./{mark}.sfc</path><name>Title {mark}</name></game>");
            Ok(Box::new(io::Cursor::new(format!("<gameList>{row}</gameList>"))))
        }
    }

    #[test]
    fn folders_with_the_same_name_keep_their_own_titles() {
        let tree = |id: &str| Tree {
            uri: format!("content://a/tree/{}", encode(id)),
            id: id.into(),
            name: "ROMs".into(),
        };
        let library = Trees::new(&Twins, vec![tree("primary:ROMs"), tree("1234-ABCD:ROMs")]);
        let games = scan(&library, &UserSystems::default(), &HashMap::new(), 7, &|| false).unwrap();
        let mut titles: Vec<_> = games.iter().map(|g| g.library_title.as_deref()).collect();
        titles.sort();
        assert_eq!(titles, [Some("Title One"), Some("Title Two")]);
    }

    #[test]
    fn finds_real_paths() {
        assert_eq!(
            file_path("primary:ROMs/a.sfc").as_deref(),
            Some("/storage/emulated/0/ROMs/a.sfc")
        );
        assert_eq!(file_path("12AB-34CD:x/b.zip").as_deref(), Some("/storage/12AB-34CD/x/b.zip"));
        assert_eq!(file_path("msf"), None);
        assert_eq!(file_path("primary:../data"), None);
    }
}
