//! Sync decisions for carrying battery saves through a folder the player already mirrors.

use std::fs;
use std::path::{Path, PathBuf};

use std::collections::BTreeMap;

use cartigan_core::saves::{
    Copy, Decision, Mode, apply, decide, hash_file, is_battery_save, may_sync, rom_stem,
    save_matches_rom, sync_tree, under_rom_folder,
};

fn copy(hash: &str, modified: u64) -> Copy {
    Copy { hash: hash.into(), modified }
}

#[test]
fn both_missing_stays() {
    assert_eq!(decide(None, None, None), Decision::Stay);
}

#[test]
fn only_local_pushes() {
    let local = copy("aaa", 10);
    assert_eq!(decide(Some(&local), None, None), Decision::Push);
}

#[test]
fn only_remote_pulls() {
    let remote = copy("bbb", 10);
    assert_eq!(decide(None, Some(&remote), None), Decision::Pull);
}

#[test]
fn same_hash_stays_even_when_times_differ() {
    let local = copy("same", 20);
    let remote = copy("same", 5);
    assert_eq!(decide(Some(&local), Some(&remote), Some("same")), Decision::Stay);
}

#[test]
fn newer_local_pushes_when_remote_matches_last_sync() {
    let local = copy("new", 30);
    let remote = copy("old", 10);
    assert_eq!(decide(Some(&local), Some(&remote), Some("old")), Decision::Push);
}

#[test]
fn newer_remote_pulls_when_local_matches_last_sync() {
    let local = copy("old", 10);
    let remote = copy("new", 30);
    assert_eq!(decide(Some(&local), Some(&remote), Some("old")), Decision::Pull);
}

#[test]
fn both_changed_since_last_sync_is_a_conflict() {
    let local = copy("local-new", 40);
    let remote = copy("remote-new", 41);
    assert_eq!(decide(Some(&local), Some(&remote), Some("old")), Decision::Conflict);
}

#[test]
fn first_sync_with_different_hashes_is_a_conflict_even_if_one_is_newer() {
    let local = copy("here", 50);
    let remote = copy("there", 90);
    assert_eq!(decide(Some(&local), Some(&remote), None), Decision::Conflict);
}

#[test]
fn never_overwrites_a_newer_save_just_because_the_other_clock_looks_older() {
    // Copy tools change times. A newer-looking remote must not silently replace a local save
    // that already diverged.
    let local = copy("played-here", 10);
    let remote = copy("played-there", 99);
    assert_eq!(decide(Some(&local), Some(&remote), Some("played-here")), Decision::Pull);
    assert_eq!(decide(Some(&local), Some(&remote), None), Decision::Conflict);
}

fn scratch(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("cartigan-saves-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    root
}

fn write(path: &Path, bytes: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, bytes).unwrap();
}

#[test]
fn hashes_the_bytes_of_a_save() {
    let root = scratch("hash");
    let file = root.join("Game.srm");
    write(&file, b"progress-a");
    let first = hash_file(&file).unwrap();
    write(&file, b"progress-b");
    let second = hash_file(&file).unwrap();
    assert_ne!(first, second);
    write(&file, b"progress-a");
    assert_eq!(hash_file(&file).unwrap(), first);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn push_copies_the_local_save_and_keeps_a_backup_of_what_it_replaces() {
    let root = scratch("push");
    let local = root.join("local/Game.srm");
    let remote = root.join("sync/Game.srm");
    write(&local, b"played-here");
    write(&remote, b"older-copy");
    let last = hash_file(&remote).unwrap();
    let done = apply(&local, &remote, Some(&last), 1_700_000_000).unwrap();
    assert_eq!(done.decision, Decision::Push);
    assert_eq!(fs::read(&remote).unwrap(), b"played-here");
    let backup = done.backup.expect("a backup of the replaced copy");
    assert_eq!(fs::read(&backup).unwrap(), b"older-copy");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn pull_copies_the_remote_save_and_keeps_a_backup_of_the_local_one() {
    let root = scratch("pull");
    let local = root.join("local/Game.srm");
    let remote = root.join("sync/Game.srm");
    write(&local, b"older-copy");
    write(&remote, b"played-there");
    let last = hash_file(&local).unwrap();
    let done = apply(&local, &remote, Some(&last), 1_700_000_000).unwrap();
    assert_eq!(done.decision, Decision::Pull);
    assert_eq!(fs::read(&local).unwrap(), b"played-there");
    let backup = done.backup.expect("a backup of the replaced copy");
    assert_eq!(fs::read(&backup).unwrap(), b"older-copy");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn conflict_keeps_both_saves_and_renames_the_other_copy() {
    let root = scratch("conflict");
    let local = root.join("local/Game.srm");
    let remote = root.join("sync/Game.srm");
    write(&local, b"played-here");
    write(&remote, b"played-there");
    let done = apply(&local, &remote, Some("neither"), 1_700_000_000).unwrap();
    assert_eq!(done.decision, Decision::Conflict);
    assert_eq!(fs::read(&local).unwrap(), b"played-here");
    assert_eq!(fs::read(&remote).unwrap(), b"played-there");
    let kept = done.kept.expect("the other copy, renamed");
    assert!(kept.iter().any(|path| fs::read(path).unwrap() == b"played-there"));
    assert!(kept.iter().any(|path| fs::read(path).unwrap() == b"played-here"));
    assert!(done.message.as_deref().is_some_and(|text| text.contains("both")));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn missing_remote_is_created_on_push() {
    let root = scratch("missing-remote");
    let local = root.join("local/Game.srm");
    let remote = root.join("sync/snes/Game.srm");
    write(&local, b"first-save");
    let done = apply(&local, &remote, None, 1).unwrap();
    assert_eq!(done.decision, Decision::Push);
    assert_eq!(fs::read(&remote).unwrap(), b"first-save");
    assert!(done.backup.is_none());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn missing_local_is_created_on_pull() {
    let root = scratch("missing-local");
    let local = root.join("local/Game.srm");
    let remote = root.join("sync/Game.srm");
    write(&remote, b"from-other-device");
    let done = apply(&local, &remote, None, 1).unwrap();
    assert_eq!(done.decision, Decision::Pull);
    assert_eq!(fs::read(&local).unwrap(), b"from-other-device");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn retroarch_battery_saves_are_recognized_and_save_states_are_not() {
    for name in ["Game.srm", "Game.sav", "Game.srm.rtc", "GAME.SAV", "Game.eep", "Game.fla"] {
        assert!(is_battery_save(name), "{name}");
    }
    for name in ["Game.state", "Game.state1", "Game.auto", "Game.gba", "notes.txt"] {
        assert!(!is_battery_save(name), "{name}");
    }
}

#[test]
fn a_save_matches_the_rom_with_the_same_stem() {
    assert_eq!(rom_stem("roms/gba/Legend (USA).gba"), "Legend (USA)");
    assert!(save_matches_rom("Legend (USA).srm", "Legend (USA).gba"));
    assert!(save_matches_rom("Legend (USA).sav", "folder/Legend (USA).gba"));
    assert!(!save_matches_rom("Other.srm", "Legend (USA).gba"));
}

#[test]
fn rom_folders_are_left_alone() {
    assert!(under_rom_folder("/storage/ROMs/gba/Game.srm", &["/storage/ROMs"]));
    assert!(!under_rom_folder("/storage/RetroArch/saves/Game.srm", &["/storage/ROMs"]));
}

#[test]
fn never_syncs_while_a_game_is_in_the_console() {
    assert!(!may_sync(true));
    assert!(may_sync(false));
}

#[test]
fn pull_before_launch_brings_the_other_device_save_in() {
    let root = scratch("tree-pull");
    let local = root.join("saves");
    let remote = root.join("sync");
    write(&local.join("Legend.srm"), b"old-here");
    write(&remote.join("GBA/Legend.srm"), b"from-other");
    let mut last =
        BTreeMap::from([("GBA/Legend.srm".into(), hash_file(&local.join("Legend.srm")).unwrap())]);
    let report =
        sync_tree(&local, &remote, Some(("GBA", "Legend.gba")), &mut last, 9, Mode::Pull, &[])
            .unwrap();
    assert_eq!(fs::read(local.join("Legend.srm")).unwrap(), b"from-other");
    assert!(report.iter().any(|item| item.decision == Decision::Pull));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn push_after_eject_sends_the_new_local_save_out() {
    let root = scratch("tree-push");
    let local = root.join("saves");
    let remote = root.join("sync");
    write(&local.join("Legend.srm"), b"played-here");
    write(&remote.join("GBA/Legend.srm"), b"old-there");
    let mut last = BTreeMap::from([(
        "GBA/Legend.srm".into(),
        hash_file(&remote.join("GBA/Legend.srm")).unwrap(),
    )]);
    let report =
        sync_tree(&local, &remote, Some(("GBA", "Legend.gba")), &mut last, 9, Mode::Push, &[])
            .unwrap();
    assert_eq!(fs::read(remote.join("GBA/Legend.srm")).unwrap(), b"played-here");
    assert!(report.iter().any(|item| item.decision == Decision::Push));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn refuses_to_write_saves_into_a_rom_folder() {
    let root = scratch("roms");
    let local = root.join("ROMs");
    let remote = root.join("sync");
    write(&local.join("Legend.srm"), b"here");
    write(&remote.join("GBA/Legend.srm"), b"there");
    let mut last = BTreeMap::new();
    let roms = [local.to_str().unwrap()];
    let error =
        sync_tree(&local, &remote, Some(("GBA", "Legend.gba")), &mut last, 1, Mode::Pull, &roms)
            .unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
    assert_eq!(fs::read(local.join("Legend.srm")).unwrap(), b"here");
    fs::remove_dir_all(root).unwrap();
}
