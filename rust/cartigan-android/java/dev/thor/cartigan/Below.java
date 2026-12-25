package dev.thor.cartigan;

import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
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
 * that, see the folder `helper`. It comes inside of Cartigan, and the player installs it with one
 * press. From then on the lower screen follows Android's volume.
 */
final class Below {
    private static final String NAME = "secondary_screen_volume_level", HELPER = "dev.thor.cartigan.below";
    private static final String DONE = "dev.thor.cartigan.HELPER_INSTALLED";
    private static final int MOST = 15;
    private static final ExecutorService work = Executors.newSingleThreadExecutor();
    private static int told = -1;

    private Below() {}

    /** 0 on a device without one, 1 while the helper is missing, and 2 once it works. */
    static int state(Context context) {
        try {
            if (Settings.System.getString(context.getContentResolver(), NAME) == null) return 0;
        } catch (SecurityException hidden) {
            // It is there, but only for others.
        }
        return context.getPackageManager().resolveContentProvider(HELPER, 0) == null ? 1 : 2;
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
            } catch (RuntimeException gone) {
                told = -1;
            }
        });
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

    /** Android asks the player before it installs anything. `settled` runs once it is through. */
    static void install(HomeActivity activity, Runnable settled) {
        Context app = activity.getApplicationContext();
        BroadcastReceiver heard = new BroadcastReceiver() {
            @Override public void onReceive(Context from, Intent intent) {
                int status = intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE);
                if (status == PackageInstaller.STATUS_PENDING_USER_ACTION) {
                    @SuppressWarnings("deprecation") Intent question = intent.getParcelableExtra(Intent.EXTRA_INTENT);
                    if (question != null) activity.startActivity(question);
                    return;
                }
                app.unregisterReceiver(this);
                follow(app);
                settled.run();
            }
        };
        IntentFilter filter = new IntentFilter(DONE);
        if (android.os.Build.VERSION.SDK_INT >= 33) app.registerReceiver(heard, filter, Context.RECEIVER_NOT_EXPORTED);
        else app.registerReceiver(heard, filter);
        work.execute(() -> {
            PackageInstaller installer = app.getPackageManager().getPackageInstaller();
            PackageInstaller.SessionParams form = new PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL);
            form.setAppPackageName(HELPER);
            try (PackageInstaller.Session session = installer.openSession(installer.createSession(form))) {
                try (InputStream in = app.getAssets().open("below.apk"); OutputStream out = session.openWrite("below", 0, -1)) {
                    in.transferTo(out);
                    session.fsync(out);
                }
                int flags = PendingIntent.FLAG_UPDATE_CURRENT | (android.os.Build.VERSION.SDK_INT >= 31 ? PendingIntent.FLAG_MUTABLE : 0);
                Intent answer = new Intent(DONE).setPackage(app.getPackageName());
                session.commit(PendingIntent.getBroadcast(app, 0, answer, flags).getIntentSender());
            } catch (IOException | RuntimeException failed) {
                app.unregisterReceiver(heard);
                settled.run();
            }
        });
    }
}
