package dev.thor.cartigan;

import android.content.Context;
import android.content.pm.PackageManager;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;

/**
 * Counts the starts of Cartigan that ended before it worked. After a few in a row, Rescue.java takes
 * over, because a Home app that can't start would leave the player without any.
 */
final class Starts {
    /** How many starts may fail. */
    private static final int LIMIT = 3;
    /** Milliseconds that Cartigan has to run after its first picture, and that it gets for that one. */
    static final long WORKS = 15_000, DRAWS = 40_000;
    /** Milliseconds after which leaving early means nothing bad. */
    static final long LEAVES = 5_000;
    private static final int FRAMES = 40;
    private static boolean listening;
    private final Context context;
    /** Whether a start is written down that isn't over. */
    private boolean open;
    /** The last one ended before it showed whether Cartigan works. */
    private boolean unsure;

    Starts(Context context) { this.context = context.getApplicationContext(); }

    private static File file(Context context) { return new File(context.getNoBackupFilesDir(), "starts.txt"); }

    /** Where the place of the last crash is, for the report. */
    static File crash(Context context) { return new File(context.getNoBackupFilesDir(), "crash.txt"); }

    /** The number of failed starts of this version of Cartigan. A new one starts from nothing. */
    private static int failed(Context context) {
        try {
            String[] parts = new String(Files.readAllBytes(file(context).toPath()), StandardCharsets.UTF_8).trim().split(" ");
            return parts.length == 2 && parts[0].equals(installed(context)) ? Integer.parseInt(parts[1]) : 0;
        } catch (IOException | NumberFormatException none) {
            return 0;
        }
    }

    private static String installed(Context context) {
        try {
            return String.valueOf(context.getPackageManager().getPackageInfo(context.getPackageName(), 0).lastUpdateTime);
        } catch (PackageManager.NameNotFoundException never) {
            return "0";
        }
    }

    private static void write(Context context, int failed) {
        File next = new File(context.getNoBackupFilesDir(), "starts.txt.next");
        try (FileOutputStream out = new FileOutputStream(next)) {
            out.write((installed(context) + " " + failed).getBytes(StandardCharsets.UTF_8));
            // A crash of the graphics driver can take the whole device along.
            out.getFD().sync();
        } catch (IOException full) {
            // The older number stays.
            return;
        }
        if (!next.renameTo(file(context))) next.delete();
    }

    static boolean broken(Context context) { return failed(context) >= LIMIT; }

    /** One more try. If that fails too, the way out is there again at once. */
    static void again(Context context) { write(context, LIMIT - 1); }

    /** Cartigan starts as if nothing had happened before. */
    static void afresh(Context context) { write(context, 0); }

    /** Everything after this call has to work. Returns whether the start before this one did. */
    boolean begin() {
        int before = failed(context);
        open = true;
        write(context, before + 1);
        listen(context);
        return before == 0;
    }

    /** Cartigan is in front again. If it left too soon the last time, this counts as a start too. */
    void resume() {
        if (unsure) begin();
        unsure = false;
    }

    /** Cartigan was in front long enough. */
    void worked() {
        if (!open) return;
        open = false;
        write(context, 0);
    }

    /** Android or the player went on before it was clear. That says nothing, and what failed before still counts. */
    void left() {
        if (!open) return;
        open = false;
        unsure = true;
        write(context, Math.max(0, failed(context) - 1));
    }

    /** Nothing ever came on the screen. */
    void failed() {
        open = false;
        write(context, LIMIT);
    }

    /** Writes down where Cartigan crashed: names from its code, and never the message, because that could hold something private. */
    private static synchronized void listen(Context context) {
        if (listening) return;
        listening = true;
        Thread.UncaughtExceptionHandler usual = Thread.getDefaultUncaughtExceptionHandler();
        Thread.setDefaultUncaughtExceptionHandler((thread, problem) -> {
            try (FileOutputStream out = new FileOutputStream(crash(context))) {
                StringBuilder text = new StringBuilder();
                Throwable cause = problem;
                for (int depth = 0; cause != null && depth < 4; depth++, cause = cause.getCause()) {
                    text.append(cause.getClass().getName()).append('\n');
                    StackTraceElement[] frames = cause.getStackTrace();
                    for (int i = 0; i < Math.min(frames.length, FRAMES); i++) text.append("  ").append(frames[i]).append('\n');
                }
                out.write(text.toString().getBytes(StandardCharsets.UTF_8));
            } catch (Throwable worse) {
                // The usual end follows anyway.
            }
            if (usual != null) usual.uncaughtException(thread, problem);
        });
    }
}
