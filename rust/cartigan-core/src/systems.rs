//! Built-in platforms, their folder names and file types, and the players that can open them.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use regex::Regex;

pub const PEANUTS: &str = "Peanuts Native";

struct Platform {
    name: &'static str,
    /// Space-separated folder names, already reduced by [`folder_key`].
    folders: &'static str,
    /// Extensions that identify this platform wherever the file is.
    formats: &'static str,
    /// Extensions shared with other data, valid only inside this platform's folder.
    scoped: &'static str,
    core: Option<&'static str>,
    players: &'static [&'static str],
}

#[rustfmt::skip]
const PLATFORMS: &[Platform] = &[
    Platform { name: "3DS", folders: "n3ds nintendo3ds new3ds nintendo2ds 2ds newnintendo3ds", formats: "3ds cci cxi 3dsx", scoped: "", core: None, players: &["org.azahar_emu.azahar", "io.github.rfandango.azahar", "io.github.lime3ds.android", "io.github.azaharplus.android", "org.citra.citra_emu"] },
    Platform { name: "NDS", folders: "ds nintendods dsi nintendodsi ndsroms", formats: "nds dsi", scoped: "", core: Some("melondsds"), players: &["me.magnum.melondualds", "me.magnum.melondualds.playstore", "me.magnum.melonds", "com.dsemu.drastic"] },
    Platform { name: "Peanuts Native", folders: "peanuts", formats: "nup nutshell", scoped: "", core: None, players: &["dev.nxnative.android.peanuts", "dev.nxnative.android", "dev.nxnative.android.play", "dev.nxnative.android.peanuts.plus"] },
    Platform { name: "Switch", folders: "nsw nintendoswitch nx nintendoswitchgames", formats: "xci nsp nro", scoped: "", core: None, players: &["dev.eden.eden_emulator", "org.yuzu.yuzu_emu", "org.yuzu.yuzu_emu.ea"] },
    Platform { name: "GameCube", folders: "gc ngc nintendogamecube", formats: "gcm", scoped: "", core: Some("dolphin"), players: &["org.dolphinemu.dolphinemu", "org.dolphinemu.handheld", "org.dolphinemu.mmjr", "org.dolphinemu.mmjr3"] },
    Platform { name: "Wii", folders: "nintendowii", formats: "wbfs", scoped: "wad", core: Some("dolphin"), players: &["org.dolphinemu.dolphinemu", "org.dolphinemu.handheld", "org.dolphinemu.mmjr", "org.dolphinemu.mmjr3"] },
    Platform { name: "Wii U", folders: "nintendowiiu", formats: "wua wud wux rpx", scoped: "", core: Some("cemu"), players: &["info.cemu.cemu"] },
    Platform { name: "PS1", folders: "psx psone playstation sonyplaystation ps playstation1 sonyplaystation1 sonypsx sonyps1", formats: "", scoped: "", core: Some("pcsx_rearmed"), players: &["com.nanodata.armsx", "com.nanodata.armsx1", "com.github.stenzek.duckstation"] },
    Platform { name: "PS2", folders: "playstation2 sonyplaystation2 sonyps2", formats: "", scoped: "", core: Some("armsx2"), players: &["come.nanodata.armsx2", "come.nanodata.armsx2.debug", "xyz.aethersx2.android"] },
    Platform { name: "PS3", folders: "playstation3 sonyplaystation3 sonyps3", formats: "", scoped: "", core: None, players: &["com.armsx3", "com.armsx3.play"] },
    Platform { name: "PSP", folders: "playstationportable sonyplaystationportable sonypsp pspminis", formats: "zso", scoped: "", core: Some("ppsspp"), players: &["org.ppsspp.ppsspp", "org.ppsspp.ppssppgold"] },
    Platform { name: "Dreamcast", folders: "dc segadreamcast", formats: "cdi gdi", scoped: "", core: Some("flycast"), players: &["com.flycast.emulator", "io.recompiled.redream"] },
    Platform { name: "NAOMI", folders: "naomi2 atomiswave seganaomi seganaomi2 sammyatomiswave", formats: "", scoped: "", core: Some("flycast"), players: &["com.flycast.emulator"] },
    Platform { name: "NES", folders: "famicom fc nintendoentertainmentsystem", formats: "nes fds", scoped: "", core: Some("fceumm"), players: &[] },
    Platform { name: "SNES", folders: "sfc superfamicom supernintendo supernintendoentertainmentsystem nintendosnes snesmsu1", formats: "sfc smc fig", scoped: "", core: Some("snes9x"), players: &[] },
    Platform { name: "N64", folders: "nintendo64", formats: "v64 z64 n64", scoped: "", core: Some("mupen64plus_next"), players: &["org.mupen64plusae.v3.fzurita", "org.mupen64plusae.v3.fzurita.pro"] },
    Platform { name: "GB", folders: "gameboy nintendogameboy", formats: "gb", scoped: "", core: Some("gambatte"), players: &[] },
    Platform { name: "GBC", folders: "gameboycolor nintendogameboycolor", formats: "gbc", scoped: "", core: Some("gambatte"), players: &[] },
    Platform { name: "GBA", folders: "gameboyadvance nintendogameboyadvance", formats: "gba", scoped: "", core: Some("mgba"), players: &[] },
    Platform { name: "Genesis", folders: "md megadrive segagenesis segamegadrive", formats: "gen smd", scoped: "md", core: Some("genesis_plus_gx"), players: &[] },
    Platform { name: "Master System", folders: "sms segamastersystem", formats: "sms", scoped: "", core: Some("genesis_plus_gx"), players: &[] },
    Platform { name: "Game Gear", folders: "gg segagamegear", formats: "gg", scoped: "", core: Some("genesis_plus_gx"), players: &[] },
    Platform { name: "Sega CD", folders: "megacd segamegacd mcd", formats: "", scoped: "", core: Some("genesis_plus_gx"), players: &[] },
    Platform { name: "Saturn", folders: "segasaturn", formats: "", scoped: "", core: Some("mednafen_saturn"), players: &["org.devmiyax.yabasanshioro2.pro", "org.devmiyax.yabasanshioro2"] },
    Platform { name: "Arcade", folders: "mame fbneo cps1 cps2 cps3 neogeo mame2003plus mame2003 fba finalburnneo finalburnalpha capcomplaysystem", formats: "", scoped: "", core: Some("fbneo"), players: &[] },
    Platform { name: "PC Engine", folders: "pce turbografx16 tg16 necpcengine", formats: "pce", scoped: "", core: Some("mednafen_pce_fast"), players: &[] },
    Platform { name: "Atari 2600", folders: "a2600", formats: "a26", scoped: "", core: Some("stella"), players: &[] },
    Platform { name: "Atari 7800", folders: "a7800", formats: "a78", scoped: "", core: Some("prosystem"), players: &[] },
    Platform { name: "Lynx", folders: "atarilynx", formats: "lnx", scoped: "", core: Some("handy"), players: &[] },
    Platform { name: "WonderSwan", folders: "ws wsc wonderswancolor", formats: "ws wsc", scoped: "", core: Some("mednafen_wswan"), players: &[] },
    Platform { name: "Virtual Boy", folders: "vb nintendovirtualboy", formats: "vb", scoped: "", core: Some("mednafen_vb"), players: &[] },
    Platform { name: "Neo Geo Pocket", folders: "ngp ngpc snkneogeopocket neogeopocketcolor", formats: "ngp ngc", scoped: "", core: Some("mednafen_ngp"), players: &[] },
    Platform { name: "Sega 32X", folders: "32x megadrive32x genesis32x", formats: "32x", scoped: "", core: Some("picodrive"), players: &[] },
    Platform { name: "SG-1000", folders: "segasg1000 sg1k", formats: "sg", scoped: "", core: Some("gearsystem"), players: &[] },
    Platform { name: "PC Engine CD", folders: "pcecd tg16cd tgcd turbografxcd necpcenginecd", formats: "", scoped: "", core: Some("mednafen_pce_fast"), players: &[] },
    Platform { name: "SuperGrafx", folders: "sgx pcsupergrafx necsupergrafx", formats: "sgx", scoped: "", core: Some("mednafen_supergrafx"), players: &[] },
    Platform { name: "PC-FX", folders: "necpcfx", formats: "", scoped: "", core: Some("mednafen_pcfx"), players: &[] },
    Platform { name: "3DO", folders: "panasonic3do 3dointeractivemultiplayer", formats: "", scoped: "", core: Some("opera"), players: &[] },
    Platform { name: "CD-i", folders: "philipscdi philipscdinteractive", formats: "", scoped: "", core: Some("same_cdi"), players: &[] },
    Platform { name: "Atari 5200", folders: "a5200", formats: "a52", scoped: "", core: Some("a5200"), players: &[] },
    Platform { name: "Atari Jaguar", folders: "jag jaguar", formats: "j64 jag", scoped: "", core: Some("virtualjaguar"), players: &[] },
    Platform { name: "Atari ST", folders: "atariste", formats: "stx", scoped: "st msa", core: Some("hatari"), players: &[] },
    Platform { name: "Atari 800", folders: "atari8bit a800 atarixe atarixl", formats: "atr atx xex", scoped: "car cas rom", core: Some("atari800"), players: &[] },
    Platform { name: "Amiga", folders: "commodoreamiga amiga500 amiga1200 amigacd32 cd32 amigacdtv", formats: "adf adz ipf", scoped: "lha hdf", core: Some("puae"), players: &[] },
    Platform { name: "C64", folders: "commodore64 c64dtv", formats: "d64 d71 d81 g64 t64", scoped: "prg tap crt", core: Some("vice_x64"), players: &[] },
    Platform { name: "MSX", folders: "msx1 msx2 msx2plus msxturbor", formats: "mx1 mx2", scoped: "rom dsk cas", core: Some("bluemsx"), players: &[] },
    Platform { name: "ZX Spectrum", folders: "spectrum zxs sinclairzxspectrum", formats: "z80 tzx", scoped: "sna tap dsk", core: Some("fuse"), players: &[] },
    Platform { name: "Amstrad CPC", folders: "cpc cpc464 cpc6128", formats: "cdt", scoped: "sna dsk", core: Some("cap32"), players: &[] },
    Platform { name: "ColecoVision", folders: "coleco", formats: "col", scoped: "rom", core: Some("gearcoleco"), players: &[] },
    Platform { name: "Intellivision", folders: "intv mattelintellivision", formats: "int", scoped: "rom", core: Some("freeintv"), players: &[] },
    Platform { name: "Vectrex", folders: "gcevectrex", formats: "vec", scoped: "", core: Some("vecx"), players: &[] },
    Platform { name: "Odyssey 2", folders: "odyssey odyssey2 videopac magnavoxodyssey2", formats: "", scoped: "", core: Some("o2em"), players: &[] },
    Platform { name: "Pokémon Mini", folders: "pokemini pokemonmini nintendopokemonmini", formats: "min", scoped: "", core: Some("pokemini"), players: &[] },
    Platform { name: "Game & Watch", folders: "gw gameandwatch nintendogamewatch", formats: "mgw", scoped: "", core: Some("gw"), players: &[] },
    Platform { name: "DOS", folders: "msdos dosbox dosboxpure", formats: "dosz", scoped: "", core: Some("dosbox_pure"), players: &[] },
    Platform { name: "ScummVM", folders: "scumm", formats: "scummvm", scoped: "", core: Some("scummvm"), players: &[] },
    Platform { name: "Doom", folders: "prboom doom2", formats: "", scoped: "wad", core: Some("prboom"), players: &[] },
    Platform { name: "Sharp X68000", folders: "x68000 x68k", formats: "dim", scoped: "d88 hdf xdf", core: Some("px68k"), players: &[] },
    Platform { name: "PC-88", folders: "pc8801 necpc88", formats: "", scoped: "d88", core: Some("quasi88"), players: &[] },
];

/// Archive and disc formats that need a platform folder to mean anything.
const SHARED: &[&str] = &[
    "iso", "chd", "m3u", "cue", "pbp", "bin", "cso", "zip", "7z", "rvz", "gcz", "tgc", "wia",
    "img", "nrg", "mdf",
];
const RETROARCH: &[&str] = &["com.retroarch.aarch64", "com.retroarch", "com.retroarch.ra32"];

struct Index {
    folders: HashMap<String, &'static Platform>,
    formats: HashMap<&'static str, &'static Platform>,
    names: HashMap<&'static str, &'static Platform>,
}

static INDEX: LazyLock<Index> = LazyLock::new(|| {
    let mut index =
        Index { folders: HashMap::new(), formats: HashMap::new(), names: HashMap::new() };
    for platform in PLATFORMS {
        index.folders.insert(folder_key(platform.name), platform);
        for alias in platform.folders.split_whitespace() {
            index.folders.insert(alias.to_owned(), platform);
        }
        for format in platform.formats.split_whitespace() {
            index.formats.insert(format, platform);
        }
        index.names.insert(platform.name, platform);
    }
    index
});

fn folder_key(name: &str) -> String {
    name.to_lowercase().chars().filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit()).collect()
}

pub fn is_built_in_folder(name: &str) -> bool {
    INDEX.folders.contains_key(&folder_key(name))
}

pub fn is_built_in_format(extension: &str) -> bool {
    INDEX.formats.contains_key(extension)
}

pub fn is_built_in_system(name: &str) -> bool {
    INDEX.names.contains_key(name)
}

/// Names of every built-in platform, in display order.
pub fn names() -> impl Iterator<Item = &'static str> {
    PLATFORMS.iter().map(|platform| platform.name)
}

/// Identifies the platform of a file from its extension, then its nearest platform folder.
///
/// Returns `None` for anything ambiguous, such as a ZIP outside a platform folder.
pub fn detect(relative_path: &str) -> Option<&'static str> {
    let mut parts = relative_path.trim_end_matches('/').rsplit('/');
    let file = parts.next()?;
    if file.starts_with('.') {
        return None;
    }
    let (stem, extension) = file.rsplit_once('.')?;
    let extension = extension.to_lowercase();
    if let Some(platform) = INDEX.formats.get(extension.as_str()) {
        return Some(platform.name);
    }
    if extension == "md"
        && ["readme", "license", "changelog", "notes"].contains(&stem.to_lowercase().as_str())
    {
        return None;
    }
    let platform = parts.find_map(|folder| INDEX.folders.get(&folder_key(folder)))?;
    // Native shortcuts have their own extensions, already matched above.
    if platform.name == PEANUTS {
        return None;
    }
    let known = SHARED.contains(&extension.as_str())
        || platform.scoped.split_whitespace().any(|e| e == extension);
    known.then_some(platform.name)
}

/// Installed players for a system, in order of preference.
///
/// RetroArch is offered automatically only when the system has a known core. A manual choice may
/// pick it for any system except native Peanuts shortcuts.
pub fn players(system: &str, installed: &HashSet<String>, manual: bool) -> Vec<&'static str> {
    let platform = INDEX.names.get(system);
    let retroarch =
        (manual && system != PEANUTS) || platform.is_some_and(|platform| platform.core.is_some());
    platform
        .map_or(&[][..], |platform| platform.players)
        .iter()
        .chain(if retroarch { RETROARCH } else { &[] })
        .copied()
        .filter(|package| installed.contains(*package))
        .collect()
}

/// File name of the RetroArch core to load, from the user's choice or the platform default.
pub fn core_file(system: &str, chosen: &str) -> Option<String> {
    static SUFFIX: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i-u)_libretro(?:_android)?(?:[.]so)?$").expect("valid pattern")
    });
    let chosen = crate::text::trim(chosen);
    let name = if chosen.is_empty() { INDEX.names.get(system)?.core? } else { chosen };
    let name = SUFFIX.replace(name, "");
    let valid = !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    valid.then(|| format!("{name}_libretro_android.so"))
}
