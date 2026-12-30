//! Built-in platforms, their folder names and file types, and the players that can open them.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use regex::Regex;

pub const PEANUTS: &str = "Peanuts Native";
/// Its usual package name.
pub const PEANUTS_APP: &str = "dev.nxnative.android.peanuts";

/// Games for a computer, which GameNative and GameHub run. What stands in a folder for them is a
/// small file with the number that their shop gave them.
pub const STEAM: &str = "Steam";
pub const PC: &str = "PC";
/// Its games are installed in the emulator. A small file with the number of one stands for it.
pub const VITA: &str = "PS Vita";
pub const XBOX_360: &str = "Xbox 360";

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
    Platform { name: "3DS", folders: "n3ds nintendo3ds new3ds nintendo2ds 2ds newnintendo3ds", formats: "3ds cci cxi 3dsx", scoped: "", core: None, players: &["org.azahar_emu.azahar", "io.github.rfandango.azahar", "io.github.lime3ds.android", "io.github.azaharplus.android", "org.citra.citra_emu", "io.github.mandarine3ds.mandarine", "io.github.borked3ds.android", "org.citra.citra_emu.canary", "org.citra.emu"] },
    Platform { name: "NDS", folders: "ds nintendods dsi nintendodsi ndsroms", formats: "nds dsi", scoped: "", core: Some("melondsds"), players: &["me.magnum.melondualds", "me.magnum.melondualds.playstore", "me.magnum.melonds", "me.magnum.melonds.nightly", "com.dsemu.drastic"] },
    Platform { name: "Peanuts Native", folders: "peanuts", formats: "nup nutshell", scoped: "", core: None, players: &["dev.nxnative.android.peanuts", "dev.nxnative.android", "dev.nxnative.android.play", "dev.nxnative.android.peanuts.plus"] },
    Platform { name: "Switch", folders: "nsw nintendoswitch nx nintendoswitchgames", formats: "xci nsp nro", scoped: "", core: None, players: &["dev.eden.eden_emulator", "dev.eden.eden_nightly", "dev.eden.eden_emulator.nightly", "dev.legacy.eden_emulator", "dev.igawa6.edenduo", "org.citron.citron_emu", "dev.lemon.lemon_emulator", "org.kenjinx.android", "org.benjisc.android", "org.sudachi.sudachi_emu", "org.yuzu.yuzu_emu", "org.yuzu.yuzu_emu.ea"] },
    Platform { name: "GameCube", folders: "gc ngc nintendogamecube", formats: "gcm", scoped: "", core: Some("dolphin"), players: &["org.dolphinemu.dolphinemu", "org.dolphinemu.handheld", "org.dolphinemu.mmjr", "org.dolphinemu.mmjr3", "com.joeyos.dolphinemu", "org.dolphinemu.primehack", "org.shiiion.primehack", "org.mm.jr", "org.mm.j"] },
    Platform { name: "Wii", folders: "nintendowii", formats: "wbfs", scoped: "wad", core: Some("dolphin"), players: &["org.dolphinemu.dolphinemu", "org.dolphinemu.handheld", "org.dolphinemu.mmjr", "org.dolphinemu.mmjr3", "com.joeyos.dolphinemu", "org.dolphinemu.primehack", "org.shiiion.primehack", "org.mm.jr", "org.mm.j"] },
    Platform { name: "Wii U", folders: "nintendowiiu", formats: "wua wud wux rpx", scoped: "", core: Some("cemu"), players: &["info.cemu.cemu", "info.cemu.Cemu", "info.cemu.cemu.debug"] },
    Platform { name: "PS1", folders: "psx psone playstation sonyplaystation ps playstation1 sonyplaystation1 sonypsx sonyps1", formats: "", scoped: "", core: Some("pcsx_rearmed"), players: &["com.nanodata.armsx", "com.nanodata.armsx1", "com.github.stenzek.duckstation"] },
    Platform { name: "PS2", folders: "playstation2 sonyplaystation2 sonyps2", formats: "", scoped: "", core: Some("armsx2"), players: &["com.armsx2", "com.armsx2.nightly", "come.nanodata.armsx2", "come.nanodata.armsx2.debug", "com.sbro.emucorex", "xyz.aethersx2.android", "xyz.aethersx2.tturnip", "xyz.aethersx2.cturnip"] },
    Platform { name: "PS3", folders: "playstation3 sonyplaystation3 sonyps3", formats: "ps3", scoped: "", core: None, players: &["com.armsx3", "com.armsx3.play", "aenu.aps3e", "aenu.aps3e.premium", "com.sbro.emucorec"] },
    Platform { name: "PSP", folders: "playstationportable sonyplaystationportable sonypsp pspminis", formats: "zso", scoped: "", core: Some("ppsspp"), players: &["org.ppsspp.ppsspp", "org.ppsspp.ppssppgold"] },
    Platform { name: VITA, folders: "vita playstationvita sonyplaystationvita sonypsvita psv", formats: "psvita", scoped: "", core: None, players: &["org.vita3k.emulator", "org.vita3kplus.emulator", "org.vita3k.emulator.ikhoeyZX", "com.sbro.emucorev"] },
    Platform { name: "Xbox", folders: "microsoftxbox xboxog ogxbox", formats: "xiso", scoped: "", core: None, players: &["com.izzy2lost.x1box", "com.rfandango.haku_x", "Ali.Xanite.green", "Ali.Xanite"] },
    Platform { name: XBOX_360, folders: "microsoftxbox360 x360", formats: "", scoped: "zar", core: None, players: &["aenu.ax360e", "aenu.ax360e.free", "xendroid.compose", "xendroid.compose.fork", "Ali.Xanite.green", "Ali.Xanite"] },
    Platform { name: "Dreamcast", folders: "dc segadreamcast", formats: "cdi gdi", scoped: "", core: Some("flycast"), players: &["com.flycast.emulator", "io.recompiled.redream"] },
    Platform { name: "NAOMI", folders: "naomi2 atomiswave seganaomi seganaomi2 sammyatomiswave", formats: "", scoped: "", core: Some("flycast"), players: &["com.flycast.emulator"] },
    Platform { name: "NES", folders: "famicom fc nintendoentertainmentsystem", formats: "nes fds", scoped: "", core: Some("fceumm"), players: &[] },
    Platform { name: "SNES", folders: "sfc superfamicom supernintendo supernintendoentertainmentsystem nintendosnes snesmsu1", formats: "sfc smc fig", scoped: "", core: Some("snes9x"), players: &[] },
    Platform { name: "N64", folders: "nintendo64", formats: "v64 z64 n64", scoped: "", core: Some("mupen64plus_next"), players: &["org.mupen64plusae.v3.fzurita", "org.mupen64plusae.v3.fzurita.pro", "org.mupen64plusae.v3.fzurita.amazon"] },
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
    Platform { name: STEAM, folders: "", formats: "steam", scoped: "", core: None, players: &["app.gamenative", "app.gamenative.gold", "gamehub.lite", "emuready.gamehub.lite", "com.droiddeck.launcher"] },
    Platform { name: PC, folders: "", formats: "epic gog amazon pcgame", scoped: "", core: None, players: &["app.gamenative", "app.gamenative.gold", "com.droiddeck.launcher"] },
    Platform { name: "PC-88", folders: "pc8801 necpc88", formats: "", scoped: "d88", core: Some("quasi88"), players: &[] },
];

/// More apps for systems that RetroArch opens too. They stand after RetroArch on the list, so
/// one that is there for another reason never takes over by itself.
#[rustfmt::skip]
fn also(system: &str) -> &'static [&'static str] {
    match system {
        "NDS" => &["com.seedlessds.app", "com.hydra.noods"],
        "N64" => &["com.joeysretro.joey64", "io.github.gopher64.gopher64"],
        "NES" => &["com.explusalpha.NesEmu"],
        "SNES" => &["com.explusalpha.Snes9xPlus"],
        "GB" | "GBC" => &["it.dbtecno.pizzaboypro", "it.dbtecno.pizzaboy", "com.explusalpha.GbcEmu", "com.fastemulator.gbc", "com.pixelrespawn.linkboy"],
        "GBA" => &["it.dbtecno.pizzaboygbapro", "it.dbtecno.pizzaboygba", "com.explusalpha.GbaEmu", "com.fastemulator.gba", "com.pixelrespawn.linkboy"],
        "Genesis" | "Master System" | "Game Gear" | "Sega CD" => &["it.dbtecno.pizzaboyscpro", "it.dbtecno.pizzaboyscbasic", "com.explusalpha.MdEmu"],
        "Saturn" => &["com.explusalpha.SaturnEmu"],
        "Arcade" => &["com.seleuco.mame4d2024", "com.seleuco.mame4droid", "com.explusalpha.NeoEmu"],
        "PC Engine" | "PC Engine CD" | "SuperGrafx" => &["com.PceEmu"],
        "Atari 2600" => &["com.explusalpha.A2600Emu"],
        "Lynx" => &["com.explusalpha.LynxEmu"],
        "WonderSwan" => &["com.explusalpha.SwanEmu"],
        "Neo Geo Pocket" => &["com.explusalpha.NgpEmu"],
        "Virtual Boy" => &["com.simongellis.vvb"],
        "C64" => &["com.explusalpha.C64Emu"],
        "MSX" => &["com.explusalpha.MsxEmu"],
        _ => &[],
    }
}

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
        // A folder called PC says nothing about what is in it.
        if !is_pc(platform.name) {
            index.folders.insert(folder_key(platform.name), platform);
        }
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
    let mut folders = parts.clone().enumerate();
    let home =
        folders.find_map(|(depth, name)| Some((depth, INDEX.folders.get(&folder_key(name))?.name)));
    if let Some((depth, XBOX_360)) = home.filter(|_| extension == "xex") {
        // An Atari program in any other place. An unpacked game has more of them beside its own.
        return (depth == 0 || is_unpacked(stem)).then_some(XBOX_360);
    }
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

/// Whether the games of a system are for a computer.
pub fn is_pc(system: &str) -> bool {
    system == STEAM || system == PC
}

/// The link that starts a game by the number that its shop gave it. GameNative understands it as it
/// is. Nothing for any other number than one from 1 up.
pub fn pc_link(extension: &str, number: &str) -> Option<String> {
    let shop = match extension.to_ascii_lowercase().as_str() {
        "steam" => "STEAM",
        "epic" => "EPIC",
        "gog" => "GOG",
        "amazon" => "AMAZON",
        "pcgame" => "CUSTOM_GAME",
        _ => return None,
    };
    let digits = !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit());
    let number = number.parse::<i32>().ok().filter(|number| digits && *number > 0)?;
    Some(format!("{PC_LINK}{number}&gamesource={shop}"))
}

const PC_LINK: &str = "gamenative://run?appid=";

/// Whether a file of the Xbox 360 has the name that all unpacked games share, so that only its
/// folder says which one it is.
pub fn is_unpacked(stem: &str) -> bool {
    stem.eq_ignore_ascii_case("default")
}

/// The number of a game on Steam, from its link.
pub fn steam_number(link: &str) -> Option<u32> {
    link.strip_prefix(PC_LINK)?.strip_suffix("&gamesource=STEAM")?.parse().ok()
}

/// Installed players for a system, in order of preference.
///
/// RetroArch is offered automatically only when the system has a known core. A manual choice may
/// pick it for any system except native Peanuts shortcuts.
pub fn players(system: &str, installed: &HashSet<String>, manual: bool) -> Vec<&'static str> {
    let platform = INDEX.names.get(system);
    let retroarch = (manual && system != PEANUTS && !is_pc(system))
        || platform.is_some_and(|platform| platform.core.is_some());
    platform
        .map_or(&[][..], |platform| platform.players)
        .iter()
        .chain(if retroarch { RETROARCH } else { &[] })
        .copied()
        .filter(|package| installed.contains(*package))
        .collect()
}

/// Cores that RetroArch for Android offers for a system, with their names there. The first one is
/// Cartigan's own pick.
#[rustfmt::skip]
pub fn cores(system: &str) -> &'static [(&'static str, &'static str)] {
    match system {
        "3DS" => &[("azahar", "Azahar"), ("citra", "Citra"), ("panda3ds", "Panda3DS")],
        "NDS" => &[("melondsds", "melonDS DS"), ("melonds", "melonDS"), ("desmume", "DeSmuME"), ("desmume2015", "DeSmuME 2015"), ("noods", "NooDS")],
        "GameCube" | "Wii" => &[("dolphin", "Dolphin")],
        "Wii U" => &[("cemu", "Cemu")],
        "PS1" => &[("pcsx_rearmed", "PCSX-ReARMed"), ("swanstation", "SwanStation"), ("mednafen_psx_hw", "Beetle PSX HW"), ("mednafen_psx", "Beetle PSX")],
        "PS2" => &[("armsx2", "ARMSX2"), ("play", "Play!")],
        "PSP" => &[("ppsspp", "PPSSPP")],
        "Dreamcast" | "NAOMI" => &[("flycast", "Flycast")],
        "NES" => &[("fceumm", "FCEUmm"), ("nestopia", "Nestopia"), ("mesen", "Mesen"), ("quicknes", "QuickNES")],
        "SNES" => &[("snes9x", "Snes9x"), ("snes9x2010", "Snes9x 2010"), ("bsnes", "bsnes"), ("bsnes_hd_beta", "bsnes-hd beta"), ("bsnes_mercury_balanced", "bsnes-mercury"), ("mesen-s", "Mesen-S")],
        "N64" => &[("mupen64plus_next", "Mupen64Plus-Next"), ("mupen64plus_next_gles3", "Mupen64Plus-Next GLES3"), ("parallel_n64", "ParaLLEl N64")],
        "GB" | "GBC" => &[("gambatte", "Gambatte"), ("sameboy", "SameBoy"), ("gearboy", "Gearboy"), ("mgba", "mGBA"), ("tgbdual", "TGB Dual")],
        "GBA" => &[("mgba", "mGBA"), ("gpsp", "gpSP"), ("vba_next", "VBA Next"), ("vbam", "VBA-M")],
        "Genesis" => &[("genesis_plus_gx", "Genesis Plus GX"), ("genesis_plus_gx_wide", "Genesis Plus GX Wide"), ("picodrive", "PicoDrive"), ("blastem", "BlastEm")],
        "Master System" | "Game Gear" => &[("genesis_plus_gx", "Genesis Plus GX"), ("gearsystem", "Gearsystem"), ("smsplus", "SMS Plus GX"), ("picodrive", "PicoDrive")],
        "SG-1000" => &[("gearsystem", "Gearsystem"), ("genesis_plus_gx", "Genesis Plus GX"), ("bluemsx", "blueMSX")],
        "Sega CD" => &[("genesis_plus_gx", "Genesis Plus GX"), ("picodrive", "PicoDrive")],
        "Sega 32X" => &[("picodrive", "PicoDrive")],
        "Saturn" => &[("mednafen_saturn", "Beetle Saturn"), ("yabasanshiro", "YabaSanshiro"), ("yabause", "Yabause")],
        "Arcade" => &[("fbneo", "FinalBurn Neo"), ("mame2003_plus", "MAME 2003-Plus"), ("mame2003", "MAME 2003"), ("mame2010", "MAME 2010"), ("mame", "MAME")],
        "PC Engine" | "PC Engine CD" => &[("mednafen_pce_fast", "Beetle PCE Fast"), ("mednafen_pce", "Beetle PCE"), ("mednafen_supergrafx", "Beetle SuperGrafx")],
        "SuperGrafx" => &[("mednafen_supergrafx", "Beetle SuperGrafx"), ("mednafen_pce", "Beetle PCE")],
        "Atari 2600" => &[("stella", "Stella"), ("stella2014", "Stella 2014")],
        "Atari 7800" => &[("prosystem", "ProSystem")],
        "Lynx" => &[("handy", "Handy"), ("mednafen_lynx", "Beetle Lynx"), ("holani", "Holani")],
        "WonderSwan" => &[("mednafen_wswan", "Beetle WonderSwan")],
        "Virtual Boy" => &[("mednafen_vb", "Beetle VB")],
        "Neo Geo Pocket" => &[("mednafen_ngp", "Beetle NeoPop"), ("race", "RACE")],
        "PC-FX" => &[("mednafen_pcfx", "Beetle PC-FX")],
        "3DO" => &[("opera", "Opera")],
        "CD-i" => &[("same_cdi", "SAME CDi")],
        "Atari 5200" => &[("a5200", "a5200"), ("atari800", "Atari800")],
        "Atari Jaguar" => &[("virtualjaguar", "Virtual Jaguar")],
        "Atari ST" => &[("hatari", "Hatari")],
        "Atari 800" => &[("atari800", "Atari800")],
        "Amiga" => &[("puae", "PUAE"), ("puae2021", "PUAE 2021")],
        "C64" => &[("vice_x64", "VICE x64"), ("vice_x64sc", "VICE x64sc"), ("frodo", "Frodo")],
        "MSX" => &[("bluemsx", "blueMSX"), ("fmsx", "fMSX")],
        "ZX Spectrum" => &[("fuse", "Fuse")],
        "Amstrad CPC" => &[("cap32", "Caprice32"), ("crocods", "CrocoDS")],
        "ColecoVision" => &[("gearcoleco", "Gearcoleco"), ("bluemsx", "blueMSX")],
        "Intellivision" => &[("freeintv", "FreeIntv")],
        "Vectrex" => &[("vecx", "vecx")],
        "Odyssey 2" => &[("o2em", "O2EM")],
        "Pokémon Mini" => &[("pokemini", "PokeMini")],
        "Game & Watch" => &[("gw", "GW")],
        "DOS" => &[("dosbox_pure", "DOSBox-pure"), ("dosbox_core", "DOSBox-core"), ("dosbox_svn", "DOSBox-SVN")],
        "ScummVM" => &[("scummvm", "ScummVM")],
        "Doom" => &[("prboom", "PrBoom")],
        "Sharp X68000" => &[("px68k", "PX68k")],
        "PC-88" => &[("quasi88", "QUASI88")],
        _ => &[],
    }
}

/// An emulator, and the core in it if it is RetroArch. Written as `package` or `package#core`.
pub fn split(choice: &str) -> (&str, Option<&str>) {
    choice.split_once('#').map_or((choice, None), |(package, core)| (package, Some(core)))
}

/// Everything installed that can open a system's games, the automatic pick first. RetroArch is in it
/// once for each of its cores.
pub fn choices(system: &str, installed: &HashSet<String>) -> Vec<String> {
    let own = |name: &str| INDEX.names.get(name).map_or(&[][..], |platform| platform.players);
    // R370 kept the games of Peanuts Native apart. They are Switch games.
    let more = if system == "Switch" { own(PEANUTS) } else { &[] };
    let alone = own(system).iter().chain(more).filter(|package| installed.contains(**package));
    let mut all: Vec<String> = alone.map(|package| (*package).to_owned()).collect();
    for package in RETROARCH.iter().filter(|package| installed.contains(**package)) {
        all.extend(cores(system).iter().map(|(core, _)| format!("{package}#{core}")));
    }
    let more = also(system).iter().filter(|package| installed.contains(**package));
    all.extend(more.map(|package| (*package).to_owned()));
    all
}

/// The cores that each installed RetroArch says it has. Its folder is closed to other apps, but builds
/// since the spring of 2026 answer when they are asked. Others never say anything.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Cores(HashMap<String, HashSet<String>>);

impl Cores {
    /// What a RetroArch answered: the names of its files, or nothing if it didn't.
    pub fn set(&mut self, package: &str, files: Option<&[String]>) {
        match files {
            Some(files) => self.0.insert(package.to_owned(), files.iter().cloned().collect()),
            None => self.0.remove(package),
        };
    }

    /// Whether the core of a choice is there. Nothing if nobody knows.
    pub fn has(&self, choice: &str) -> Option<bool> {
        let (package, core) = split(choice);
        let (core, files) = (core?, self.0.get(package)?);
        if files.contains(&format!("{core}_libretro_android.so")) {
            return Some(true);
        }
        // A file by this name isn't the one that Cartigan asks for, so it proves neither.
        (!files.contains(&format!("{core}_libretro.so"))).then_some(false)
    }
}

/// What opens a system's games when nobody chose: the first of [`choices`]. If that is a RetroArch
/// that says it lacks the core, another core or another RetroArch takes over, but never another app.
pub fn usual(system: &str, installed: &HashSet<String>, cores: &Cores) -> Option<String> {
    let mut all = choices(system, installed);
    let better = match all.first() {
        Some(first) if cores.has(first) == Some(false) => {
            let known = all.iter().position(|choice| cores.has(choice) == Some(true));
            known.or_else(|| {
                all.iter().position(|choice| choice.contains('#') && cores.has(choice).is_none())
            })
        }
        _ => None,
    };
    (!all.is_empty()).then(|| all.swap_remove(better.unwrap_or(0)))
}

/// Whether an app is Peanuts Native, which runs its own prepared games.
pub fn is_peanuts(package: &str) -> bool {
    package.starts_with("dev.nxnative.android")
}

/// File name of the RetroArch core to load, from the user's choice or the platform default.
pub fn core_file(system: &str, chosen: &str) -> Option<String> {
    static SUFFIX: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i-u)_libretro(?:_android)?(?:[.]so)?$").expect("valid pattern")
    });
    let chosen = crate::text::trim(chosen);
    let name = if chosen.is_empty() { INDEX.names.get(system)?.core? } else { chosen };
    let name = SUFFIX.replace(name, "");
    let valid = !name.is_empty()
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'));
    valid.then(|| format!("{name}_libretro_android.so"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_system_for_retroarch_offers_its_own_core_first() {
        for platform in PLATFORMS {
            let offered = cores(platform.name);
            if let Some(core) = platform.core {
                assert_eq!(offered.first().map(|(file, _)| *file), Some(core), "{}", platform.name);
            }
            for (file, _) in offered {
                let expected = format!("{file}_libretro_android.so");
                assert_eq!(core_file(platform.name, file), Some(expected));
            }
        }
    }

    #[test]
    fn a_missing_core_makes_room_for_one_that_is_there() {
        let installed = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
        let files = |names: &[&str]| {
            names.iter().map(|name| format!("{name}_libretro_android.so")).collect::<Vec<_>>()
        };
        let (new, old) = ("com.retroarch.aarch64", "com.retroarch");
        let both: HashSet<String> = installed(&[new, old, "com.explusalpha.Snes9xPlus"]);
        let one: HashSet<String> = installed(&[new, "com.explusalpha.Snes9xPlus"]);
        let mut cores = Cores::default();
        let pick = |all, cores: &Cores| usual("SNES", all, cores).expect("there is one");
        // Nobody said anything, as before.
        assert_eq!(pick(&both, &cores), "com.retroarch.aarch64#snes9x");
        cores.set(new, Some(&files(&["bsnes", "mgba"])));
        assert_eq!(pick(&both, &cores), "com.retroarch.aarch64#bsnes");
        assert_eq!(cores.has("com.retroarch.aarch64#snes9x"), Some(false));
        assert_eq!(cores.has("com.retroarch#snes9x"), None);
        assert_eq!(cores.has("com.explusalpha.Snes9xPlus"), None);
        // An empty RetroArch beside one that can't say.
        cores.set(new, Some(&[]));
        assert_eq!(pick(&both, &cores), "com.retroarch#snes9x");
        // Nothing is better, and another app doesn't take over by itself.
        assert_eq!(pick(&one, &cores), "com.retroarch.aarch64#snes9x");
        cores.set(new, None);
        assert_eq!(pick(&both, &cores), "com.retroarch.aarch64#snes9x");
        // The file has another name than the one that would be asked for.
        cores.set(new, Some(&["azahar_libretro.so".to_owned()]));
        assert_eq!(cores.has("com.retroarch.aarch64#azahar"), None);
        assert_eq!(usual("Doom", &HashSet::new(), &cores), None);
    }

    #[test]
    fn the_consoles_from_microsoft_and_the_vita_have_their_folders() {
        assert_eq!(detect("roms/psvita/Tide Runner.psvita"), Some(VITA));
        assert_eq!(detect("roms/xbox/Tide Runner.iso"), Some("Xbox"));
        assert_eq!(detect("roms/xbox360/Tide Runner.iso"), Some(XBOX_360));
        assert_eq!(detect("roms/xbox360/Tide Runner.zar"), Some(XBOX_360));
        assert_eq!(detect("roms/xbox360/Tide Runner.xex"), Some(XBOX_360));
        assert_eq!(detect("roms/xbox360/Tide Runner/default.xex"), Some(XBOX_360));
        assert_eq!(detect("roms/xbox360/Tide Runner/launcher.xex"), None);
        // The same ending as for Atari's computers.
        assert_eq!(detect("roms/atari800/Tide Runner.xex"), Some("Atari 800"));
        assert_eq!(detect("roms/Tide Runner.xex"), Some("Atari 800"));
    }

    #[test]
    fn computer_games_go_by_number() {
        assert_eq!(detect("roms/windows/Portal.steam"), Some(STEAM));
        assert_eq!(detect("roms/pc/Harbor.gog"), Some(PC));
        // Nothing here can open these.
        assert_eq!(detect("roms/pc/Harbor.zip"), None);
        assert_eq!(detect("roms/steam/Harbor.iso"), None);
        let link = pc_link("Steam", "620").unwrap();
        assert_eq!(link, "gamenative://run?appid=620&gamesource=STEAM");
        assert_eq!(steam_number(&link), Some(620));
        assert_eq!(steam_number(&pc_link("gog", "620").unwrap()), None);
        for number in ["", "0", "-4", "+4", "4 5", "x", "99999999999", "4&gamesource=GOG"] {
            assert_eq!(pc_link("steam", number), None, "{number}");
        }
        let all: HashSet<String> = RETROARCH.iter().map(|p| (*p).to_owned()).collect();
        assert!(players(STEAM, &all, true).is_empty());
    }

    #[test]
    fn choices_are_what_is_installed() {
        let installed = |all: &[&str]| all.iter().map(|p| (*p).to_owned()).collect::<HashSet<_>>();
        let found = choices("Switch", &installed(&["dev.nxnative.android.peanuts", "org.other"]));
        assert_eq!(found, ["dev.nxnative.android.peanuts"]);
        let found = choices("PSP", &installed(&["com.retroarch"]));
        assert_eq!(found, ["com.retroarch#ppsspp"]);
        assert_eq!(split(&found[0]), ("com.retroarch", Some("ppsspp")));
        assert_eq!(split("org.ppsspp.ppsspp"), ("org.ppsspp.ppsspp", None));
        assert!(choices("PSP", &HashSet::new()).is_empty());
        // The new name of ARMSX2 comes before the old one.
        let found = choices("PS2", &installed(&["come.nanodata.armsx2", "com.armsx2"]));
        assert_eq!(found, ["com.armsx2", "come.nanodata.armsx2"]);
        // An app for an old system waits until the player picks it, unless it is the only one.
        let found = choices("GBA", &installed(&["it.dbtecno.pizzaboygba", "com.retroarch"]));
        assert_eq!(found[0], "com.retroarch#mgba");
        assert_eq!(found.last().map(String::as_str), Some("it.dbtecno.pizzaboygba"));
        let found = choices("GBA", &installed(&["it.dbtecno.pizzaboygba"]));
        assert_eq!(found, ["it.dbtecno.pizzaboygba"]);
    }

    #[test]
    fn no_player_is_listed_twice() {
        for platform in PLATFORMS {
            let mut seen = HashSet::new();
            for package in platform.players.iter().chain(also(platform.name)).chain(RETROARCH) {
                assert!(seen.insert(package), "{package} for {}", platform.name);
            }
        }
    }
}
