package dev.thor.home;

import android.os.CancellationSignal;
import android.util.JsonReader;
import java.io.IOException;
import java.io.StringReader;
import java.util.Set;

/** Stream a committed scan on the writer. Only a bounded summary reaches the dialog. */
final class ScanPreview {
    private static final int LIMIT = 5;
    private ScanPreview() {}

    static String describe(String json, Set<String> missing, CancellationSignal token) throws IOException {
        int total = missing.size(), shown = 0;
        StringBuilder lines = new StringBuilder();
        try (JsonReader rows = new JsonReader(new StringReader(json))) {
            rows.beginArray();
            while (rows.hasNext() && shown < LIMIT) {
                if (token.isCanceled()) throw new IOException("Scan changed");
                String id = "", title = "", system = "";
                rows.beginObject();
                while (rows.hasNext()) {
                    switch (rows.nextName()) {
                        case "id" -> id = rows.nextString();
                        case "title" -> title = rows.nextString();
                        case "system" -> system = rows.nextString();
                        default -> rows.skipValue();
                    }
                }
                rows.endObject();
                if (!missing.remove(id)) continue;
                lines.append('\n').append(label(title, 36, "Untitled"))
                     .append("  ·  ").append(label(system, 18, "Unknown system"));
                shown++;
            }
        }
        if (shown != Math.min(total, LIMIT)) throw new IOException("Index changed");
        if (total > shown) lines.append("\n+ ").append(total - shown).append(" more");
        return lines.toString();
    }

    private static String label(String text, int max, String fallback) {
        // A profile may have been edited externally. Never display a URI,
        // a filesystem path, or control characters that impersonate a button.
        if (text.indexOf('/') >= 0 || text.indexOf('\\') >= 0 ||
            text.regionMatches(true,0,"content:",0,8) || text.regionMatches(true,0,"file:",0,5))
            return fallback;
        StringBuilder out = new StringBuilder();
        int length = 0;
        for (int i = 0; i < text.length();) {
            int ch = text.codePointAt(i);
            i += Character.charCount(ch);
            if (Character.isISOControl(ch) || Character.getType(ch) == Character.FORMAT ||
                    Character.isSpaceChar(ch) || Character.getType(ch) == Character.SURROGATE) ch = ' ';
            if (ch == ' ' && (out.length() == 0 || out.charAt(out.length()-1) == ' ')) continue;
            if (length++ == max) return out.append('…').toString();
            out.appendCodePoint(ch);
        }
        return out.length() == 0 ? fallback : out.toString().trim();
    }
}
