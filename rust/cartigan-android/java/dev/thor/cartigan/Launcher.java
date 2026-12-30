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
import android.os.Bundle;
import android.provider.DocumentsContract;
import java.util.Locale;
import java.util.NoSuchElementException;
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
    private static final String DOLPHIN = "org.dolphinemu.dolphinemu.ui.main.";
    /** The title ID of a Switch game in a file name. */
    private static final Pattern TITLE = Pattern.compile("\\[([0-9a-f]{16})]");
    /** Like PCSE00120. */
    private static final Pattern VITA = Pattern.compile("\\b[A-Z]{4}[0-9]{5}\\b");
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
            Intent intent = accepted(intent(Uri.parse(uri), system, player, core));
            intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
            // RetroArch compares the game itself and keeps running if it is the same one. The
            // others start over when their task is cleared.
            if (computer(uri)) intent.addFlags(Intent.FLAG_ACTIVITY_CLEAR_TOP);
            else if (!resume && !player.startsWith("com.retroarch")) intent.addFlags(Intent.FLAG_ACTIVITY_CLEAR_TASK);
            if (resume && !player.startsWith("com.retroarch") && !repeatable(intent) && bringBack(player, display)) return null;
            activity.startActivity(intent, on(display));
            return null;
        } catch (ActivityNotFoundException missing) {
            return "This emulator can't open games from Cartigan. Pick another one in Settings.";
        } catch (NoSuchElementException empty) {
            return "This file needs the game's title ID in it, like PCSE00120.";
        } catch (SecurityException denied) {
            return "Android blocked access to this game. Choose your ROMs folder again in Settings.";
        } catch (RuntimeException broken) {
            return "The emulator didn't start. Open it once by itself, then try again.";
        }
    }

    /**
     * Since Android 13 a page that lists the intents it takes gets no others, even by its name. If
     * this one isn't on the list, the link or the action goes, as long as an extra still names the game.
     */
    private Intent accepted(Intent intent) {
        if (intent.getComponent() == null || intent.getExtras() == null || packages.resolveActivity(intent, 0) != null) return intent;
        Intent bare = new Intent(intent).setData(null);
        if (packages.resolveActivity(bare, 0) != null) return bare;
        Intent plain = new Intent(intent).setAction(null);
        if (packages.resolveActivity(plain, 0) != null) return plain;
        bare.setAction(null);
        return packages.resolveActivity(bare, 0) != null ? bare : intent;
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
        activity.startActivity(running.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_RESET_TASK_IF_NEEDED), on(display));
        return true;
    }

    private static Bundle on(int display) { return ActivityOptions.makeBasic().setLaunchDisplayId(display).toBundle(); }

    boolean open(String player, int display) {
        try {
            return bringBack(player, display);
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
        } else if (p.startsWith("xyz.aethersx2.") || p.equals("com.github.stenzek.duckstation")) {
            // The builds with other graphics drivers renamed only the app, not what is in it.
            String own = p.startsWith("xyz.") ? "xyz.aethersx2.android" : p;
            i.setAction(Intent.ACTION_MAIN).setClassName(p, own + ".EmulationActivity")
                    .putExtra("bootPath", uri).putExtra("resumeState", false);
        } else if (p.equals("org.citra.emu")) {
            // Citra MMJ only reads paths.
            only(i, p, "org.citra.emu.ui.EmulationActivity").putExtra("GamePath", needPath(game));
        } else if (system.equals("3DS")) {
            target(i, p, CITRA, p + ".activities.EmulationActivity");
        } else if (p.equals("org.kenjinx.android") || p.equals("org.benjisc.android")) {
            only(i, p, "org.kenjinx.android.MainActivity").setAction("org.kenjinx.android.LAUNCH_GAME").putExtra("bootPath", uri);
        } else if (system.equals("Switch")) {
            if (target(i, p, YUZU, p + ".activities.EmulationActivity", "dev.lemon.lemon_emu.activities.EmulationActivity"))
                i.setAction("android.nfc.action.TECH_DISCOVERED");
        } else if (system.equals("GameCube") || system.equals("Wii")) {
            if (target(i, p, DOLPHIN + "TvMainActivity", DOLPHIN + "MainActivity"))
                i.setAction(Intent.ACTION_MAIN).putExtra("AutoStartFile", uri);
        } else if (p.toLowerCase(Locale.ROOT).startsWith("info.cemu.cemu")) {
            target(i, p, p + ".emulation.EmulationActivity", "info.cemu.cemu.emulation.EmulationActivity");
        } else if (p.startsWith("me.magnum.melon")) {
            // Each build has an action of its own. The link is in the intent for the newer ones, and
            // beside it for the older ones.
            target(i, p, "me.magnum.melonds.ui.emulator.EmulatorActivity");
            i.setAction(p + ".LAUNCH_ROM").putExtra("uri", uri);
        } else if (p.equals("com.seedlessds.app")) {
            only(i, p, p + ".LaunchGame").putExtra("rom_path", needPath(game));
        } else if (p.equals("com.hydra.noods")) {
            only(i, p, p + ".FileBrowser").putExtra("LaunchPath", needPath(game));
        } else if (p.equals("com.dsemu.drastic")) {
            target(i, p, p + ".DraSticActivity");
        } else if (p.startsWith("org.mupen64plusae.v3.")) {
            target(i, p, "paulscode.android.mupen64plusae.SplashActivity");
        } else if (p.equals("com.joeysretro.joey64") || p.equals("com.sbro.emucorex")) {
            target(i, p, p + ".MainActivity");
        } else if (p.equals("io.github.gopher64.gopher64")) {
            target(i, p, p + ".SlintActivity");
        } else if (p.startsWith("org.devmiyax.yabasanshioro2")) {
            if (target(i, p, "org.uoyabause.android.Yabause")) i.putExtra("org.uoyabause.android.FileNameUri", uri);
        } else if (p.equals("com.flycast.emulator")) {
            target(i, p, p + ".MainActivity", "com.reicast.emulator.MainActivity");
        } else if (p.startsWith("org.ppsspp.")) {
            i.addCategory(Intent.CATEGORY_DEFAULT);
            target(i, p, "org.ppsspp.ppsspp.PpssppActivity");
        } else if (p.startsWith("aenu.aps3e")) {
            // A shortcut to an installed game, which only ARMSX3 can follow.
            if (name(game).endsWith(".ps3")) throw new ActivityNotFoundException(p);
            only(i, p, "aenu.aps3e.EmulatorActivity").setAction("aenu.intent.action.APS3E").putExtra("iso_uri", uri);
        } else if (p.equals("com.sbro.emucorec")) {
            only(i, p, p + ".core.ps3.Emulator").putExtra("gamePath", needPath(game));
        } else if (system.equals("PS Vita")) {
            only(i, p, p.equals("com.sbro.emucorev") ? p + ".core.vita.Emulator" : "org.vita3k.emulator.Emulator");
            return i.setAction(null).setData(null).putExtra("AppStartParameters", new String[] {"-r", vita(game)});
        } else if (p.startsWith("aenu.ax360e")) {
            only(i, p, "aenu.ax360e.EmulatorActivity").setAction("aenu.intent.action.AX360E").putExtra("game_uri", uri);
        } else if (p.startsWith("xendroid.compose")) {
            only(i, p, "xendroid.compose.EmulatorHostActivity");
        } else if (p.startsWith("Ali.Xanite")) {
            only(i, p, "Ali.Xanite.LauncherActivity");
        } else if (p.equals("com.izzy2lost.x1box") || p.equals("com.rfandango.haku_x")) {
            only(i, p, p + ".LauncherActivity");
        } else if (p.startsWith("com.armsx3")) {
            target(i, p, "com.armsx2.Main", "com.armsx2.MainActivity", "com.armsx3.MainActivity");
        } else if (p.startsWith("com.armsx2") || p.startsWith("come.nanodata.armsx2")) {
            // Its new builds are called com.armsx2, and inside them this name is the same.
            target(i, p, "com.armsx2.MainActivity", "com.armsx2.Main", "kr.co.iefriends.pcsx2.MainActivity", "kr.co.iefriends.pcsx2.activities.MainActivity");
        } else if (p.startsWith("com.nanodata.armsx")) {
            i.putExtra("bootPath", uri);
        } else if (p.startsWith("it.dbtecno.pizzaboy")) {
            only(i, p, p + ".MainActivity").putExtra("rom_uri", uri);
        } else if (p.startsWith("com.explusalpha.") || p.equals("com.PceEmu")) {
            target(i, p, "com.imagine.BaseActivity");
        } else if (p.startsWith("com.fastemulator.") || p.equals("com.pixelrespawn.linkboy")) {
            target(i, p, p + ".EmulatorActivity");
        } else if (p.startsWith("com.seleuco.mame4d")) {
            target(i, p, "com.seleuco.mame4droid.MAME4droid");
        }
        return i;
    }

    /** The only page that takes a game. Without it, the emulator would open and show nothing. */
    private Intent only(Intent i, String p, String name) {
        if (!target(i, p, name)) throw new ActivityNotFoundException(p);
        return i;
    }

    /** For emulators that can't read links. */
    private static String needPath(Uri game) {
        String path = path(game);
        if (path == null) throw new ActivityNotFoundException("No path");
        return path;
    }

    /** The number of a Vita game, which is all that its file holds. The game itself is in the emulator. */
    private String vita(Uri game) {
        byte[] text = new byte[64];
        int length = 0;
        try (java.io.InputStream file = activity.getContentResolver().openInputStream(game)) {
            for (int more; file != null && length < text.length && (more = file.read(text, length, text.length - length)) > 0; ) length += more;
        } catch (java.io.IOException unreadable) {
            throw new NoSuchElementException(unreadable.getMessage());
        }
        Matcher number = VITA.matcher(new String(text, 0, length, java.nio.charset.StandardCharsets.ISO_8859_1));
        if (!number.find()) throw new NoSuchElementException("No number");
        return number.group();
    }

    private static String name(Uri game) {
        String name = game.getLastPathSegment();
        return name == null ? "" : name.toLowerCase(Locale.ROOT);
    }

    /** Whether a link leads to a game for a computer, by the number that its shop gave it. */
    static boolean computer(String uri) {
        return uri.startsWith("gamenative:");
    }

    /** GameNative and GameHub install a game themselves if it isn't there yet. */
    private Intent computer(Uri game, String p) {
        String number = game.getQueryParameter("appid");
        if (p.endsWith("gamehub.lite")) {
            return new Intent("gamehub.lite.LAUNCH_GAME")
                    .setClassName(p, "com.xj.landscape.launcher.ui.gamedetail.GameDetailActivity")
                    .putExtra("steamAppId", number).putExtra("localGameId", number).putExtra("autoStartGame", true);
        }
        boolean deck = p.equals("com.droiddeck.launcher");
        String home = deck ? p : "app.gamenative";
        return new Intent(home + ".LAUNCH_GAME").setClassName(p, home + ".MainActivity")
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
        // Only newer builds read links. A plain path works in all of them, but for the one from the Play Store.
        String path = path(game), link = RetroArch.is(p) && (path == null || !RetroArch.takesPaths(activity, p)) ? RetroArch.link(game) : null;
        if (link != null) {
            // It may read this folder until it closes, because a disc has more files than the one it gets.
            i.addFlags(Intent.FLAG_GRANT_PREFIX_URI_PERMISSION).getClipData().addItem(new ClipData.Item(
                    DocumentsContract.buildTreeDocumentUri(game.getAuthority(), DocumentsContract.getTreeDocumentId(game))));
        } else if (path != null) {
            // Nothing but the three words below, as other launchers do it. It sends itself the same intent
            // again when it changes the game, and a link in it that nobody reads could only be in the way.
            i = new Intent();
        }
        return i.setClassName(p, RETROARCH)
                .putExtra("ROM", link != null ? link : path == null ? game.toString() : path)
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
