//! Carry battery saves through a folder the player already mirrors.
//!
//! Cartigan never talks to a server. It compares the save on this device with the copy in that
//! folder and copies the newer one, or keeps both when both sides changed.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use md5::{Digest, Md5};

/// Battery saves RetroArch and similar emulators write. Save states stay out of the first slice.
const BATTERY: &[&str] =
    &["srm", "sav", "rtc", "eep", "fla", "sra", "mpk", "nv", "bkr", "dsv", "sav.rtc", "srm.rtc"];

/// Larger saves are never hashed or copied.
pub const MAX_BYTES: u64 = 16 * 1024 * 1024;

/// One copy of a save: its hash, and when the file last changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Copy {
    pub hash: String,
    /// Seconds since 1970. Used only as a hint; hashes decide.
    pub modified: u64,
}

/// What to do with one save.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    /// Both sides already match, or neither has a file.
    Stay,
    /// Copy the save on this device into the sync folder.
    Push,
    /// Copy the save from the sync folder onto this device.
    Pull,
    /// Both sides changed. Keep both copies.
    Conflict,
}

/// What [`apply`] did with one save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Applied {
    pub decision: Decision,
    /// Hash both sides share after a successful push, pull or stay.
    pub hash: Option<String>,
    /// Copy of the file that was about to be replaced.
    pub backup: Option<PathBuf>,
    /// Extra copies kept on a conflict.
    pub kept: Option<Vec<PathBuf>>,
    /// What to tell the player, if anything.
    pub message: Option<String>,
}

/// Which way a sync may copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Bring newer copies in. Used before a game starts.
    Pull,
    /// Send newer copies out. Used after a game is ejected.
    Push,
    /// Both ways. Used by Sync now.
    Both,
}

/// Saves are left alone while a game is in the console.
pub fn may_sync(game_in_console: bool) -> bool {
    !game_in_console
}

/// What to do with one save, from the copies and the hash from the last successful sync.
pub fn decide(local: Option<&Copy>, remote: Option<&Copy>, last: Option<&str>) -> Decision {
    match (local, remote) {
        (None, None) => Decision::Stay,
        (Some(_), None) => Decision::Push,
        (None, Some(_)) => Decision::Pull,
        (Some(local), Some(remote)) if local.hash == remote.hash => Decision::Stay,
        (Some(local), Some(remote)) => match last {
            Some(last) if last == local.hash && last != remote.hash => Decision::Pull,
            Some(last) if last == remote.hash && last != local.hash => Decision::Push,
            _ => Decision::Conflict,
        },
    }
}

/// MD5 of a save, as hex. Missing files give `None`.
pub fn hash_file(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Md5::new();
    let mut buf = [0u8; 8192];
    let mut total = 0u64;
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        total += n as u64;
        if total > MAX_BYTES {
            return Err(io::Error::other("save is too large"));
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex(&hasher.finalize()))
}

/// The copy at `path`, or `None` if it isn't there.
pub fn read_copy(path: &Path) -> io::Result<Option<Copy>> {
    let meta = match fs::metadata(path) {
        Ok(meta) if meta.is_file() => meta,
        Ok(_) => return Ok(None),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let modified = meta
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |duration| duration.as_secs());
    Ok(Some(Copy { hash: hash_file(path)?, modified }))
}

/// Carry one save between the device and the sync folder.
pub fn apply(local: &Path, remote: &Path, last: Option<&str>, now: u64) -> io::Result<Applied> {
    let local_copy = read_copy(local)?;
    let remote_copy = read_copy(remote)?;
    let decision = decide(local_copy.as_ref(), remote_copy.as_ref(), last);
    match decision {
        Decision::Stay => Ok(Applied {
            decision,
            hash: local_copy.or(remote_copy).map(|copy| copy.hash),
            backup: None,
            kept: None,
            message: None,
        }),
        Decision::Push => {
            let backup = backup_if_present(remote, now)?;
            copy_save(local, remote)?;
            Ok(Applied {
                decision,
                hash: Some(hash_file(local)?),
                backup,
                kept: None,
                message: None,
            })
        }
        Decision::Pull => {
            let backup = backup_if_present(local, now)?;
            copy_save(remote, local)?;
            Ok(Applied {
                decision,
                hash: Some(hash_file(remote)?),
                backup,
                kept: None,
                message: None,
            })
        }
        Decision::Conflict => {
            let token = conflict_token(
                local_copy.as_ref().map(|copy| copy.hash.as_str()).unwrap_or(""),
                remote_copy.as_ref().map(|copy| copy.hash.as_str()).unwrap_or(""),
            );
            if last == Some(token.as_str()) {
                return Ok(Applied {
                    decision: Decision::Stay,
                    hash: Some(token),
                    backup: None,
                    kept: None,
                    message: None,
                });
            }
            let local_kept = conflict_name(remote, now);
            let remote_kept = conflict_name(local, now);
            copy_save(local, &local_kept)?;
            copy_save(remote, &remote_kept)?;
            Ok(Applied {
                decision,
                hash: Some(token),
                backup: None,
                kept: Some(vec![local_kept, remote_kept]),
                message: Some(
                    "Two copies of this save changed. Cartigan kept both and did not overwrite either."
                        .into(),
                ),
            })
        }
    }
}

/// Whether this file is a battery save Cartigan may carry.
pub fn is_battery_save(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    BATTERY.iter().any(|ext| lower.ends_with(&format!(".{ext}")))
}

/// The file name of a ROM without its folders or extension.
pub fn rom_stem(path: &str) -> &str {
    let file = path.rsplit(['/', '\\']).next().unwrap_or(path);
    file.rsplit_once('.').map_or(file, |(stem, _)| stem)
}

/// Whether `save` belongs to the ROM at `rom`.
pub fn save_matches_rom(save: &str, rom: &str) -> bool {
    if !is_battery_save(save) {
        return false;
    }
    let save_file = save.rsplit(['/', '\\']).next().unwrap_or(save);
    let stem = rom_stem(rom);
    save_file.len() > stem.len()
        && save_file.as_bytes()[..stem.len()].eq_ignore_ascii_case(stem.as_bytes())
        && save_file.as_bytes().get(stem.len()) == Some(&b'.')
}

/// Whether `path` sits in a ROMs folder. Those stay read-only.
pub fn under_rom_folder(path: &str, rom_roots: &[&str]) -> bool {
    rom_roots.iter().any(|root| {
        let root = root.trim_end_matches(['/', '\\']);
        path == root
            || path.starts_with(&format!("{root}/"))
            || path.starts_with(&format!("{root}\\"))
    })
}

/// Canonical key for one save: `system/file` when the system is known, otherwise the relative path.
pub fn save_key(system: &str, name: &str) -> String {
    let name = name.trim_start_matches(['/', '\\']);
    if system.is_empty() || name.contains('/') {
        name.to_owned()
    } else {
        format!("{system}/{name}")
    }
}

/// Hashes of every battery save, backup and conflict copy under `root`, by relative path.
pub fn hash_tree(root: &Path) -> io::Result<BTreeMap<String, String>> {
    let mut hashes = BTreeMap::new();
    for path in kept_files(root)? {
        let key = relative(root, &path);
        if let Ok(hash) = hash_file(&path) {
            hashes.insert(key, hash);
        }
    }
    Ok(hashes)
}

/// Files under `root` whose hash is new or different from `before`.
pub fn write_back_list(root: &Path, before: &BTreeMap<String, String>) -> io::Result<Vec<PathBuf>> {
    let mut changed = Vec::new();
    for path in kept_files(root)? {
        let key = relative(root, &path);
        let hash = hash_file(&path).ok();
        if hash.as_ref() != before.get(&key) {
            changed.push(path);
        }
    }
    Ok(changed)
}

/// Sync battery saves between the emulator folder and the folder the player mirrors.
///
/// `game` limits the work to one ROM. `rom_roots` are folders Cartigan must not write.
pub fn sync_tree(
    local_dir: &Path,
    remote_dir: &Path,
    game: Option<(&str, &str)>,
    last: &mut BTreeMap<String, String>,
    now: u64,
    mode: Mode,
    rom_roots: &[&str],
) -> io::Result<Vec<Applied>> {
    if under_rom_folder(&local_dir.to_string_lossy(), rom_roots) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "saves folder is inside a ROMs folder",
        ));
    }
    fs::create_dir_all(local_dir)?;
    fs::create_dir_all(remote_dir)?;
    let local_files = battery_files(local_dir)?;
    let remote_files = battery_files(remote_dir)?;
    let mut names = BTreeMap::<String, (Option<PathBuf>, Option<PathBuf>)>::new();

    for path in &remote_files {
        let name = file_name(path);
        if game.is_some_and(|(_, rom)| !save_matches_rom(&name, rom)) {
            continue;
        }
        let rel = relative(remote_dir, path);
        let key = if let Some((system, _)) = game { save_key(system, &name) } else { rel.clone() };
        names.entry(key).or_insert((None, None)).1 = Some(path.clone());
    }
    for path in &local_files {
        let name = file_name(path);
        if game.is_some_and(|(_, rom)| !save_matches_rom(&name, rom)) {
            continue;
        }
        let rel = relative(local_dir, path);
        let key = pair_key(game, &rel, &name, &remote_files, remote_dir);
        names.entry(key).or_insert((None, None)).0 = Some(path.clone());
    }

    let mut report = Vec::new();
    for (key, (local, remote)) in names {
        let remote_rel =
            remote.as_ref().map(|path| relative(remote_dir, path)).unwrap_or_else(|| key.clone());
        let local = local.unwrap_or_else(|| place_local(local_dir, &remote_rel, &local_files));
        let remote = remote.unwrap_or_else(|| remote_dir.join(&key));
        let last_hash = last.get(&key).map(String::as_str);
        let (Ok(local_copy), Ok(remote_copy)) = (read_copy(&local), read_copy(&remote)) else {
            continue;
        };
        let mut decision = decide(local_copy.as_ref(), remote_copy.as_ref(), last_hash);
        if decision == Decision::Conflict {
            if let (Some(local_copy), Some(remote_copy), Some(last_hash)) =
                (local_copy.as_ref(), remote_copy.as_ref(), last_hash)
            {
                if last_hash == conflict_token(&local_copy.hash, &remote_copy.hash) {
                    decision = Decision::Stay;
                }
            }
        }
        let allowed = matches!(
            (mode, decision),
            (_, Decision::Stay | Decision::Conflict)
                | (Mode::Both, _)
                | (Mode::Pull, Decision::Pull)
                | (Mode::Push, Decision::Push)
        );
        if !allowed {
            continue;
        }
        let done = match apply(&local, &remote, last_hash, now) {
            Ok(done) => done,
            Err(_) => continue,
        };
        if let Some(hash) = &done.hash {
            last.insert(key, hash.clone());
        }
        report.push(done);
    }
    Ok(report)
}

fn pair_key(
    game: Option<(&str, &str)>,
    rel: &str,
    name: &str,
    remote_files: &[PathBuf],
    remote_dir: &Path,
) -> String {
    if let Some((system, _)) = game {
        return save_key(system, name);
    }
    if rel.contains('/') {
        return rel.to_owned();
    }
    let matches: Vec<String> = remote_files
        .iter()
        .filter(|path| file_name(path) == name)
        .map(|path| relative(remote_dir, path))
        .collect();
    if matches.len() == 1 { matches[0].clone() } else { name.to_owned() }
}

fn place_local(local_dir: &Path, remote_rel: &str, local_files: &[PathBuf]) -> PathBuf {
    let rel = Path::new(remote_rel);
    if rel.components().count() > 1 {
        let nested = local_files.iter().any(|path| relative(local_dir, path).contains('/'));
        if nested || local_dir.join(rel.parent().unwrap_or(Path::new(""))).is_dir() {
            return local_dir.join(rel);
        }
    }
    local_dir.join(rel.file_name().unwrap_or(rel.as_os_str()))
}

fn file_name(path: &Path) -> String {
    path.file_name().and_then(|name| name.to_str()).unwrap_or_default().to_owned()
}

fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root).unwrap_or(path).to_string_lossy().replace('\\', "/")
}

fn conflict_token(local: &str, remote: &str) -> String {
    format!("conflict:{local}:{remote}")
}

fn battery_files(root: &Path) -> io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    walk(root, 0, false, &mut found)?;
    Ok(found)
}

fn kept_files(root: &Path) -> io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    walk(root, 0, true, &mut found)?;
    Ok(found)
}

fn walk(folder: &Path, depth: usize, extras: bool, found: &mut Vec<PathBuf>) -> io::Result<()> {
    if depth > 4 || !folder.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with('.') {
            continue;
        }
        let extra = name.contains(".cartigan-bak-") || name.contains(".conflict-");
        if extra && !extras {
            continue;
        }
        if path.is_dir() {
            walk(&path, depth + 1, extras, found)?;
        } else if is_battery_save(&name) || extra {
            found.push(path);
        }
    }
    Ok(())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn copy_save(from: &Path, to: &Path) -> io::Result<()> {
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent)?;
    }
    let bytes = fs::read(from)?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(io::Error::other("save is too large"));
    }
    let next = to.with_file_name(format!(
        "{}.next",
        to.file_name().and_then(|name| name.to_str()).unwrap_or("save")
    ));
    fs::write(&next, bytes)?;
    fs::rename(&next, to)?;
    Ok(())
}

fn backup_if_present(path: &Path, now: u64) -> io::Result<Option<PathBuf>> {
    if !path.is_file() {
        return Ok(None);
    }
    let backup = backup_name(path, now);
    copy_save(path, &backup)?;
    Ok(Some(backup))
}

fn backup_name(path: &Path, now: u64) -> PathBuf {
    let name = path.file_name().and_then(|name| name.to_str()).unwrap_or("save");
    path.with_file_name(format!("{name}.cartigan-bak-{now}"))
}

fn conflict_name(path: &Path, now: u64) -> PathBuf {
    let name = path.file_name().and_then(|name| name.to_str()).unwrap_or("save");
    path.with_file_name(format!("{name}.conflict-{now}"))
}
