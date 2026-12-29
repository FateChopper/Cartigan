package dev.thor.cartigan;

import android.app.ActivityManager;
import android.app.ApplicationExitInfo;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.net.Uri;
import android.os.Build;
import android.view.Display;
import java.io.File;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.Map;
import java.util.TreeMap;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * What a report of an issue needs from Android, see `issue.rs`. A report is public, so this has only
 * the names of the device and places in Cartigan's own code, and never a message, a path or a game.
 */
final class Reports {
    private Reports() {}

    private static final Uri PAGE = Uri.parse("https://github.com/FateChopper/Cartigan/issues/new");

    /** GitHub's page for a new issue, filled in. Nothing is sent before the player presses Submit there. */
    static Intent page(String title, String body) {
        return new Intent(Intent.ACTION_VIEW, PAGE.buildUpon().appendQueryParameter("title", title).appendQueryParameter("body", body).build());
    }

    static String facts(Context context) {
        JSONObject facts = new JSONObject();
        try {
            long since = installed(context);
            facts.put("device", Build.MANUFACTURER + ' ' + Build.MODEL);
            facts.put("android", Build.VERSION.RELEASE);
            // A system that somebody built at home has their name on that computer in it.
            facts.put("firmware", Build.DISPLAY.replaceAll("\\beng\\.\\S+", "eng"));
            facts.put("screens", screens(context));
            facts.put("problem", read(new File(context.getNoBackupFilesDir(), "problem.txt"), since));
            facts.put("crash", place(read(Starts.crash(context), since)));
            facts.put("ended", ended(context, since));
        } catch (JSONException | RuntimeException partial) {
            // The rest still helps.
        }
        return facts.toString();
    }

    /** When this version came. What went wrong before that belongs to another one. */
    private static long installed(Context context) {
        try {
            return context.getPackageManager().getPackageInfo(context.getPackageName(), 0).lastUpdateTime;
        } catch (PackageManager.NameNotFoundException never) {
            return Long.MAX_VALUE;
        }
    }

    private static String read(File file, long since) {
        if (file.lastModified() < since) return "";
        try {
            return new String(Files.readAllBytes(file.toPath()), StandardCharsets.UTF_8);
        } catch (IOException none) {
            return "";
        }
    }

    /** The kind of a crash and the first place of it in Cartigan's code, from what Starts.java wrote down. */
    static String place(String crash) {
        String own = "dev.thor.cartigan.", kind = "", first = "";
        for (String line : crash.split("\n")) {
            String text = line.trim();
            // The last one is the cause of those before it.
            if (!line.startsWith(" ") && !text.isEmpty()) kind = text.substring(text.lastIndexOf('.') + 1);
            else if (first.isEmpty() && text.startsWith(own)) first = text.substring(own.length());
        }
        return first.isEmpty() ? kind : kind + ", " + first;
    }

    /** How often Cartigan ended by itself since then, and how. */
    private static String ended(Context context, long since) {
        if (Build.VERSION.SDK_INT < 30) return "";
        Map<String, Integer> counts = new TreeMap<>();
        for (ApplicationExitInfo end : context.getSystemService(ActivityManager.class).getHistoricalProcessExitReasons(null, 0, 12)) {
            String how = switch (end.getReason()) {
                case ApplicationExitInfo.REASON_CRASH -> "crash";
                case ApplicationExitInfo.REASON_CRASH_NATIVE -> "crash in the library";
                case ApplicationExitInfo.REASON_ANR -> "stopped answering";
                case ApplicationExitInfo.REASON_LOW_MEMORY -> "memory was needed";
                case ApplicationExitInfo.REASON_INITIALIZATION_FAILURE -> "couldn't begin";
                default -> null;
            };
            if (how != null && end.getTimestamp() >= since) counts.merge(how, 1, Integer::sum);
        }
        StringBuilder text = new StringBuilder();
        counts.forEach((how, count) -> text.append(text.length() == 0 ? "" : ", ").append(how).append(' ').append(count).append(count == 1 ? " time" : " times"));
        return text.toString();
    }

    private static String screens(Context context) {
        StringBuilder text = new StringBuilder();
        for (Display display : Displays.manager(context).getDisplays()) {
            // Another app can make screens of its own. They have names, and aren't the device's.
            if ((display.getFlags() & Display.FLAG_PRIVATE) != 0) continue;
            Display.Mode mode = display.getMode();
            text.append(text.length() == 0 ? "" : ", ").append(display.getDisplayId()).append(" type ").append(Displays.type(display))
                    .append(' ').append(mode.getPhysicalWidth()).append(" by ").append(mode.getPhysicalHeight());
            if (Displays.own(context).stream().anyMatch(own -> own.getDisplayId() == display.getDisplayId())) {
                text.append(Displays.isLower(context, display) ? " lower" : " upper");
            }
        }
        return text.toString();
    }
}
