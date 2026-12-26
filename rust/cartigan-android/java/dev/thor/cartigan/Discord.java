package dev.thor.cartigan;

import android.app.Activity;
import android.content.Context;
import android.content.Intent;
import android.os.Handler;
import android.os.HandlerThread;
import android.os.SystemClock;
import android.util.Log;
import org.json.JSONObject;

/**
 * Shows the running game on Discord, once the player turned that on. Discord's kit hands it to the
 * Discord app on this device, so Cartigan needs no account and no key. A build without the kit does
 * nothing here. The kit wants one thread for everything, and that thread starts with the first game.
 */
final class Discord {
    private static final String KIT = "com.discord.socialsdk.DiscordSocialSdkInit";
    private static final Intent SERVICE = new Intent("com.discord.socialsdk.rpc.IDiscordRpcService").setPackage("com.discord");
    /** While the Discord app may still answer, and later. */
    private static final int SOON = 200, LATER = 4_000, ANSWER = 15_000, GOODBYE = 3_000;
    private static Handler thread;
    private static boolean ready;
    /** Uptime until which it asks often, and at which the connection ends, or 0. */
    private static long busy, ends;

    private Discord() {}

    /** 0 in a build without the kit, 1 while the Discord app is missing or too old, 2 once it can work. */
    static int state(Context context) {
        try {
            Class.forName(KIT, false, Discord.class.getClassLoader());
        } catch (ClassNotFoundException absent) {
            return 0;
        }
        return context.getPackageManager().resolveService(SERVICE, 0) == null ? 1 : 2;
    }

    /** What Rust wants to show, or nothing. Main thread. */
    static void show(Context context, JSONObject wish) {
        String game = wish.optString("game");
        if (thread == null) {
            if (game.isEmpty()) return;
            HandlerThread worker = new HandlerThread("discord", android.os.Process.THREAD_PRIORITY_BACKGROUND);
            worker.start();
            thread = new Handler(worker.getLooper());
        }
        Context app = context.getApplicationContext();
        long start = System.currentTimeMillis() - (long) (wish.optDouble("played", 0) * 1000);
        thread.post(() -> {
            if (game.isEmpty()) over();
            else if (load(app) && Native.presence(game, wish.optString("system"), start)) {
                ends = 0;
                busy = SystemClock.uptimeMillis() + ANSWER;
                tick();
            }
        });
    }

    private static void over() {
        if (!ready) return;
        Native.presenceOver();
        busy = ends = SystemClock.uptimeMillis() + GOODBYE;
        tick();
    }

    private static final Runnable ticks = Discord::tick;

    private static void tick() {
        thread.removeCallbacks(ticks);
        Native.presenceTick();
        long now = SystemClock.uptimeMillis();
        if (ends != 0 && now >= ends) {
            Native.presenceClosed();
            ends = 0;
            return;
        }
        thread.postDelayed(ticks, now < busy ? SOON : LATER);
    }

    private static boolean load(Context app) {
        if (ready) return true;
        try {
            Class.forName(KIT).getMethod("setEngineActivity", Activity.class).invoke(null, new Stand(app));
            ready = true;
        } catch (ReflectiveOperationException | LinkageError broken) {
            Log.e("Cartigan", "Discord's kit didn't start: " + broken.getClass().getSimpleName());
        }
        return ready;
    }

    /**
     * The kit keeps an activity for as long as the app lives, and only uses it to reach the Discord
     * app. The real one can go away, so it gets one that never shows and stands for the whole app.
     */
    private static final class Stand extends Activity {
        Stand(Context app) { attachBaseContext(app); }
    }
}
