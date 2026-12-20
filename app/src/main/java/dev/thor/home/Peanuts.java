package dev.thor.home;

import android.content.ComponentName;
import android.content.pm.ActivityInfo;
import android.content.pm.ApplicationInfo;
import android.content.pm.PackageManager;
import java.util.ArrayList;
import java.util.Collection;
import java.util.LinkedHashSet;
import java.util.List;

/** Peanuts' frontend aliases need not appear among launcher activities.
 * https://github.com/igawa6/peanuts-native/blob/main/peanuts-docs/players/LAUNCHERS.md
 */
final class Peanuts {
    private static final String BASE = "dev.nxnative.android";
    private static final String STABLE = "dev.peanuts.launch.LaunchActivity";

    private Peanuts() {}

    static boolean family(String pkg) {
        return BASE.equals(pkg) || (pkg != null && pkg.startsWith(BASE + "."));
    }

    // The upstream Play package can be shared with related projects. Allow
    // the Plus alias only if it points at the same verified frontend target.
    static ComponentName frontend(PackageManager pm, String pkg) {
        if (!family(pkg)) return null;
        boolean official = BASE.equals(pkg) || (BASE + ".peanuts").equals(pkg);
        for (String name : new String[]{STABLE, pkg + ".Launch"}) {
            if (!official && !(BASE + ".peanuts.plus").equals(pkg) && !STABLE.equals(name)) continue;
            ComponentName component = new ComponentName(pkg, name);
            try {
                ActivityInfo a = pm.getActivityInfo(component, 0);
                ApplicationInfo app = a.applicationInfo;
                if (!a.enabled || !a.exported || app == null || !app.enabled ||
                    (app.flags & ApplicationInfo.FLAG_SUSPENDED) != 0 ||
                    !pkg.equals(a.packageName) || !name.equals(a.name) ||
                    (a.permission != null && !a.permission.isEmpty())) continue;
                if (!official && !(BASE + ".FrontendLaunch").equals(a.targetActivity)) continue;
                return component;
            } catch (PackageManager.NameNotFoundException | SecurityException unavailable) {
                // An older build may have only the other alias.
            }
        }
        return null;
    }

    static List<String> installed(PackageManager pm, List<String> known, Collection<String> visible) {
        LinkedHashSet<String> candidates = new LinkedHashSet<>(known);
        for (String pkg : visible) if (family(pkg)) candidates.add(pkg);
        List<String> matches = new ArrayList<>();
        for (String pkg : candidates) if (frontend(pm, pkg) != null) matches.add(pkg);
        return matches;
    }
}
