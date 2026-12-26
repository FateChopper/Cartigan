package dev.thor.cartigan;

import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.content.ServiceConnection;
import android.os.Bundle;
import android.os.Handler;
import android.os.IBinder;
import android.os.Looper;
import android.os.Message;
import android.os.Messenger;
import android.os.RemoteException;
import java.util.function.Consumer;
import org.json.JSONObject;

/**
 * Shows the running game on Discord, once the player turned that on. The Discord app on this device
 * does it for the account that is signed in there, so Cartigan needs no account and no key. The work
 * happens in {@link DiscordKit}, which only runs while there is a game to show. A build without
 * Discord's kit does nothing here. Everything but {@link #state} is for the main thread.
 */
final class Discord {
    private static final Intent SERVICE = new Intent("com.discord.socialsdk.rpc.IDiscordRpcService").setPackage("com.discord");
    /** How long the kit gets to take a game away, and how often it may break during one game. */
    private static final int GOODBYE = 3_000, BREAKS = 3;
    private static final Handler main = new Handler(Looper.getMainLooper(), Discord::take);
    private static final Messenger answers = new Messenger(main);

    private static Consumer<Boolean> told;
    private static Bundle shown;
    private static Messenger kit;
    private static Context bound;
    private static int round, breaks;

    private static final ServiceConnection line = new ServiceConnection() {
        @Override public void onServiceConnected(ComponentName name, IBinder binder) {
            kit = new Messenger(binder);
            if (shown != null) send(DiscordKit.SHOW, shown);
        }

        @Override public void onServiceDisconnected(ComponentName name) {
            kit = null;
            // Android starts it again by itself, but not without end.
            if (++breaks >= BREAKS) {
                leave.run();
                answer(false);
            }
        }
    };

    private static final Runnable leave = () -> {
        if (bound == null) return;
        bound.unbindService(line);
        bound = null;
        kit = null;
    };

    private Discord() {}

    /** 0 in a build without the kit, 1 while the Discord app is missing or too old, 2 once it can work. Any thread. */
    static int state(Context context) {
        try {
            Class.forName(DiscordKit.NAME, false, Discord.class.getClassLoader());
        } catch (ClassNotFoundException absent) {
            return 0;
        }
        return context.getPackageManager().resolveService(SERVICE, 0) == null ? 1 : 2;
    }

    /** What Rust wants to show, or nothing. `told` hears whether the Discord app took it. */
    static void show(Context context, JSONObject wish, Consumer<Boolean> told) {
        String game = wish.optString("game");
        if (game.isEmpty()) {
            hide();
            return;
        }
        main.removeCallbacks(leave);
        Discord.told = told;
        round++;
        breaks = 0;
        shown = new Bundle();
        shown.putString("game", game);
        shown.putString("system", wish.optString("system"));
        shown.putLong("start", System.currentTimeMillis() - (long) (wish.optDouble("played", 0) * 1000));
        if (bound == null) {
            Context app = context.getApplicationContext();
            if (app.bindService(new Intent(app, DiscordKit.class), line, Context.BIND_AUTO_CREATE)) bound = app;
            else {
                app.unbindService(line);
                answer(false);
            }
        } else if (kit != null) send(DiscordKit.SHOW, shown);
    }

    /** Takes the game away, also when the window closes. */
    static void hide() {
        told = null;
        if (shown == null) return;
        shown = null;
        send(DiscordKit.OVER, null);
        main.postDelayed(leave, GOODBYE);
    }

    private static void send(int what, Bundle data) {
        if (kit == null) return;
        Message message = Message.obtain(null, what, round, 0);
        if (data != null) message.setData(data);
        message.replyTo = answers;
        try {
            kit.send(message);
        } catch (RemoteException gone) {
            // It comes back, and is told then.
        }
    }

    private static boolean take(Message message) {
        // An answer about a game that ended says nothing any more.
        if (message.what == DiscordKit.ANSWER && message.arg1 == round && shown != null) answer(message.arg2 == 1);
        return true;
    }

    private static void answer(boolean worked) {
        if (told != null) told.accept(worked);
    }
}
