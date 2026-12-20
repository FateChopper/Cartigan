package dev.thor.home;

import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;

/** Pure sizing and bookmark rules shared by the lower-screen reader and its tests. */
final class ManualPage {
    private ManualPage() {}

    // One ARGB page costs at most 9 MiB. Long, narrow pages must also fit a texture.
    static final int PIXELS = 2304 * 1024;
    static final int SIDE = 2048;

    static int[] raster(int width, int height) {
        if (width <= 0 || height <= 0) throw new IllegalArgumentException("Empty page");
        double scale = Math.min(SIDE / (double) Math.max(width, height),
                Math.sqrt(PIXELS / ((double) width * height)));
        return new int[]{Math.max(1, (int) (width * scale)), Math.max(1, (int) (height * scale))};
    }

    static int index(int requested, int pages) {
        if (pages < 1) throw new IllegalArgumentException("No pages");
        return Math.max(0, Math.min(requested, pages - 1));
    }

    static String bookmark(String key, String document) {
        try {
            MessageDigest hash = MessageDigest.getInstance("SHA-256");
            hash.update(key.getBytes(StandardCharsets.UTF_8));
            hash.update((byte) 0);
            byte[] bytes = hash.digest(document.getBytes(StandardCharsets.UTF_8));
            StringBuilder id = new StringBuilder(64);
            for (byte b : bytes) {
                id.append(Character.forDigit((b & 255) >> 4, 16));
                id.append(Character.forDigit(b & 15, 16));
            }
            return id.toString();
        } catch (NoSuchAlgorithmException impossible) {
            throw new AssertionError(impossible);
        }
    }

    // Small private history, newest first. A new import has a different document ID.
    static int resume(String history, String id) {
        for (String entry : history.split("\n")) {
            if (!entry.startsWith(id + "=")) continue;
            try { return Math.max(0, Integer.parseInt(entry.substring(id.length() + 1))); }
            catch (NumberFormatException invalid) { return 0; }
        }
        return 0;
    }

    static String remember(String history, String id, int page) {
        StringBuilder saved = new StringBuilder(id).append('=').append(page);
        int count = 1;
        for (String entry : history.split("\n")) {
            if (entry.isEmpty() || entry.startsWith(id + "=") || entry.length() > 75) continue;
            saved.append('\n').append(entry);
            if (++count == 128) break;
        }
        return saved.toString();
    }

    static int turn(float dx, float dy, float minimum) {
        return Math.abs(dx) >= minimum && Math.abs(dx) > 1.6f * Math.abs(dy) ? (dx < 0 ? 1 : -1) : 0;
    }

    // Center the tapped text where the edges allow it. Never reveal the background by panning.
    static float focus(float touch, float oldOrigin, float oldSpan, float pane, float newSpan) {
        return clamp(pane * .5f - (touch - oldOrigin) / oldSpan * newSpan, pane, newSpan);
    }

    static float clamp(float origin, float pane, float paper) {
        return paper <= pane ? (pane - paper) * .5f : Math.max(pane - paper, Math.min(0, origin));
    }
}
