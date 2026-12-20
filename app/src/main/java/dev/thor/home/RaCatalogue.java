package dev.thor.home;

import org.json.JSONArray;
import org.json.JSONObject;
import java.util.HashMap;
import java.util.Locale;
import java.util.Map;
import java.util.regex.Pattern;

/** One system's API_GetGameList response, indexed once on the scrape worker. */
final class RaCatalogue {
    private static final Pattern HASH = Pattern.compile("[0-9a-fA-F]{32}");
    private static final Pattern ICON = Pattern.compile("/Images/0*[1-9][0-9]*[.]png");
    private final Map<String,Hit> hashes = new HashMap<>();
    private final Map<String,Hit> names = new HashMap<>();

    // Canonical Cartigan system names and RetroAchievements /system/{id} identifiers.
    // Leave unsupported systems to the existing providers instead of guessing a family.
    static int console(String system) {
        if (system == null) return 0;
        return switch (system) {
            case "Genesis" -> 1;
            case "N64" -> 2;
            case "SNES" -> 3;
            case "GB" -> 4;
            case "GBA" -> 5;
            case "GBC" -> 6;
            case "NES" -> 7;
            case "PC Engine" -> 8;
            case "Sega CD" -> 9;
            case "Sega 32X" -> 10;
            case "Master System" -> 11;
            case "PS1" -> 12;
            case "Lynx" -> 13;
            case "Neo Geo Pocket" -> 14;
            case "Game Gear" -> 15;
            case "GameCube" -> 16;
            case "Atari Jaguar" -> 17;
            case "NDS" -> 18;
            case "Wii" -> 19;
            case "PS2" -> 21;
            case "Odyssey 2" -> 23;
            case "Pokémon Mini" -> 24;
            case "Atari 2600" -> 25;
            case "Arcade" -> 27;
            case "Virtual Boy" -> 28;
            case "MSX" -> 29;
            case "SG-1000" -> 33;
            case "Amstrad CPC" -> 37;
            case "Saturn" -> 39;
            case "Dreamcast" -> 40;
            case "PSP" -> 41;
            case "3DO" -> 43;
            case "ColecoVision" -> 44;
            case "Intellivision" -> 45;
            case "Vectrex" -> 46;
            case "PC-88" -> 47;
            case "PC-FX" -> 49;
            case "Atari 7800" -> 51;
            case "WonderSwan" -> 53;
            case "PC Engine CD" -> 76;
            default -> 0;
        };
    }

    static final class Hit {
        final long id;
        final String title, icon;
        final boolean byHash;

        private Hit(long id, String title, String icon, boolean byHash) {
            this.id = id;
            this.title = title;
            this.icon = icon;
            this.byHash = byHash;
        }
    }

    private static String digest(String value) {
        if (value == null || value.length() != 32 || !HASH.matcher(value).matches()
                || "00000000000000000000000000000000".equals(value)) return "";
        return value.toLowerCase(Locale.ROOT);
    }

    // A conflicting key stays ambiguous even if a later row repeats the first game.
    private static void remember(Map<String,Hit> index, String key, Hit entry) {
        if (key.isEmpty()) return;
        if (!index.containsKey(key)) index.put(key,entry);
        else {
            Hit prior = index.get(key);
            if (prior != null && prior.id != entry.id) index.put(key,null);
        }
    }

    static RaCatalogue parse(int console, JSONArray response) {
        RaCatalogue result = new RaCatalogue();
        if (console <= 0 || response == null) return result;
        for (int i=0; i<response.length(); i++) {
            JSONObject row = response.optJSONObject(i);
            if (row == null || row.optInt("ConsoleID",0) != console) continue;
            long id = row.optLong("ID",0);
            if (id <= 0 || !(row.opt("Title") instanceof String raw)) continue;
            String title = raw.trim();
            if (title.contains("[Subset") || title.contains("~Subset~")) continue;
            String key = ScrapeNames.key(title);
            if (key.isEmpty()) continue;
            String icon = row.optString("ImageIcon","");
            if (icon.length() > 32 || !ICON.matcher(icon).matches()) icon = "";
            remember(result.names,key,new Hit(id,title,icon,false));
            JSONArray values = row.optJSONArray("Hashes");
            if (values == null || values.length() == 0) continue;
            Hit hit = new Hit(id,title,icon,true);
            for (int j=0; j<values.length(); j++) {
                remember(result.hashes,digest(values.optString(j,"")),hit);
            }
        }
        return result;
    }

    boolean isEmpty() {
        return hashes.isEmpty() && names.isEmpty();
    }

    Hit resolve(String md5, String title) {
        String key = digest(md5);
        if (!key.isEmpty() && hashes.containsKey(key)) return hashes.get(key);
        return names.get(ScrapeNames.key(title));
    }
}
