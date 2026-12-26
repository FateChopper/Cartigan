package dev.thor.cartigan;

import android.app.Activity;
import android.app.Service;
import android.content.Context;
import android.content.Intent;
import android.os.Bundle;
import android.os.Handler;
import android.os.HandlerThread;
import android.os.IBinder;
import android.os.Message;
import android.os.Messenger;
import android.os.RemoteException;
import android.os.SystemClock;
import android.util.Log;

/**
 * Runs Discord's kit in a process of its own. The kit waits for the Discord app on the main thread
 * and trusts its answers, so a problem there would freeze or close the Home screen. Here it only
 * ends this service. {@link Discord} tells it what to show. The kit wants one thread for everything.
 */
public final class DiscordKit extends Service {
    static final String NAME = "com.discord.socialsdk.DiscordSocialSdkInit";
    /** Messages to here, and the answer. `arg1` is the number of the request, `arg2` of the answer whether it worked. */
    static final int SHOW = 1, OVER = 2, ANSWER = 3;
    /** While the Discord app may still answer, later, and until everything is told once more. */
    private static final int SOON = 200, LATER = 4_000, WAIT = 15_000, AGAIN = 60_000;

    private Handler thread;
    private boolean ready;
    private Bundle shown;
    private int round;
    private Messenger home;
    private long busy, again;
    private final Runnable ticks = this::tick;

    @Override public void onCreate() {
        super.onCreate();
        // Without this, Android tells about the problem on top of the game.
        Thread.setDefaultUncaughtExceptionHandler((where, problem) -> {
            Log.e("Cartigan", "Discord's kit stopped: " + problem.getClass().getSimpleName());
            android.os.Process.killProcess(android.os.Process.myPid());
        });
        HandlerThread worker = new HandlerThread("discord", android.os.Process.THREAD_PRIORITY_BACKGROUND);
        worker.start();
        thread = new Handler(worker.getLooper(), this::take);
    }

    @Override public IBinder onBind(Intent intent) { return new Messenger(thread).getBinder(); }

    @Override public void onDestroy() {
        thread.post(() -> {
            thread.removeCallbacks(ticks);
            Native.presenceClosed();
            thread.getLooper().quitSafely();
        });
        super.onDestroy();
    }

    private boolean take(Message message) {
        if (message.what == SHOW) {
            round = message.arg1;
            home = message.replyTo;
            shown = message.getData();
            show();
        } else if (message.what == OVER) {
            shown = null;
            if (ready) Native.presenceOver();
            busy = SystemClock.uptimeMillis() + WAIT;
        }
        tick();
        return true;
    }

    private void show() {
        long now = SystemClock.uptimeMillis();
        busy = now + WAIT;
        again = now + AGAIN;
        if (!load() || !Native.presence(shown.getString("game", ""), shown.getString("system", ""), shown.getLong("start"))) answer(false);
    }

    private void tick() {
        thread.removeCallbacks(ticks);
        if (!ready) return;
        int result = Native.presenceTick();
        if (result != 0 && shown != null) answer(result == 1);
        long now = SystemClock.uptimeMillis();
        // The Discord app may have started over, and then it knows nothing any more.
        if (shown != null && now >= again) show();
        thread.postDelayed(ticks, now < busy ? SOON : LATER);
    }

    private void answer(boolean worked) {
        try {
            home.send(Message.obtain(null, ANSWER, round, worked ? 1 : 0));
        } catch (RemoteException gone) {
            // Cartigan closed, and this service ends with it.
        }
    }

    private boolean load() {
        if (ready) return true;
        try {
            Class.forName(NAME).getMethod("setEngineActivity", Activity.class).invoke(null, new Stand(getApplicationContext()));
            ready = true;
        } catch (ReflectiveOperationException | LinkageError broken) {
            Log.e("Cartigan", "Discord's kit didn't start: " + broken.getClass().getSimpleName());
        }
        return ready;
    }

    /** The kit only knows activities, and uses one to reach the Discord app. This one never shows. */
    private static final class Stand extends Activity {
        Stand(Context app) { attachBaseContext(app); }
    }
}
