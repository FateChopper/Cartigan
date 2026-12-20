package dev.thor.home;

import java.io.DataInputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.LinkOption;
import java.nio.file.StandardCopyOption;
import java.util.Arrays;
import java.util.Comparator;

/** Public catalogues only. Pass the app's cache directory and a validated response.
 * No account, API key, request URL or local game information is part of the key.
 */
final class CatalogueCache {
    private static final long LIFETIME = 24L * 60 * 60 * 1000;
    private static final int MAX_ENTRY = 8 * 1024 * 1024, BUDGET = 5 * MAX_ENTRY;
    private static final String FOLDER = "cartigan-catalogues-v1";

    private CatalogueCache() {}

    private static File entry(File dir, int console, boolean hashes) {
        return new File(dir, console + (hashes ? "-hashes.bin" : "-names.bin"));
    }

    // Hits never touch the modification time. A daily refresh stays possible
    // even when the player scans the same system several times a day.
    private static boolean fresh(File file, long now) {
        long stamp = file.lastModified();
        return stamp > 0 && stamp <= now && now - stamp <= LIFETIME;
    }

    static synchronized byte[] read(File dir, int console, boolean hashes) {
        if (dir == null || console <= 0) return null;
        try {
            File folder = new File(dir, FOLDER);
            File file = entry(folder, console, hashes);
            if (!Files.isDirectory(folder.toPath(), LinkOption.NOFOLLOW_LINKS)
                    || !Files.isRegularFile(file.toPath(), LinkOption.NOFOLLOW_LINKS)
                    || !fresh(file, System.currentTimeMillis())) return null;
            long size = file.length();
            if (size <= 0 || size > MAX_ENTRY) return null;
            byte[] bytes = new byte[(int) size];
            try (DataInputStream input = new DataInputStream(new FileInputStream(file))) {
                input.readFully(bytes);
                return input.read() == -1 ? bytes : null;
            }
        } catch (IOException | SecurityException unavailable) {
            return null;
        }
    }

    // Staging is in the same directory. Discard interrupted writes and expire
    // old responses first. Never delete the entry being refreshed to make room.
    private static boolean reserve(File folder, File target, int size) {
        File[] files = folder.listFiles(file -> file.getName().matches(
            "[1-9][0-9]*-(names|hashes)[.]bin|pending-.*[.]tmp"));
        if (files == null) return false;
        Arrays.sort(files, Comparator.comparingLong(File::lastModified));
        long now = System.currentTimeMillis(), total = size;
        for (File file : files) {
            if (file.equals(target)) continue;
            long length = file.length();
            if (!Files.isRegularFile(file.toPath(), LinkOption.NOFOLLOW_LINKS)
                    || file.getName().endsWith(".tmp") || !fresh(file, now)
                    || length <= 0 || length > MAX_ENTRY) {
                if (!file.delete() && file.exists()) return false;
            } else total += length;
        }
        for (File file : files) {
            if (total <= BUDGET) break;
            if (file.equals(target) || !file.exists()) continue;
            long length = file.length();
            if (file.delete()) total -= length;
        }
        return total <= BUDGET;
    }

    static synchronized void save(File dir, int console, boolean hashes, byte[] raw) {
        if (dir == null || console <= 0 || raw == null || raw.length == 0 || raw.length > MAX_ENTRY) return;
        File pending = null;
        try {
            File folder = new File(dir, FOLDER);
            if (!folder.mkdirs() && !Files.isDirectory(folder.toPath(), LinkOption.NOFOLLOW_LINKS)) return;
            File file = entry(folder, console, hashes);
            if (!reserve(folder, file, raw.length)) return;
            pending = File.createTempFile("pending-", ".tmp", folder);
            try (FileOutputStream out = new FileOutputStream(pending)) {
                out.write(raw);
                out.getFD().sync();
            }
            Files.move(pending.toPath(), file.toPath(),
                    StandardCopyOption.ATOMIC_MOVE, StandardCopyOption.REPLACE_EXISTING);
            pending = null;
        } catch (IOException | SecurityException unavailable) {
            // Lost or evicted cache data must not fail the scrape.
        } finally {
            if (pending != null) {
                try { pending.delete(); } catch (SecurityException ignored) { }
            }
        }
    }
}
