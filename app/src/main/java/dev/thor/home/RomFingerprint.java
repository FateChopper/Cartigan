package dev.thor.home;

import android.app.Activity;
import android.database.Cursor;
import android.net.Uri;
import android.provider.DocumentsContract;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.Locale;
import java.util.UUID;
import java.util.function.BooleanSupplier;

/** Local catalogue identifiers only. The caller opts in before using this worker. */
final class RomFingerprint {
    private RomFingerprint() {}
    private static final int LIMIT = 64 * 1024 * 1024;
    private static final String[] INFO = {
        DocumentsContract.Document.COLUMN_DISPLAY_NAME,
        DocumentsContract.Document.COLUMN_SIZE,
        DocumentsContract.Document.COLUMN_MIME_TYPE
    };
    // Only formats using the unmodified file. See the RetroAchievements
    // developer guide, Game Identification Methods by Console.
    static boolean supported(String system, String filename) {
        if (system == null || filename == null || filename.indexOf('/') >= 0 ||
                filename.indexOf('\\') >= 0 || filename.startsWith(".")) return false;
        int dot = filename.lastIndexOf('.');
        if (dot <= 0) return false;
        String ext = filename.substring(dot + 1).toLowerCase(Locale.ROOT);
        return switch (system) {
            case "GB" -> ext.equals("gb");
            case "GBC" -> ext.equals("gbc");
            case "GBA" -> ext.equals("gba");
            case "N64" -> ext.equals("z64");
            case "Genesis" -> ext.equals("gen") || ext.equals("md");
            case "Master System" -> ext.equals("sms");
            case "Game Gear" -> ext.equals("gg");
            case "Sega 32X" -> ext.equals("32x");
            case "SG-1000" -> ext.equals("sg");
            case "WonderSwan" -> ext.equals("ws") || ext.equals("wsc");
            case "Virtual Boy" -> ext.equals("vb");
            case "Neo Geo Pocket" -> ext.equals("ngp") || ext.equals("ngc");
            case "Atari 2600" -> ext.equals("a26");
            case "Atari Jaguar" -> ext.equals("jag") || ext.equals("j64");
            case "Pokémon Mini" -> ext.equals("min");
            case "ColecoVision" -> ext.equals("col");
            case "Vectrex" -> ext.equals("vec");
            case "Intellivision" -> ext.equals("int");
            default -> false;
        };
    }

    static String read(Activity owner, Storage storage, String id, String system,
                       String uri, BooleanSupplier current) {
        try {
            if (uri == null || id == null || !current.getAsBoolean() || !storage.sameRoot()
                    || !uri.equals(storage.romUri(id)) || !storage.allows(uri)) return "";
            Uri doc = Uri.parse(uri);
            String key = doc.getAuthority() + "/" + DocumentsContract.getDocumentId(doc);
            if (!id.equals("rom-" + UUID.nameUUIDFromBytes(key.getBytes(StandardCharsets.UTF_8)))) return "";
            long expected;
            try (Cursor row = owner.getContentResolver().query(doc, INFO, null, null, null)) {
                if (row == null || !row.moveToFirst() || !supported(system, row.getString(0))
                        || DocumentsContract.Document.MIME_TYPE_DIR.equals(row.getString(2))) return "";
                expected = row.isNull(1) ? -1 : row.getLong(1);
                if (expected == 0 || expected > LIMIT || expected < -1) return "";
            }
            if (!current.getAsBoolean() || !uri.equals(storage.romUri(id))) return "";
            try (InputStream in = owner.getContentResolver().openInputStream(doc)) {
                if (in == null) return "";
                String result = digest(in, expected, current);
                return current.getAsBoolean() && storage.sameRoot() && uri.equals(storage.romUri(id))
                        ? result : "";
            }
        } catch (Exception unavailable) {
            // A removed card or stale grant leaves name matching available.
            return "";
        }
    }

    private static String digest(InputStream in, long expected, BooleanSupplier current) throws Exception {
        MessageDigest md = MessageDigest.getInstance("MD5");
        byte[] data = new byte[64 * 1024];
        int total = 0;
        while (current.getAsBoolean() && !Thread.currentThread().isInterrupted()) {
            int count = in.read(data, 0, Math.min(data.length, LIMIT + 1 - total));
            if (count < 0) {
                if (total == 0 || (expected >= 0 && total != expected)) return "";
                StringBuilder hex = new StringBuilder(32);
                for (byte b : md.digest()) {
                    hex.append(Character.forDigit((b >>> 4) & 15, 16));
                    hex.append(Character.forDigit(b & 15, 16));
                }
                return hex.toString();
            }
            if (count == 0 || total + count > LIMIT || (expected >= 0 && total + count > expected)) return "";
            md.update(data, 0, count);
            total += count;
        }
        return "";
    }
}
