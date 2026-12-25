package dev.thor.cartigan;

import android.app.Activity;
import android.app.ActivityOptions;
import android.content.ActivityNotFoundException;
import android.content.ClipData;
import android.content.ComponentName;
import android.content.Intent;
import android.content.pm.ActivityInfo;
import android.content.pm.PackageManager;
import android.content.pm.ResolveInfo;
import android.net.Uri;
import android.provider.DocumentsContract;
import java.util.Locale;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Hands a game to an emulator. The intents come from Cartigan R370 and from the emulator list of
 * ES-DE for Android. Nothing is copied or installed.
 */
final class Launcher {
    private static final String RETROARCH = "com.retroarch.browser.retroactivity.RetroActivityFuture";
    private static final String CITRA = "org.citra.citra_emu.activities.EmulationActivity";
    private static final String YUZU = "org.yuzu.yuzu_emu.activities.EmulationActivity";
    /** The title ID of a Switch game in a file name. */
    private static final Pattern TITLE = Pattern.compile("\\[([0-9a-f]{16})]");
    private final Activity activity;
    private final PackageManager packages;

    Launcher(Activity activity) {
        this.activity = activity;
        packages = activity.getPackageManager();
    }

    boolean installed(String name) {
        try {
            return packages.getApplicationInfo(name, 0).enabled;
        } catch (PackageManager.NameNotFoundException missing) {
            return false;
        }
    }

    /** Starts a game on a display. Returns what went wrong, or null. */
    String play(String uri, String system, String player, String core, boolean resume, int display) {
        if (player == null) return computer(uri) ? "This is a computer game. Install GameNative to play it here." : "No emulator for " + system + " is installed. Pick one in Settings.";
        try {
            // Asking again could start a computer game a second time.
            if (resume && computer(uri) && bringBack(player, display)) return null;
            Intent intent = intent(Uri.parse(uri), system, player, core);
            intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
            // RetroArch compares the game itself and keeps running if it is the same one. The
            // others start over when their task is cleared.
            if (computer(uri)) intent.addFlags(Intent.FLAG_ACTIVITY_CLEAR_TOP);
            else if (!resume && !player.startsWith("com.retroarch")) intent.addFlags(Intent.FLAG_ACTIVITY_CLEAR_TASK);
            if (resume && !player.startsWith("com.retroarch") && !repeatable(intent) && bringBack(player, display)) return null;
            activity.startActivity(intent, ActivityOptions.makeBasic().setLaunchDisplayId(display).toBundle());
            return null;
        } catch (ActivityNotFoundException missing) {
            return "This emulator can't open games from Cartigan. Pick another one in Settings.";
        } catch (SecurityException denied) {
            return "Android blocked access to this game. Choose your ROMs folder again in Settings.";
        } catch (RuntimeException broken) {
            return "The emulator didn't start. Open it once by itself, then try again.";
        }
    }

    /**
     * Whether sending the same intent again only brings the game back. Android does that when the
     * game's page is an ordinary one, and starts the game if the emulator is gone. Other pages would
     * get the game a second time and could start it over.
     */
    private boolean repeatable(Intent intent) {
        ResolveInfo page = packages.resolveActivity(intent, 0);
        return page != null && page.activityInfo.launchMode == ActivityInfo.LAUNCH_MULTIPLE;
    }

    /**
     * Shows an emulator's running task as it is, the way Home screens do. Without the reset flag
     * Android would open the emulator's menu on top of the game.
     */
    private boolean bringBack(String player, int display) {
        Intent running = packages.getLaunchIntentForPackage(player);
        if (running == null) return false;
        activity.startActivity(running.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_RESET_TASK_IF_NEEDED),
                ActivityOptions.makeBasic().setLaunchDisplayId(display).toBundle());
        return true;
    }

    boolean open(String player, int display) {
        Intent intent = packages.getLaunchIntentForPackage(player);
        if (intent == null) return false;
        try {
            activity.startActivity(intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_RESET_TASK_IF_NEEDED),
                    ActivityOptions.makeBasic().setLaunchDisplayId(display).toBundle());
            return true;
        } catch (RuntimeException unavailable) {
            return false;
        }
    }

    private Intent intent(Uri game, String system, String p, String core) {
        String uri = game.toString();
        if (computer(uri)) return computer(game, p);
        Intent i = new Intent(Intent.ACTION_VIEW, game).setPackage(p)
                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
        i.setClipData(ClipData.newRawUri("Game", game));
        if (p.startsWith("com.retroarch")) {
            return retroArch(i, game, p, core);
        } else if (p.startsWith("dev.nxnative.android")) {
            return peanuts(i, game, p);
        } else if (p.equals("xyz.aethersx2.android") || p.equals("com.github.stenzek.duckstation")) {
            i.setAction(Intent.ACTION_MAIN).setClassName(p, p + ".EmulationActivity")
                    .putExtra("bootPath", uri).putExtra("resumeState", false);
        } else if (system.equals("3DS")) {
            target(i, p, CITRA, p + ".activities.EmulationActivity");
        } else if (system.equals("Switch")) {
            if (target(i, p, YUZU, p + ".activities.EmulationActivity")) i.setAction("android.nfc.action.TECH_DISCOVERED");
        } else if (p.startsWith("org.dolphinemu.")) {
            if (target(i, p, "org.dolphinemu.dolphinemu.ui.main.TvMainActivity", "org.dolphinemu.dolphinemu.ui.main.MainActivity"))
                i.setAction(Intent.ACTION_MAIN).putExtra("AutoStartFile", uri);
        } else if (p.equals("info.cemu.cemu")) {
            target(i, p, p + ".emulation.EmulationActivity");
        } else if (p.startsWith("me.magnum.melon")) {
            target(i, p, "me.magnum.melonds.ui.emulator.EmulatorActivity");
            i.setAction("me.magnum.melonds.LAUNCH_ROM").putExtra("uri", uri);
        } else if (p.equals("com.dsemu.drastic")) {
            target(i, p, p + ".DraSticActivity");
        } else if (p.startsWith("org.mupen64plusae.v3.")) {
            target(i, p, "paulscode.android.mupen64plusae.SplashActivity");
        } else if (p.startsWith("org.devmiyax.yabasanshioro2")) {
            if (target(i, p, "org.uoyabause.android.Yabause")) i.putExtra("org.uoyabause.android.FileNameUri", uri);
        } else if (p.equals("com.flycast.emulator")) {
            target(i, p, p + ".MainActivity", "com.reicast.emulator.MainActivity");
        } else if (p.startsWith("org.ppsspp.")) {
            i.addCategory(Intent.CATEGORY_DEFAULT);
            target(i, p, "org.ppsspp.ppsspp.PpssppActivity");
        } else if (p.startsWith("com.armsx3")) {
            target(i, p, "com.armsx2.Main", "com.armsx2.MainActivity", "com.armsx3.MainActivity");
        } else if (p.startsWith("come.nanodata.armsx2")) {
            target(i, p, "com.armsx2.MainActivity", "kr.co.iefriends.pcsx2.MainActivity", "kr.co.iefriends.pcsx2.activities.MainActivity");
        } else if (p.startsWith("com.nanodata.armsx")) {
            i.putExtra("bootPath", uri);
        }
        return i;
    }

    /** Whether a link leads to a game for a computer, by the number that its shop gave it. */
    static boolean computer(String uri) {
        return uri.startsWith("gamenative:");
    }

    /** GameNative and GameHub install a game themselves if it isn't there yet. */
    private Intent computer(Uri game, String p) {
        String number = game.getQueryParameter("appid");
        if (p.equals("gamehub.lite")) {
            return new Intent("gamehub.lite.LAUNCH_GAME")
                    .setClassName(p, "com.xj.landscape.launcher.ui.gamedetail.GameDetailActivity")
                    .putExtra("steamAppId", number).putExtra("localGameId", number).putExtra("autoStartGame", true);
        }
        return new Intent("app.gamenative.LAUNCH_GAME").setClassName(p, "app.gamenative.MainActivity")
                .putExtra("app_id", Integer.parseInt(number)).putExtra("game_source", game.getQueryParameter("gamesource"));
    }

    private Intent retroArch(Intent i, Uri game, String p, String core) {
        if (core == null) throw new ActivityNotFoundException("No core");
        String data;
        try {
            data = packages.getApplicationInfo(p, 0).dataDir;
        } catch (PackageManager.NameNotFoundException missing) {
            throw new ActivityNotFoundException(p);
        }
        // Only newer builds read links. A plain path works in all of them.
        String path = path(game);
        return i.setClassName(p, RETROARCH)
                .putExtra("ROM", path == null ? game.toString() : path)
                .putExtra("LIBRETRO", data + "/cores/" + core)
                .putExtra("CONFIGFILE", "/storage/emulated/0/Android/data/" + p + "/files/retroarch.cfg");
    }

    /**
     * Peanuts Native starts a game that it prepared, and opens its own Home for one that it didn't.
     * See its peanuts-docs/players/LAUNCHERS.md.
     */
    private Intent peanuts(Intent i, Uri game, String p) {
        if (!target(i, p, "dev.peanuts.launch.LaunchActivity", p + ".Launch")) throw new ActivityNotFoundException(p);
        String path = path(game);
        String name = path == null ? game.getLastPathSegment() : path;
        String lower = name == null ? "" : name.toLowerCase(Locale.ROOT);
        Matcher title = TITLE.matcher(lower);
        if (!lower.endsWith(".nup") && !lower.endsWith(".nutshell") && title.find()) {
            // A dump can be an update, and those only differ in the last digits.
            long id = Long.parseUnsignedLong(title.group(1), 16) & ~0x1FFFL;
            i.setData(null).setClipData(null);
            return i.setAction(Intent.ACTION_MAIN).putExtra("title_id", String.format(Locale.ROOT, "%016X", id));
        }
        // Without a path the link in the intent has to do.
        if (path != null) i.putExtra("game", path);
        return i;
    }

    /** Where a file is, if its link says so. */
    private static String path(Uri game) {
        return "com.android.externalstorage.documents".equals(game.getAuthority())
                ? Native.path(DocumentsContract.getDocumentId(game)) : null;
    }

    /** Picks the first activity that exists in this version of the emulator. */
    private boolean target(Intent i, String p, String... names) {
        for (String name : names) {
            ComponentName component = new ComponentName(p, name);
            try {
                ActivityInfo info = packages.getActivityInfo(component, 0);
                if (info.enabled && info.exported) {
                    i.setComponent(component);
                    return true;
                }
            } catch (PackageManager.NameNotFoundException another) {
                // Older and newer builds use different names.
            }
        }
        return false;
    }
}
