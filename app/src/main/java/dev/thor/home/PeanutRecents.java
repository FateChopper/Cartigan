package dev.thor.home;

import android.content.Context;
import android.content.pm.LauncherApps;
import android.content.pm.ShortcutInfo;
import android.os.Process;
import android.os.UserHandle;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Locale;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Optional hints from a verified frontend in the current Android profile. */
final class PeanutRecents {
    private static final Pattern BASE = Pattern.compile(
        "(?i)(?:(?:peanuts[._:-])?(?:game|recent|title)[._:-])?(01[0-9a-f]{11}000)");
    private PeanutRecents() {}

    // Called on the app discovery worker. Never prompt for launcher privileges.
    static List<String> read(Context context, String pkg) {
        try {
            LauncherApps apps = context.getSystemService(LauncherApps.class);
            if (apps == null || !apps.hasShortcutHostPermission()) return Collections.emptyList();
            UserHandle user = Process.myUserHandle();
            LauncherApps.ShortcutQuery query = new LauncherApps.ShortcutQuery()
                .setPackage(pkg).setQueryFlags(LauncherApps.ShortcutQuery.FLAG_MATCH_DYNAMIC);
            List<ShortcutInfo> rows = apps.getShortcuts(query, user);
            if (rows == null) return Collections.emptyList();
            List<String> matches = new ArrayList<>(4);
            for (ShortcutInfo row : rows) {
                if (row == null || !pkg.equals(row.getPackage()) || !user.equals(row.getUserHandle())
                    || !row.isEnabled() || !row.isDynamic()) continue;
                Matcher match = BASE.matcher(row.getId());
                if (!match.matches()) continue;
                String id = match.group(1).toUpperCase(Locale.ROOT);
                if (!matches.contains(id)) matches.add(id);
                if (matches.size() == 4) break;
            }
            return matches;
        } catch (RuntimeException unavailable) {
            // The default launcher, profile or package can change between calls.
            return Collections.emptyList();
        }
    }
}
