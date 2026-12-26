package dev.thor.cartigan;

import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.SharedPreferences;
import android.content.pm.PackageInstaller;
import android.database.ContentObserver;
import android.media.AudioManager;
import android.net.Uri;
import android.os.Bundle;
import android.provider.Settings;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.function.Consumer;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * The settings that only the Thor has: the volume of its lower screen from 0 to 15, its speed, its
 * fan and its stick lights. Android only lets apps made for old versions change such a setting. So
 * a small helper does that, see the folder `helper`. It comes inside of Cartigan. Android asks the
 * player before it installs, and once more before it runs. From then on the lower screen follows
 * Android's volume.
 */
final class Below {
    private static final String NAME = "secondary_screen_volume_level", HELPER = "dev.thor.cartigan.below";
    private static final String DONE = "dev.thor.cartigan.HELPER_INSTALLED";
    static final int HELLO = 77;
    /** Of the helper inside, see build.sh. An older one is replaced. */
    private static final int VERSION = 2;
    /** The first one that knows more than the volume. An older one still does that. */
    private static final int KNOBS = 2;
    private static final int MOST = 15;
    private static final ExecutorService work = Executors.newSingleThreadExecutor();
    private static int told = -1;
    /** Waits for the end of an installation. Main thread. */
    private static BroadcastReceiver waiting;

    private Below() {}

    private static SharedPreferences saved(Context context) { return context.getSharedPreferences("below", Context.MODE_PRIVATE); }

    private static boolean installed(Context context, int least) {
        try {
            return context.getPackageManager().getPackageInfo(HELPER, 0).getLongVersionCode() >= least;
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
        return installed(context, 1) && saved(context).getBoolean("allowed", false) ? 2 : 1;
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
            Bundle answer = ask(app, "set", wanted);
            told = answer != null && answer.getBoolean("done") ? level : -1;
        });
    }

    /** What the helper says, or null. Not on the main thread. */
    private static Bundle ask(Context context, String what, Bundle wanted) {
        try {
            return context.getContentResolver().call(Uri.parse("content://" + HELPER), what, null, wanted);
        } catch (IllegalArgumentException | SecurityException refused) {
            // Android puts its question on the screen for every try, so there's no second one.
            saved(context).edit().putBoolean("allowed", false).apply();
            return null;
        } catch (RuntimeException busy) {
            return null;
        }
    }

    // Speed, fan and stick lights ---------------------------------------------------------------

    private static final String SPEED = "performance_mode", FAN = "fan_mode", STICKS = "joystick_light_enabled",
            GLOW = "led_light_brightness_percent", TINT = "joystick_led_light_picker_color";

    /** 0 on a device without them, 1 while the helper is missing, old or not allowed, and 2 once it works. */
    static int knobs(Context context) {
        try {
            if (Settings.System.getString(context.getContentResolver(), FAN) == null) return 0;
        } catch (SecurityException hidden) {
            // It is there, but only for others.
        }
        return installed(context, KNOBS) && saved(context).getBoolean("allowed", false) ? 2 : 1;
    }

    /** The Thor's own menu and the quick menu change them too. */
    static void watch(Context context, ContentObserver heard) {
        for (String name : new String[] {SPEED, FAN, STICKS, GLOW, TINT}) {
            try {
                context.getContentResolver().registerContentObserver(Settings.System.getUriFor(name), false, heard);
            } catch (SecurityException hidden) {
                // The page asks every few seconds anyway.
            }
        }
    }

    /** What the helper said last. Nobody changes it after that. */
    private static volatile JSONObject known;

    /** For Rust, see `thor::Thor`. Not on the main thread. */
    static JSONObject look(Context context) throws JSONException {
        JSONObject thor = new JSONObject();
        int state = knobs(context);
        if (state == 0) return thor;
        if (state == 1) return thor.put("state", 1);
        Bundle all = ask(context, "look", null);
        // One answer that didn't come says nothing new, unless Android took the permission back.
        if (all == null) return knobs(context) == 2 && known != null ? known : thor.put("state", 1);
        thor.put("state", 2);
        String speed = all.getString(SPEED), fan = all.getString(FAN), sticks = all.getString(STICKS), glow = all.getString(GLOW), tint = all.getString(TINT);
        if (speed != null && speed.matches("[0-2]")) thor.put("speed", Integer.parseInt(speed));
        if (fan != null && fan.matches("[0-9]{1,2}")) thor.put("fan", Integer.parseInt(fan));
        if (sticks != null) thor.put("sticks", sticks.indexOf('1') >= 0);
        if (glow != null && glow.matches("[01](\\.[0-9]{1,9})?")) thor.put("glow", Math.min(100, Math.round(100 * Float.parseFloat(glow))));
        if (tint != null && tint.matches("#[0-9a-fA-F]{8}(,#[0-9a-fA-F]{8})?")) thor.put("tint", Integer.parseInt(tint.substring(3, 9), 16));
        known = thor;
        return thor;
    }

    /** `done` hears it on another thread. */
    static void look(Context context, Consumer<JSONObject> done) {
        Context app = context.getApplicationContext();
        work.execute(() -> {
            try {
                done.accept(look(app));
            } catch (JSONException never) {
                // Then the menu shows nothing about them.
            }
        });
    }

    /** `done` hears on another thread whether the Thor took it. */
    static void turn(Context context, String knob, int value, Consumer<Boolean> done) {
        Context app = context.getApplicationContext();
        work.execute(() -> {
            Bundle wanted = new Bundle();
            wanted.putInt("level", value);
            Bundle answer = knobs(app) == 2 ? ask(app, knob, wanted) : null;
            done.accept(answer != null && answer.getBoolean("done"));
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
        if (installed(activity, VERSION)) {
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
