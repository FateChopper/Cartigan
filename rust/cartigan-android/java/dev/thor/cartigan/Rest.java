package dev.thor.cartigan;

import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.SharedPreferences;
import android.media.AudioManager;
import android.os.BatteryManager;
import android.os.Handler;
import android.os.HandlerThread;
import android.os.PowerManager;
import android.os.SystemClock;
import android.provider.Settings;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * What the battery loses while the screens are off, and deep rest: Wi-Fi and Bluetooth go off with
 * the screens and come back with them. Android keeps those two switches from apps, so it only works
 * where {@link Clocks#run} does. It only turns on again what it turned off.
 */
final class Rest {
    /** A short look away changes nothing. */
    private static final long GRACE = 15_000;
    /** The processor may not sleep before that is through. */
    private static final long AWAKE = GRACE + 10_000;
    /** A shorter rest says little about the battery. */
    static final long FAIR = 30 * 60_000;
    /** The names of Android's own settings, which are 1 while it is on. */
    private static final String WIFI = Settings.Global.WIFI_ON, BLUETOOTH = Settings.Global.BLUETOOTH_ON;

    private static Context app;
    private static Handler work;
    private static PowerManager.WakeLock lock;
    private static volatile boolean refused;

    private Rest() {}

    private static SharedPreferences saved(Context context) { return context.getSharedPreferences("rest", Context.MODE_PRIVATE); }

    /** Listens from now on, as long as Cartigan or its AYN button runs. Main thread, as often as you like. */
    static void start(Context context) {
        if (app != null) {
            work.post(Rest::catchUp);
            return;
        }
        app = context.getApplicationContext();
        HandlerThread thread = new HandlerThread("rest");
        thread.start();
        work = new Handler(thread.getLooper());
        lock = app.getSystemService(PowerManager.class).newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "cartigan:rest");
        lock.setReferenceCounted(false);
        IntentFilter screens = new IntentFilter(Intent.ACTION_SCREEN_OFF);
        screens.addAction(Intent.ACTION_SCREEN_ON);
        app.registerReceiver(new BroadcastReceiver() {
            @Override public void onReceive(Context from, Intent intent) {
                boolean off = Intent.ACTION_SCREEN_OFF.equals(intent.getAction());
                work.removeCallbacksAndMessages(null);
                if (off && saved(app).getBoolean("on", false)) lock.acquire(AWAKE);
                // Read right here, because the processor can stop before the thread gets its turn.
                int level = off ? level() : -1;
                long since = SystemClock.elapsedRealtime();
                work.post(off ? () -> lies(level, since) : Rest::wakes);
                if (off) work.postDelayed(Rest::rest, GRACE);
            }
        }, screens);
        work.post(Rest::catchUp);
    }

    /** Android closed Cartigan while it rested, so nobody heard the screens come on. */
    private static void catchUp() {
        if (app.getSystemService(PowerManager.class).isInteractive()) wakes();
    }

    /** The player's switch. */
    static void set(Context context, boolean on) {
        saved(context).edit().putBoolean("on", on).apply();
        refused = false;
    }

    // The battery -------------------------------------------------------------------------------

    private static int level() {
        BatteryManager battery = app.getSystemService(BatteryManager.class);
        int level = battery.getIntProperty(BatteryManager.BATTERY_PROPERTY_CAPACITY);
        return battery.isCharging() || level < 0 || level > 100 ? -1 : level;
    }

    /** The screens went off. */
    private static void lies(int level, long since) {
        saved(app).edit().putInt("from", level).putLong("since", since).commit();
    }

    private static void wakes() {
        SharedPreferences saved = saved(app);
        int from = saved.getInt("from", -1), to = level();
        long rested = SystemClock.elapsedRealtime() - saved.getLong("since", 0);
        SharedPreferences.Editor now = saved.edit().remove("from").remove("since");
        if (counts(from, to, rested)) now.putInt("lost", from - to).putInt("minutes", (int) (rested / 60_000));
        now.commit();
        giveBack();
        if (lock.isHeld()) lock.release();
    }

    /** Whether a rest says something: nothing charged in between, and the device didn't start again. */
    static boolean counts(int from, int to, long rested) { return from >= 0 && to >= 0 && to <= from && rested >= FAIR; }

    // Deep rest ---------------------------------------------------------------------------------

    private static boolean is(String what, int value) { return Settings.Global.getInt(app.getContentResolver(), what, 0) == value; }

    private static void rest() {
        try {
            PowerManager power = app.getSystemService(PowerManager.class);
            SharedPreferences saved = saved(app);
            // Music goes on without the screens, and a cable is there for whatever still loads.
            boolean busy = power.isInteractive() || app.getSystemService(AudioManager.class).isMusicActive()
                    || app.getSystemService(BatteryManager.class).isCharging();
            if (!saved.getBoolean("on", false) || busy || is(Settings.Global.AIRPLANE_MODE_ON, 1)) return;
            for (String what : new String[] {WIFI, BLUETOOTH}) {
                if (!is(what, 1)) continue;
                // First the note, so that it comes back whatever happens to Cartigan.
                saved.edit().putBoolean(what, true).commit();
                // The note stays then too: it may only have been slow.
                if (!turn(what, false)) refused = true;
            }
        } finally {
            if (lock.isHeld()) lock.release();
        }
    }

    private static void giveBack() {
        SharedPreferences saved = saved(app);
        for (String what : new String[] {WIFI, BLUETOOTH}) {
            if (!saved.getBoolean(what, false)) continue;
            // The next try is when Cartigan comes to the front.
            if (!is(what, 0) || turn(what, true)) saved.edit().remove(what).commit();
        }
    }

    /** Whether Android really did it. */
    private static boolean turn(String what, boolean on) {
        String to = on ? "enable" : "disable";
        String command = WIFI.equals(what) ? "svc wifi " + to : "cmd bluetooth_manager " + to + "||svc bluetooth " + to;
        if (!Clocks.run(command)) return false;
        for (int i = 0; i < 40 && is(what, on ? 0 : 1); i++) SystemClock.sleep(100);
        return !is(what, on ? 0 : 1);
    }

    /** For Rust, see `rest::Rest`. */
    static JSONObject look(Context context) throws JSONException {
        SharedPreferences saved = saved(context);
        return new JSONObject().put("there", Clocks.there()).put("refused", refused)
                .put("lost", saved.getInt("lost", 0)).put("minutes", saved.getInt("minutes", 0));
    }
}
