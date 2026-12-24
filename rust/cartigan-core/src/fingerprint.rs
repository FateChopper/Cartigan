//! Identifiers for library entries and unmodified cartridge dumps.

use std::io::{self, Read};

use md5::{Digest, Md5};

/// Larger files are never hashed.
pub const MAX_BYTES: u64 = 64 * 1024 * 1024;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// A name-based (version 3) UUID without a namespace. Keeps IDs stable across the rewrite, so
/// saved covers, notes and play times still belong to the same games.
pub fn name_uuid(key: &str) -> String {
    let mut bytes = Md5::digest(key.as_bytes());
    bytes[6] = bytes[6] & 0x0f | 0x30;
    bytes[8] = bytes[8] & 0x3f | 0x80;
    let hex = hex(&bytes);
    format!("{}-{}-{}-{}-{}", &hex[..8], &hex[8..12], &hex[12..16], &hex[16..20], &hex[20..])
}

/// Library ID of a document, from its provider and document ID.
pub fn rom_id(authority: &str, document: &str) -> String {
    format!("rom-{}", name_uuid(&format!("{authority}/{document}")))
}

/// Whether RetroAchievements identifies this file by the MD5 of its unmodified contents.
pub fn is_supported(system: &str, file_name: &str) -> bool {
    if file_name.contains(['/', '\\']) || file_name.starts_with('.') {
        return false;
    }
    let Some((_, extension)) = file_name.rsplit_once('.') else {
        return false;
    };
    let formats: &[&str] = match system {
        "GB" => &["gb"],
        "GBC" => &["gbc"],
        "GBA" => &["gba"],
        "N64" => &["z64"],
        "Genesis" => &["gen", "md"],
        "Master System" => &["sms"],
        "Game Gear" => &["gg"],
        "Sega 32X" => &["32x"],
        "SG-1000" => &["sg"],
        "WonderSwan" => &["ws", "wsc"],
        "Virtual Boy" => &["vb"],
        "Neo Geo Pocket" => &["ngp", "ngc"],
        "Atari 2600" => &["a26"],
        "Atari Jaguar" => &["jag", "j64"],
        "Pokémon Mini" => &["min"],
        "ColecoVision" => &["col"],
        "Vectrex" => &["vec"],
        "Intellivision" => &["int"],
        _ => &[],
    };
    formats.contains(&extension.to_lowercase().as_str())
}

/// MD5 of a dump, or `None` if it is empty, too large, not the size the provider reported, or the
/// request was cancelled.
pub fn digest(
    mut file: impl Read,
    expected: Option<u64>,
    cancelled: &dyn Fn() -> bool,
) -> io::Result<Option<String>> {
    if expected.is_some_and(|size| size == 0 || size > MAX_BYTES) {
        return Ok(None);
    }
    let limit = expected.unwrap_or(MAX_BYTES);
    let mut hash = Md5::new();
    let mut block = vec![0; 64 * 1024];
    let mut total = 0;
    loop {
        if cancelled() {
            return Ok(None);
        }
        let count = match file.read(&mut block) {
            Ok(count) => count,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        if count == 0 {
            break;
        }
        total += count as u64;
        if total > limit {
            return Ok(None);
        }
        hash.update(&block[..count]);
    }
    let complete = total > 0 && expected.is_none_or(|size| size == total);
    Ok(complete.then(|| hex(&hash.finalize())))
}
