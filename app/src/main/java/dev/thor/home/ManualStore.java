package dev.thor.home;

import android.content.Context;
import android.content.SharedPreferences;
import android.graphics.pdf.PdfRenderer;
import android.net.Uri;
import android.os.ParcelFileDescriptor;

import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.LinkOption;
import java.util.Objects;
import java.util.UUID;
import java.util.function.BooleanSupplier;
import java.util.regex.Pattern;

/** One local manual per Storage.notebookKey. Only copy and remove run on the worker. */
final class ManualStore {
    private static final int LIMIT = 32 * 1024 * 1024;
    private static final Pattern NAME = Pattern.compile(
            "[a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12}\\.pdf");
    private static final String CANCELED = "Manual change canceled.";
    private static final String FAILED = "Couldn’t save the manual. Check storage and try again.";
    private final Context app;

    ManualStore(Context context) {
        app = context.getApplicationContext();
    }

    private static SharedPreferences index(Context context) {
        return context.getSharedPreferences("cartigan_manuals", Context.MODE_PRIVATE);
    }

    private static File directory(Context context) {
        return new File(context.getNoBackupFilesDir(), "manuals");
    }

    private static File localFile(Context context, String name) {
        if (name == null || !NAME.matcher(name).matches()) return null;
        File file = new File(directory(context), name);
        return Files.isRegularFile(file.toPath(), LinkOption.NOFOLLOW_LINKS) ? file : null;
    }

    static Uri uri(Context context, String key) {
        if (key == null || key.isEmpty()) return null;
        try {
            File file = localFile(context, index(context).getString(key, null));
            return file == null ? null : Uri.fromFile(file);
        } catch (RuntimeException unavailable) {
            return null;
        }
    }

    private static boolean active(BooleanSupplier current) {
        return !Thread.currentThread().isInterrupted() && current.getAsBoolean();
    }

    String copy(String key, Uri document, BooleanSupplier current) {
        if (key == null || key.isEmpty() || !active(current)) return CANCELED;
        if (document == null || !"content".equals(document.getScheme())
                || document.getAuthority() == null || document.getAuthority().isEmpty()) {
            return "Choose a PDF from Files.";
        }
        File pending = null;
        try {
            String prior = index(app).getString(key, null);
            File folder = directory(app);
            if (!folder.isDirectory() && !folder.mkdirs() && !folder.isDirectory()) return FAILED;
            File candidate = new File(folder, UUID.randomUUID() + ".pdf");
            if (!candidate.createNewFile()) return FAILED;
            pending = candidate;
            try (InputStream input = app.getContentResolver().openInputStream(document);
                 FileOutputStream output = new FileOutputStream(candidate)) {
                if (input == null) return "Couldn’t read the selected file.";
                byte[] buffer = new byte[32768];
                int total = 0;
                while (true) {
                    if (!active(current)) return CANCELED;
                    int count = input.read(buffer, 0, Math.min(buffer.length, LIMIT + 1 - total));
                    if (count < 0) break;
                    if (count == 0) return "Couldn’t read the selected file.";
                    total += count;
                    if (total > LIMIT) return "Choose a PDF of 32 MiB or less.";
                    output.write(buffer, 0, count);
                }
                if (!active(current)) return CANCELED;
                output.getFD().sync();
            }
            if (!active(current)) return CANCELED;
            try (ParcelFileDescriptor fd = ParcelFileDescriptor.open(candidate, ParcelFileDescriptor.MODE_READ_ONLY);
                 PdfRenderer pdf = new PdfRenderer(fd)) {
                if (pdf.getPageCount() < 1) return "Choose a PDF with at least one page.";
            } catch (IOException | RuntimeException invalid) {
                return "Choose a valid, unlocked PDF.";
            }
            String error = publish(key, prior, candidate.getName(), current);
            if (error != null) return error;
            pending = null;
            return "Game manual saved.";
        } catch (IOException | RuntimeException | OutOfMemoryError failure) {
            return FAILED;
        } finally {
            discard(pending);
        }
    }

    String remove(String key, BooleanSupplier current) {
        if (key == null || key.isEmpty() || !active(current)) return CANCELED;
        try {
            String error = publish(key, index(app).getString(key, null), null, current);
            return error == null ? "Game manual removed." : error;
        } catch (RuntimeException failure) {
            return "Couldn’t remove the manual.";
        }
    }

    // Serialize only the index swap. A slow picker provider never blocks a different import.
    private String publish(String key, String prior, String next, BooleanSupplier current) {
        synchronized (ManualStore.class) {
            SharedPreferences prefs = index(app);
            if (!Objects.equals(prior, prefs.getString(key, null)) || !active(current)) return CANCELED;
            boolean accepted = false;
            try {
                // putString(key, null) removes the entry. Even a failed commit changes memory.
                boolean saved = prefs.edit().putString(key, next).commit();
                if (!active(current)) return CANCELED;
                if (!saved) return next == null ? "Couldn’t remove the manual." : FAILED;
                accepted = true;
            } finally {
                if (!accepted) prefs.edit().putString(key, prior).commit();
            }
            try {
                discard(localFile(app, prior));
            } catch (RuntimeException ignored) {
                // Best-effort cleanup must never invalidate a successful replacement.
            }
            return null;
        }
    }

    private static void discard(File file) {
        if (file != null) {
            try { file.delete(); } catch (SecurityException ignored) {}
        }
    }
}
