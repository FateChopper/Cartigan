package dev.thor.cartigan;

import android.Manifest;
import android.annotation.SuppressLint;
import android.app.AppOpsManager;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.pm.PackageInfo;
import android.content.pm.PackageManager;
import android.net.Uri;
import android.os.Build;
import android.os.SystemClock;
import android.provider.DocumentsContract;
import java.util.Arrays;
import java.util.Collections;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicReference;

/**
 * What Cartigan can learn about a RetroArch from outside. It never says why it can't start a game, it
 * only stays black. Its cores are in a folder that no other app may read, but since the spring of 2026
 * it answers a question about them, see InstalledCoresReceiver in its source.
 */
final class RetroArch {
    /** All versions of it, as in systems.rs. */
    static final String[] APPS = {"com.retroarch.aarch64", "com.retroarch", "com.retroarch.ra32"};
    private static final String ASK = "com.retroarch.QUERY_INSTALLED_CORES", ANSWER = "com.retroarch.INSTALLED_CORES_RESULT";
    /** Milliseconds. It may have to start for the answer. */
    private static final int PATIENCE = 1_500;
    /** Milliseconds in which nobody is asked after one didn't answer, and how often it may not answer. */
    private static final int LATE = 5_000, ENOUGH = 2;
    private static final Map<String, Integer> silent = new HashMap<>();
    private static long quiet;
    /** More than there are. Any app could send an answer. */
    private static final int MOST = 1_000;
    /** How it may open files. */
    private static final int ALL = 0, LINKS = 1, DENIED = 2;

    private RetroArch() {}

    /** Only these get the right to read the games folder, whatever else is called like them. */
    static boolean is(String app) { return Arrays.asList(APPS).contains(app); }

    /**
     * The files of its cores, or null if this version can't say or didn't. Waits, so not on the main
     * thread. The answer doesn't tell which RetroArch it is from, and any app could send one. So one is
     * asked at a time, and an answer only ever chooses among the cores that Cartigan knows itself.
     */
    @SuppressLint("UnspecifiedRegisterReceiverFlag")
    static synchronized String[] cores(Context context, String app) {
        if (SystemClock.uptimeMillis() < quiet || silent.getOrDefault(app, 0) >= ENOUGH) return null;
        Intent ask = new Intent(ASK).setPackage(app).addFlags(Intent.FLAG_INCLUDE_STOPPED_PACKAGES | Intent.FLAG_RECEIVER_FOREGROUND);
        if (context.getPackageManager().queryBroadcastReceivers(ask, 0).isEmpty()) return null;
        AtomicReference<String[]> found = new AtomicReference<>();
        CountDownLatch waits = new CountDownLatch(1);
        BroadcastReceiver hears = new BroadcastReceiver() {
            @Override public void onReceive(Context from, Intent answer) {
                String sender = Build.VERSION.SDK_INT >= 34 ? getSentFromPackage() : null;
                if (sender != null && !sender.equals(app)) return;
                String[] names = answer.getStringArrayExtra("CORES");
                if (names == null || names.length > MOST) return;
                found.compareAndSet(null, names);
                waits.countDown();
            }
        };
        IntentFilter answers = new IntentFilter(ANSWER);
        try {
            if (Build.VERSION.SDK_INT >= 33) context.registerReceiver(hears, answers, Context.RECEIVER_EXPORTED);
            else context.registerReceiver(hears, answers);
        } catch (RuntimeException refused) {
            return null;
        }
        try {
            context.sendBroadcast(ask);
            if (waits.await(PATIENCE, TimeUnit.MILLISECONDS)) {
                silent.remove(app);
            } else {
                // Its answer may still come, and must not pass for the one of another RetroArch.
                silent.merge(app, 1, Integer::sum);
                quiet = SystemClock.uptimeMillis() + LATE;
            }
        } catch (InterruptedException | RuntimeException none) {
            // Then nobody knows, as with the older versions.
        } finally {
            context.unregisterReceiver(hears);
        }
        return found.get();
    }

    /**
     * The one from the Play Store may not open files by their path. Google doesn't let it ask for that,
     * so it only takes links, as {@link #link} writes them.
     */
    private static int files(Context context, String app) {
        PackageManager packages = context.getPackageManager();
        try {
            PackageInfo info = packages.getPackageInfo(app, PackageManager.GET_PERMISSIONS);
            List<String> asks = info.requestedPermissions == null ? Collections.emptyList() : Arrays.asList(info.requestedPermissions);
            if (Build.VERSION.SDK_INT >= 30 && asks.contains(Manifest.permission.MANAGE_EXTERNAL_STORAGE)) {
                int mode = context.getSystemService(AppOpsManager.class)
                        .unsafeCheckOpNoThrow("android:manage_external_storage", info.applicationInfo.uid, app);
                boolean may = mode == AppOpsManager.MODE_ALLOWED || mode == AppOpsManager.MODE_DEFAULT
                        && packages.checkPermission(Manifest.permission.MANAGE_EXTERNAL_STORAGE, app) == PackageManager.PERMISSION_GRANTED;
                return may || reads(context, info) ? ALL : LINKS;
            }
            if (!asks.contains(Manifest.permission.READ_EXTERNAL_STORAGE)) return LINKS;
            if (packages.checkPermission(Manifest.permission.READ_EXTERNAL_STORAGE, app) == PackageManager.PERMISSION_GRANTED) return ALL;
            // Newer apps can't get this one any more on Android 13, so nobody could allow it there.
            return Build.VERSION.SDK_INT >= 33 && info.applicationInfo.targetSdkVersion >= 33 ? LINKS : DENIED;
        } catch (PackageManager.NameNotFoundException | RuntimeException unknown) {
            return ALL;
        }
    }

    /** Whether it reads files the way that apps did before Android 11. Then a path works today, and has to stay. */
    private static boolean reads(Context context, PackageInfo info) {
        if (context.getPackageManager().checkPermission(Manifest.permission.READ_EXTERNAL_STORAGE, info.packageName) != PackageManager.PERMISSION_GRANTED) return false;
        return info.applicationInfo.targetSdkVersion < 29 || context.getSystemService(AppOpsManager.class)
                .unsafeCheckOpNoThrow("android:legacy_storage", info.applicationInfo.uid, info.packageName) == AppOpsManager.MODE_ALLOWED;
    }

    /** Whether it may quit instead of taking another game. Only 1.22 did, and some builds after it still have that number. */
    static boolean quits(Context context, String app) {
        try {
            String version = context.getPackageManager().getPackageInfo(app, 0).versionName;
            return is(app) && version != null && version.startsWith("1.22");
        } catch (PackageManager.NameNotFoundException missing) {
            return false;
        }
    }

    /** Whether a path is enough for it. */
    static boolean takesPaths(Context context, String app) { return files(context, app) != LINKS; }

    /** What to do in RetroArch first, or null. */
    static String problem(Context context, String app) {
        return files(context, app) == DENIED ? "RetroArch may not open your games yet. Open it once by itself and allow it." : null;
    }

    /** A game in the player's folder as RetroArch writes it, or null. */
    static String link(Uri game) {
        if (!DocumentsContract.isTreeUri(game)) return null;
        String top = DocumentsContract.getTreeDocumentId(game);
        return link(DocumentsContract.buildTreeDocumentUri(game.getAuthority(), top).toString(), top, DocumentsContract.getDocumentId(game));
    }

    /**
     * The link of the folder with its % and / hidden, and after it the way from there to the game. That
     * is `retro_vfs_path_join_saf` in RetroArch, which every version that can read links at all knows.
     */
    static String link(String folder, String top, String game) {
        if (!game.startsWith(top) || game.length() == top.length()) return null;
        String way = game.substring(top.length());
        // Only a whole folder, not one whose name just starts the same.
        if (way.startsWith("/")) way = way.substring(1);
        else if (!top.endsWith(":") && !top.endsWith("/")) return null;
        return "saf://" + folder.replace("%", "%25").replace("/", "%2F") + "/" + way;
    }

    /** For the device report. */
    static void describe(Context context, StringBuilder text) {
        text.append("\nRetroArch:\n");
        for (String app : APPS) {
            try {
                String version = context.getPackageManager().getPackageInfo(app, 0).versionName;
                String[] cores = cores(context, app);
                text.append("  ").append(app).append(' ').append(version).append(", opens files ")
                        .append(new String[] {"by path", "by link", "not yet"}[files(context, app)])
                        .append(", cores: ").append(cores == null ? "can't say" : String.valueOf(cores.length)).append('\n');
            } catch (PackageManager.NameNotFoundException missing) {
                // Not on this device.
            }
        }
    }
}
