package dev.thor.cartigan;

import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.SharedPreferences;
import android.content.pm.PackageInstaller;
import android.media.AudioManager;
import android.net.Uri;
import android.os.Bundle;
import android.provider.Settings;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

/**
 * The volume of the Thor's lower screen. The Thor keeps it as a setting of its own, from 0 to 15,
 * and Android only lets apps made for old versions change such a setting. So a small helper does
 * that, see the folder `helper`. It comes inside of Cartigan. Android asks the player before it
 * installs, and once more before it runs. From then on the lower screen follows Android's volume.
 */
final class Below {
    private static final String NAME = "secondary_screen_volume_level", HELPER = "dev.thor.cartigan.below";
    private static final String DONE = "dev.thor.cartigan.HELPER_INSTALLED";
    static final int HELLO = 77;
    /** Of the helper inside, see build.sh. An older one is replaced. */
    private static final int VERSION = 1;
    private static final int MOST = 15;
    private static final ExecutorService work = Executors.newSingleThreadExecutor();
    private static int told = -1;
    /** Waits for the end of an installation. Main thread. */
    private static BroadcastReceiver waiting;

    private Below() {}

    private static SharedPreferences saved(Context context) { return context.getSharedPreferences("below", Context.MODE_PRIVATE); }

    private static boolean installed(Context context) {
        try {
            return context.getPackageManager().getPackageInfo(HELPER, 0).getLongVersionCode() >= VERSION;
        } catch (android.content.pm.PackageManager.NameNotFoundException missing) {
            return false;
        }
    }

    /** 0 on a device without one, 1 while the helper is missing or not allowed, and 2 once it works. */
    static int state(Context context) {
        if (android.os.Build.VERSION.SDK_INT < 33) return 0;
        try {
            if (Settings.System.getString(context.getContentResolver(), NAME) == null) return 0;
        } catch (SecurityException hidden) {
            // It is there, but only for others.
        }
        return installed(context) && saved(context).getBoolean("allowed", false) ? 2 : 1;
    }

    /** Takes over Android's volume. Any thread. */
    static void follow(Context context) {
        Context app = context.getApplicationContext();
        work.execute(() -> {
            if (!Light.same(app) || state(app) != 2) {
                told = -1;
                return;
            }
            AudioManager audio = app.getSystemService(AudioManager.class);
            int most = Math.max(1, audio.getStreamMaxVolume(AudioManager.STREAM_MUSIC));
            int level = Math.round(audio.getStreamVolume(AudioManager.STREAM_MUSIC) * MOST / (float) most);
            if (level == told) return;
            Bundle wanted = new Bundle();
            wanted.putInt("level", level);
            try {
                Bundle answer = app.getContentResolver().call(Uri.parse("content://" + HELPER), "set", null, wanted);
                told = answer != null && answer.getBoolean("done") ? level : -1;
            } catch (IllegalArgumentException | SecurityException refused) {
                // Android puts its question on the screen for every try, so there's no second one.
                told = -1;
                saved(app).edit().putBoolean("allowed", false).apply();
            } catch (RuntimeException busy) {
                told = -1;
            }
        });
    }

    /** Android asks the player whether the helper may run. The answer comes to {@link #answered}. */
    private static void hello(HomeActivity activity) {
        try {
            activity.startActivityForResult(new Intent().setClassName(HELPER, HELPER + ".Hello"), HELLO);
        } catch (RuntimeException gone) {
            answered(activity, false);
        }
    }

    static void answered(Context context, boolean allowed) {
        saved(context).edit().putBoolean("allowed", allowed).apply();
        follow(context);
    }

    /** Hears every change, whoever makes it. */
    static BroadcastReceiver watch(Context context) {
        BroadcastReceiver heard = new BroadcastReceiver() {
            @Override public void onReceive(Context from, Intent intent) {
                follow(context);
            }
        };
        IntentFilter filter = new IntentFilter(Levels.CHANGED);
        if (android.os.Build.VERSION.SDK_INT >= 33) context.registerReceiver(heard, filter, Context.RECEIVER_NOT_EXPORTED);
        else context.registerReceiver(heard, filter);
        follow(context);
        return heard;
    }

    /** Main thread. Also when Cartigan closes. */
    static void forget(Context context) {
        if (waiting != null) context.getApplicationContext().unregisterReceiver(waiting);
        waiting = null;
    }

    /** Android asks the player before it installs anything. `settled` runs once it is through. */
    @android.annotation.TargetApi(33)
    static void install(HomeActivity activity, Runnable settled) {
        if (installed(activity)) {
            hello(activity);
            return;
        }
        Context app = activity.getApplicationContext();
        forget(app);
        waiting = new BroadcastReceiver() {
            @Override public void onReceive(Context from, Intent intent) {
                int status = intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE);
                if (status == PackageInstaller.STATUS_PENDING_USER_ACTION) {
                    @SuppressWarnings("deprecation") Intent question = intent.getParcelableExtra(Intent.EXTRA_INTENT);
                    if (question != null) activity.startActivity(question);
                    return;
                }
                forget(app);
                if (status == PackageInstaller.STATUS_SUCCESS) hello(activity);
                settled.run();
            }
        };
        app.registerReceiver(waiting, new IntentFilter(DONE), Context.RECEIVER_NOT_EXPORTED);
        work.execute(() -> {
            PackageInstaller installer = app.getPackageManager().getPackageInstaller();
            PackageInstaller.SessionParams form = new PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL);
            form.setAppPackageName(HELPER);
            try (PackageInstaller.Session session = installer.openSession(installer.createSession(form))) {
                try (InputStream in = app.getAssets().open("below.apk"); OutputStream out = session.openWrite("below", 0, -1)) {
                    in.transferTo(out);
                    session.fsync(out);
                }
                int flags = PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_MUTABLE;
                Intent answer = new Intent(DONE).setPackage(app.getPackageName());
                session.commit(PendingIntent.getBroadcast(app, 0, answer, flags).getIntentSender());
            } catch (IOException | RuntimeException failed) {
                // The page still says "Turn on", and the next press starts over.
                settled.run();
            }
        });
    }
}
