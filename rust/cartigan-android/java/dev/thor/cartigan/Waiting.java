package dev.thor.cartigan;

import android.app.ActivityManager;
import android.content.Context;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

/**
 * Whether an emulator that holds a waiting game is still running. Android does not let a normal
 * app read another package's exit reasons, and from Android 8 it only lists this app's own
 * processes. This check reports a game as gone only when Android actually shows that its emulator
 * is not running. Otherwise the game stays marked as waiting, and the paused page still says that
 * Android may close it.
 */
final class Waiting {
    private Waiting() {}

    /** Packages whose process is missing, or an empty list when Android will not say. */
    static String[] gone(Context context, String waiting) {
        if (waiting == null || waiting.isEmpty()) return new String[0];
        ActivityManager manager = context.getSystemService(ActivityManager.class);
        List<ActivityManager.RunningAppProcessInfo> running = manager.getRunningAppProcesses();
        if (running == null || running.isEmpty()) return new String[0];
        String own = context.getPackageName();
        Set<String> seen = new HashSet<>();
        boolean others = false;
        for (ActivityManager.RunningAppProcessInfo one : running) {
            if (one.processName == null) continue;
            String packageName = one.processName.split(":")[0];
            seen.add(packageName);
            if (!packageName.equals(own) && one.uid != android.os.Process.myUid()) others = true;
        }
        // Only this app is visible, so nothing can be said about the emulators.
        if (!others) return new String[0];
        List<String> gone = new ArrayList<>();
        for (String line : waiting.split("\n")) {
            String packageName = line.split(" ")[0];
            if (!packageName.isEmpty() && !seen.contains(packageName)) gone.add(packageName);
        }
        return gone.toArray(new String[0]);
    }
}
