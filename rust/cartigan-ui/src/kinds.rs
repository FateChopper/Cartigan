//! Sorts Android apps into kinds, by what Android says about them and by well-known names.

use crate::app::AppEntry;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Emulators,
    Games,
    Media,
    Social,
    Internet,
    Stores,
    Tools,
}

/// Parts of package names. The first kind with a match wins.
const KNOWN: [(Kind, &[&str]); 7] = [
    (
        Kind::Emulators,
        &[
            "retroarch",
            "dolphin",
            "ppsspp",
            "melonds",
            "drastic",
            "azahar",
            "citra",
            "lime3ds",
            "mandarine",
            "eden",
            "yuzu",
            "suyu",
            "sudachi",
            "citron",
            "skyline",
            "ryujinx",
            "kenjinx",
            "aethersx2",
            "nethersx2",
            "armsx2",
            "duckstation",
            "epsxe",
            "fpse",
            "mupen64",
            "m64plus",
            "redream",
            "flycast",
            "cemu",
            "vita3k",
            "winlator",
            "gamehub",
            "gamenative",
            "mobox",
            "exagear",
            "dosbox",
            "scummvm",
            "yabasanshiro",
            "myboy",
            "pizzaboy",
            "johnemulators",
            "snes9x",
            "nesemu",
            "nostalgia",
            "emulator",
            ".emu.",
            "emubox",
            "mame",
            "openbor",
            "easyrpg",
            "rpcsx",
            "rpcs3",
            "xemu",
            "ax360e",
            "aps3e",
            "melondual",
            "seedlessds",
            "noods",
            "borked3ds",
            "benjisc",
            "joey64",
            "gopher64",
            "emucore",
            "primehack",
            "xendroid",
            "haku_x",
            "x1box",
            "xanite",
            "explusalpha",
            "pceemu",
            "linkboy",
            "droiddeck",
        ],
    ),
    (
        Kind::Stores,
        &[
            "com.android.vending",
            "fdroid",
            "aurora.store",
            "obtainium",
            "uptodown",
            "aptoide",
            "amazon.venezia",
            "epicgames.portal",
            "apkmirror",
            "apkpure",
            "galaxyapps",
            "accrescent",
            "gog.",
        ],
    ),
    (
        Kind::Games,
        &[
            "steamlink",
            "moonlight",
            "artemis",
            "xcloud",
            "gamepass",
            "geforcenow",
            "chiaki",
            "remoteplay",
            "psplay",
            "xbox",
            "portmaster",
            "minecraft",
            "com.valvesoftware",
            "parsec",
        ],
    ),
    (
        Kind::Social,
        &[
            "discord",
            "whatsapp",
            "telegram",
            "signal",
            "messenger",
            "instagram",
            "facebook",
            "reddit",
            "twitter",
            "bluesky",
            "xyz.blueskyweb",
            "mastodon",
            "snapchat",
            "tiktok",
            "musically",
            "threads",
            "messaging",
            "com.android.mms",
            "dialer",
            "contacts",
        ],
    ),
    (
        Kind::Media,
        &[
            "youtube",
            "spotify",
            "netflix",
            "disney",
            "primevideo",
            "avod",
            "hulu",
            "hbomax",
            "wbd.stream",
            "crunchyroll",
            "plex",
            "jellyfin",
            "emby",
            "kodi",
            "nuvio",
            "stremio",
            "videolan",
            "mxtech",
            "twitch",
            "tidal",
            "deezer",
            "soundcloud",
            "podcast",
            "gallery",
            "photos",
            "camera",
            "music",
            "video",
            "tachiyomi",
            "mihon",
            "kindle",
            "audible",
        ],
    ),
    (
        Kind::Internet,
        &[
            "chrome",
            "firefox",
            "fennec",
            "browser",
            "brave",
            "opera",
            "duckduckgo",
            "vivaldi",
            "emmx",
            "gm",
            "mail",
            "outlook",
            "maps",
            "googlequicksearchbox",
            "translate",
            "news",
        ],
    ),
    (Kind::Tools, &[]),
];

impl Kind {
    pub const ALL: [Self; 7] = [
        Self::Emulators,
        Self::Games,
        Self::Media,
        Self::Social,
        Self::Internet,
        Self::Stores,
        Self::Tools,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Emulators => "Emulators",
            Self::Games => "Games",
            Self::Media => "Media",
            Self::Social => "Social",
            Self::Internet => "Internet",
            Self::Stores => "Stores",
            Self::Tools => "Tools",
        }
    }

    pub fn of(app: &AppEntry) -> Self {
        let name = app.package.to_ascii_lowercase();
        let fits = |part: &&str| match part.len() {
            // Short ones only count as a whole part of the name.
            0..=3 => name.split('.').any(|own| own == part.trim_matches('.')),
            _ => name.contains(*part),
        };
        let known = KNOWN.iter().find(|(_, parts)| parts.iter().any(fits));
        if let Some((kind, _)) = known {
            return *kind;
        }
        match app.category {
            0 => Self::Games,
            1..=3 => Self::Media,
            4 => Self::Social,
            5 | 6 => Self::Internet,
            _ if app.media => Self::Media,
            _ => Self::Tools,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apps_land_where_a_player_looks_for_them() {
        for (package, category, kind) in [
            ("com.retroarch.aarch64", -1, Kind::Emulators),
            ("org.dolphinemu.dolphinemu", 0, Kind::Emulators),
            ("me.magnum.melonds", 0, Kind::Emulators),
            ("com.explusalpha.NesEmu", -1, Kind::Emulators),
            ("com.android.vending", -1, Kind::Stores),
            ("com.valvesoftware.steamlink", 0, Kind::Games),
            ("com.discord", 4, Kind::Social),
            ("com.google.android.youtube", 2, Kind::Media),
            ("com.google.android.gm", 7, Kind::Internet),
            ("com.android.settings", -1, Kind::Tools),
            ("com.supercell.clash", 0, Kind::Games),
            ("com.gmail.someone.calculator", 7, Kind::Internet),
            ("org.example.notes", 7, Kind::Tools),
        ] {
            let app = AppEntry { package: package.into(), category, ..AppEntry::default() };
            assert_eq!(Kind::of(&app), kind, "{package}");
        }
    }
}
