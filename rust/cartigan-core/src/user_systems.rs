//! Extra platforms and player suggestions that the user imports from a JSON file.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use regex::Regex;
use serde::Serialize;
use serde::de::{Deserialize, Deserializer, Error as _, MapAccess, SeqAccess, Visitor};
use serde_json::value::RawValue;

use crate::systems;
use crate::text::len16;

pub const MAX_BYTES: usize = 24576;

/// The file is malformed, or a rule conflicts with a built-in system or another rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidDefinitions;

impl std::fmt::Display for InvalidDefinitions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("invalid or conflicting system definition")
    }
}

impl std::error::Error for InvalidDefinitions {}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Rule {
    pub name: String,
    pub folders: Vec<String>,
    pub extensions: Vec<String>,
    pub packages: Vec<String>,
}

/// Rules of one profile. They never change the built-in systems.
#[derive(Debug, Clone, Default)]
pub struct UserSystems {
    rules: Vec<Rule>,
    /// Folded folder name to the index of its rule.
    aliases: HashMap<String, usize>,
}

// Folder names that belong to Android, to Cartigan, or to JavaScript objects.
const RESERVED: &str = "android apps games all home media music photos gallery favorites recent \
    settings emulator roms bios saves save screenshots storage downloads download documents cache \
    data thumbnails cartigancovers downloadedmedia thorhomev2 prototype proto constructor tostring \
    valueof hasownproperty tolocalestring isprototypeof propertyisenumerable";

// Game data only. A document, credential, app, script or save file can't be made launchable.
const GAME_TYPES: &str = "rom bin zip 7z cue chd iso m3u img cso nrg mdf pbp rvz gcz wia tgc \
    p8 tic dsk cas d88 xdf tap sna wad car crt st msa lha hdf prg neo ch8 c8 sc8 xo8 jvc adl \
    nfd nhd hdi hdm d77 ssd dsd uef swc fdi blorb z3 z4 z5 z6 z7 z8 zblorb gblorb";

fn listed(list: &str, item: &str) -> bool {
    list.split_whitespace().any(|entry| entry == item)
}

fn is_label(value: &str) -> bool {
    static LABEL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\A[a-zA-Z0-9][a-zA-Z0-9 _-]{0,30}[a-zA-Z0-9]\z").expect("valid pattern")
    });
    if !LABEL.is_match(value) {
        return false;
    }
    let key: String = value.to_lowercase().chars().filter(char::is_ascii_alphanumeric).collect();
    !listed(RESERVED, &key) && !systems::is_built_in_folder(value)
}

fn is_player(value: &str) -> bool {
    static PACKAGE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\A[A-Za-z][A-Za-z0-9_]*(?:[.][A-Za-z][A-Za-z0-9_]*)+\z")
            .expect("valid pattern")
    });
    const BLOCKED: [&str; 6] = [
        "android.",
        "com.android.",
        "com.google.android.",
        "dev.thor.",
        "dev.nxnative.android.",
        "com.retroarch.",
    ];
    let id = format!("{}.", value.to_lowercase());
    value.len() <= 140
        && PACKAGE.is_match(value)
        && !BLOCKED.iter().any(|prefix| id.starts_with(prefix))
}

/// An object's fields in order. Unlike a map, it rejects repeated names.
struct Fields<'a>(Vec<(String, &'a RawValue)>);

impl<'de: 'a, 'a> Deserialize<'de> for Fields<'a> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct FieldsVisitor;
        impl<'de> Visitor<'de> for FieldsVisitor {
            type Value = Fields<'de>;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("an object without repeated names")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut fields: Vec<(String, &RawValue)> = Vec::new();
                while let Some((name, value)) = map.next_entry::<String, &RawValue>()? {
                    // No supported object has more than four fields.
                    if fields.len() >= 4 || fields.iter().any(|(seen, _)| *seen == name) {
                        return Err(A::Error::custom("repeated or unsupported field"));
                    }
                    fields.push((name, value));
                }
                Ok(Fields(fields))
            }
        }
        deserializer.deserialize_map(FieldsVisitor)
    }
}

/// A non-empty array of at most `LIMIT` values.
struct List<T, const LIMIT: usize>(Vec<T>);

impl<'de, T: Deserialize<'de>, const LIMIT: usize> Deserialize<'de> for List<T, LIMIT> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ListVisitor<T, const LIMIT: usize>(std::marker::PhantomData<T>);
        impl<'de, T: Deserialize<'de>, const LIMIT: usize> Visitor<'de> for ListVisitor<T, LIMIT> {
            type Value = List<T, LIMIT>;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "1 to {LIMIT} values")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let mut values = Vec::new();
                while let Some(value) = seq.next_element()? {
                    if values.len() == LIMIT {
                        return Err(A::Error::custom("too many values"));
                    }
                    values.push(value);
                }
                if values.is_empty() {
                    return Err(A::Error::custom("no values"));
                }
                Ok(List(values))
            }
        }
        deserializer.deserialize_seq(ListVisitor(std::marker::PhantomData))
    }
}

fn require(valid: bool) -> Result<(), InvalidDefinitions> {
    valid.then_some(()).ok_or(InvalidDefinitions)
}

fn read<'a, T: Deserialize<'a>>(value: &'a RawValue) -> Result<T, InvalidDefinitions> {
    serde_json::from_str(value.get()).map_err(|_| InvalidDefinitions)
}

fn strings<const LIMIT: usize>(value: &RawValue) -> Result<Vec<String>, InvalidDefinitions> {
    let List(values) = read::<List<String, LIMIT>>(value)?;
    let mut seen = HashSet::new();
    require(values.iter().all(|value| seen.insert(value.to_lowercase())))?;
    Ok(values)
}

impl Rule {
    fn parse(fields: Fields<'_>) -> Result<Self, InvalidDefinitions> {
        let mut rule = Rule::default();
        for (name, value) in fields.0 {
            match name.as_str() {
                "name" => rule.name = read(value)?,
                "folders" => rule.folders = strings::<4>(value)?,
                "extensions" => rule.extensions = strings::<12>(value)?,
                "packages" => rule.packages = strings::<6>(value)?,
                _ => return Err(InvalidDefinitions),
            }
        }
        if systems::is_built_in_system(&rule.name) {
            // An existing system accepts player suggestions only.
            require(
                rule.name != systems::PEANUTS
                    && rule.folders.is_empty()
                    && rule.extensions.is_empty()
                    && !rule.packages.is_empty(),
            )?;
        } else {
            require(
                is_label(&rule.name)
                    && !rule.folders.is_empty()
                    && rule.folders.iter().all(|folder| is_label(folder))
                    && !rule.extensions.is_empty()
                    && rule.extensions.iter().all(|extension| {
                        listed(GAME_TYPES, extension) && !systems::is_built_in_format(extension)
                    }),
            )?;
        }
        require(rule.packages.iter().all(|package| is_player(package)))?;
        Ok(rule)
    }
}

impl UserSystems {
    /// Reads a whole file, or rejects it. A partly valid file has no effect.
    pub fn parse(raw: &str) -> Result<Self, InvalidDefinitions> {
        require(raw.len() <= MAX_BYTES)?;
        let raw = raw.strip_prefix('\u{feff}').unwrap_or(raw);
        let Fields(fields) = serde_json::from_str(raw).map_err(|_| InvalidDefinitions)?;
        let mut version = false;
        let mut rows = Vec::new();
        for (name, value) in fields {
            match name.as_str() {
                "version" => {
                    require(value.get() == "1")?;
                    version = true;
                }
                "systems" => rows = read::<List<Fields<'_>, 24>>(value)?.0,
                _ => return Err(InvalidDefinitions),
            }
        }
        require(version && !rows.is_empty())?;

        let mut result = Self::default();
        let mut names = HashSet::new();
        for row in rows {
            let rule = Rule::parse(row)?;
            require(names.insert(rule.name.to_lowercase()))?;
            for folder in &rule.folders {
                let previous = result.aliases.insert(folder.to_lowercase(), result.rules.len());
                require(previous.is_none())?;
            }
            result.rules.push(rule);
        }
        Ok(result)
    }

    /// The rules in file order, for the review screen.
    pub fn rules(&self) -> &[Rule] {
        &self.rules
    }

    /// Players suggested for a system. They are never selected automatically.
    pub fn packages(&self, system: &str) -> &[String] {
        self.rules.iter().find(|rule| rule.name == system).map_or(&[], |rule| &rule.packages)
    }

    /// The imported system for a file that no built-in system claimed.
    ///
    /// Only a platform folder directly under the selected folder or its `ROMs` folder counts. The
    /// selected folder can itself be the platform folder.
    pub fn detect(&self, root: &str, path: &str) -> Option<&str> {
        if self.aliases.is_empty() || len16(path) > 1200 || path.contains(['\\', ':']) {
            return None;
        }
        let (_, extension) = path.rsplit_once('.')?;
        let extension = extension.to_lowercase();
        if !listed(GAME_TYPES, &extension) || systems::is_built_in_folder(root) {
            return None;
        }
        let parts: Vec<&str> = path.split('/').collect();
        if parts.iter().any(|part| part.is_empty() || part.starts_with('.')) {
            return None;
        }
        let find = |folder: &str| self.aliases.get(&folder.to_lowercase()).copied();
        let mut matched = find(root);
        for (depth, folder) in parts[..parts.len() - 1].iter().enumerate() {
            if systems::is_built_in_folder(folder) {
                return None;
            }
            let Some(rule) = find(folder) else { continue };
            let top = depth == 0 || depth == 1 && parts[0].eq_ignore_ascii_case("roms");
            if matched.is_some() || !top {
                return None;
            }
            matched = Some(rule);
        }
        let rule = &self.rules[matched?];
        rule.extensions.contains(&extension).then_some(rule.name.as_str())
    }
}
