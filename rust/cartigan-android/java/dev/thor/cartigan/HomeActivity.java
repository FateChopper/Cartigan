package dev.thor.cartigan;

import android.app.Activity;
import android.app.ActivityOptions;
import android.app.Presentation;
import android.content.BroadcastReceiver;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.res.Configuration;
import android.content.pm.ActivityInfo;
import android.content.pm.ApplicationInfo;
import android.content.pm.PackageManager;
import android.content.pm.ResolveInfo;
import android.graphics.Color;
import android.graphics.ImageDecoder;
import android.hardware.display.DisplayManager;
import android.hardware.input.InputManager;
import android.net.Uri;
import android.os.BatteryManager;
import android.database.Cursor;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.os.PowerManager;
import android.provider.DocumentsContract;
import android.provider.OpenableColumns;
import android.provider.Settings;
import android.text.format.DateFormat;
import android.util.Base64;
import android.view.Display;
import android.view.DisplayCutout;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.View;
import android.view.Window;
import android.view.WindowManager;
import android.widget.FrameLayout;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.text.Collator;
import java.util.ArrayList;
import java.util.Date;
import java.util.HashMap;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * Home. It owns the main screen's window. The other screen is a window of its own that never takes
 * the controller, so touching it can't interrupt a game.
 */
public final class HomeActivity extends Activity implements ScreenView.Host, DisplayManager.DisplayListener, InputManager.InputDeviceListener {
    private static final int PICK_ROMS = 1, PICK_ES_DE = 2, PICK_MORE = 3, SAVE_BACKUP = 4, OPEN_BACKUP = 5, SAVE_REPORT = 6, OPEN_FIT = 7,
            PAPER_ABOVE = 8, PAPER_BELOW = 9, SAVE_LOOK = 10, OPEN_LOOK = 11, PICK_SONGS = 12;
    private static final int MAX_BACKUP = 8 << 20;
    /** Two large pictures as text. */
    private static final int MAX_LOOK = 48 << 20;
    private final Handler main = new Handler(Looper.getMainLooper());
    private final ExecutorService work = Executors.newSingleThreadExecutor();
    /** On its own, so a slow app list never delays a game. */
    private final ExecutorService checks = Executors.newSingleThreadExecutor();
    /** On its own too, because a server can take its time. */
    private final ExecutorService web = Executors.newSingleThreadExecutor();
    /** Covers and badges. What Rust asks beyond these waits. */
    private final ExecutorService fetches = Executors.newFixedThreadPool(16);
    private Folders folders;
    private Launcher launcher;
    private Pictures pictures;
    private Sounds sounds;
    private Haptics haptics;
    private Music music;
    private Remote remote;
    private final Runnable hear = this::hear;
    private Songs songs;
    private Shots shots;
    private Pad pad;
    private Levels levels;
    private Tones tones;
    private Widgets widgets;
    private Surf surf;
    private Update update;
    private Follow follow;
    private final Trailer trailer = new Trailer();
    private final FoldPosture foldPosture = new FoldPosture();
    private boolean active;
    private Presentation second;
    /** The screen where Android let no second window in, or -1. It isn't asked again until a screen comes or goes, or Cartigan comes back. */
    private int refused = -1;
    /** An empty window on the lower screen while a TV shows everything. */
    private Presentation resting;
    /** A TV shows both halves in one picture. */
    private boolean whole;
    /** Every view on screen, for both arrangements. Written on the main thread. */
    private volatile ScreenView[] views = {};
    private boolean swapped, homePressed, started;
    /** Another app is in front, so a game that is about to start must wait for the player. */
    private boolean interrupted;
    private volatile boolean closed;
    /** A game that uses both screens is running, so the second window stays away. */
    private boolean yielded;
    /** A game that needs both screens runs, so Cartigan opens no window on a screen that turns on. */
    private boolean lent;
    /** Another app stands on the lower screen below a game, so the second window stays away too. */
    private boolean beside;
    /** That app is the game itself, and this window stays above it. */
    private boolean playsBelow;
    /** The number of the screen it is on, and when it was asked for. */
    private int lower;
    private long begun;
    private static final long OPENS = 3_000;
    /** The game that RetroArch got just now on this screen, and when. */
    private JSONObject again;
    private long sent;
    /** Milliseconds. Nobody has seen a game this soon. */
    private static final long BOUNCES = 2_500;
    private boolean resumed, onTop;
    private android.database.ContentObserver lightWatch;
    /** A widget opened that app, not the player from the keys of a game. */
    private boolean fromWidget;
    /** Null if Cartigan can't start and Rescue.java took over. */
    private Starts starts;
    private long shownSince;
    private static java.lang.ref.WeakReference<HomeActivity> latest;
    /** The start isn't over while the list of games is made by itself. */
    private volatile boolean firstScan;

    /** Looks whether Cartigan works, a while after it came to the front. */
    private final Runnable checkStart = this::checkStart;
    private final Runnable leaveStart = () -> starts.left();

    private final Runnable checkDevice = () -> {
        if (!closed) checks.execute(this::device);
    };

    /** The player still has to choose Cartigan's keyboard, or just did in a window of Android. */
    private boolean choosesKeys, choseKeys;
    private int waitsForKeys;
    private final Runnable askForKeys = this::askForKeys;

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        if (Starts.broken(this)) {
            // Nothing of Cartigan is touched. Android goes straight to onDestroy from here.
            rescue();
            return;
        }
        // Android gives the Home button a window of its own, beside one from the icon. Two would run at once.
        HomeActivity other = latest == null ? null : latest.get();
        if (other != null && !other.closed) other.finishAndRemoveTask();
        latest = new java.lang.ref.WeakReference<>(this);
        starts = new Starts(this);
        boolean usual = starts.begin();
        Native.start(getFilesDir().getPath(), getNoBackupFilesDir().getPath(), Settings.Global.getInt(getContentResolver(), Settings.Global.BOOT_COUNT, 0),
                java.time.LocalDate.now().toEpochDay(), java.time.LocalTime.now().toSecondOfDay() / 60, Native.now());
        folders = new Folders(this);
        showFolders();
        // A first scan that never ended, or Rescue.java took the list away. If this very scan is what
        // crashes, the next start goes without it.
        if (usual && folders.chosen(Folders.ROMS) != null && !new java.io.File(getFilesDir(), "library.json").exists()) {
            firstScan = true;
            scan();
        }
        launcher = new Launcher(this);
        pictures = new Pictures(this, this::settled);
        sounds = new Sounds();
        haptics = new Haptics(this);
        music = new Music(this, () -> {
            Native.musicLost(Native.now());
            settled();
        }, () -> {
            Native.musicHeld(Players.quiet(), Native.now());
            settled();
        }, () -> {
            Native.musicFree(Native.now());
            settled();
        }, this::settled);
        remote = new Remote(this, this::settled);
        songs = new Songs(this, folders, this::settled);
        shots = new Shots(this, this::settled);
        surf = new Surf(this, this::settled);
        update = new Update(this, this::settled);
        follow = new Follow(this::settled);
        pad = new Pad(this::settled, surf);
        levels = new Levels(this, this::settled);
        tones = new Tones(worked -> {
            Native.toned(worked, Native.now());
            settled();
        });
        widgets = new Widgets(this, this::settled);
        lightWatch = Light.watch(this, () -> {
            if (closed) return;
            lights();
            // A finger on the slider changes the light many times a second.
            main.removeCallbacks(checkDevice);
            main.postDelayed(checkDevice, 250);
        });
        Below.watch(this, lightWatch);
        // A rebuilt window starts without the previous window's picker lock.
        Native.picker(false, Native.now());
        swapped = Native.swapped();
        arrange();
        Displays.manager(this).registerDisplayListener(this, main);
        getSystemService(InputManager.class).registerInputDeviceListener(this, main);
        IntentFilter filter = new IntentFilter(Intent.ACTION_BATTERY_CHANGED);
        filter.addAction(Intent.ACTION_TIME_TICK);
        filter.addAction(Intent.ACTION_TIME_CHANGED);
        filter.addAction(Intent.ACTION_TIMEZONE_CHANGED);
        filter.addAction(Intent.ACTION_SCREEN_OFF);
        filter.addAction(Intent.ACTION_SCREEN_ON);
        status(registerReceiver(clock, filter));
        IntentFilter moves = new IntentFilter(Intent.ACTION_MEDIA_MOUNTED);
        for (String gone : new String[] {Intent.ACTION_MEDIA_UNMOUNTED, Intent.ACTION_MEDIA_EJECT, Intent.ACTION_MEDIA_REMOVED,
                Intent.ACTION_MEDIA_BAD_REMOVAL}) moves.addAction(gone);
        moves.addDataScheme("file");
        registerReceiver(cards, moves);
    }

    private void rescue() {
        startActivity(new Intent(this, Rescue.class).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
        finish();
    }

    private void checkStart() {
        long shown = android.os.SystemClock.uptimeMillis() - shownSince;
        if (Native.drawn() && !firstScan) {
            starts.worked();
        } else if (!Native.drawn() && shown >= Starts.DRAWS && hasWindowFocus() && getSystemService(PowerManager.class).isInteractive()) {
            starts.failed();
            rescue();
        } else {
            main.postDelayed(checkStart, 5_000);
        }
    }

    @Override protected void onDestroy() {
        main.removeCallbacks(checkStart);
        if (starts == null) {
            super.onDestroy();
            return;
        }
        if (main.hasCallbacks(leaveStart)) {
            main.removeCallbacks(leaveStart);
            starts.left();
        }
        Displays.manager(this).unregisterDisplayListener(this);
        getSystemService(InputManager.class).unregisterInputDeviceListener(this);
        unregisterReceiver(clock);
        unregisterReceiver(cards);
        main.removeCallbacks(checkCards);
        Below.forget(this);
        levels.close();
        update.close();
        follow.close();
        tones.close();
        widgets.hide();
        surf.close();
        trailer.hide();
        Discord.hide();
        Light.unwatch(this, lightWatch);
        Notices.unwatch(this);
        AynKeys.unwatch(this);
        if (latest == null || latest.get() == this) showPicker(false);
        foldPosture.stop();
        closeSecond();
        closed = true;
        // Whatever was waiting belongs to the next window, but nothing the player changed gets lost.
        work.execute(Native::save);
        work.execute(Native::saveFinds);
        work.execute(Native::saveKeys);
        work.execute(Native::saveAccount);
        work.shutdown();
        checks.shutdown();
        pictures.close();
        sounds.close();
        haptics.close();
        music.close();
        remote.close();
        main.removeCallbacks(hear);
        songs.close();
        shots.close();
        web.shutdownNow();
        // Rust waits for the answers that are on their way.
        fetches.shutdown();
        super.onDestroy();
    }

    // Screens -----------------------------------------------------------------------------------

    /** Puts the right half of Cartigan on each screen, or both halves on one. */
    private void arrange() {
        // A finger or button on a view that goes away never comes up again.
        if (pad != null) pad.release();
        // They hang on the views that go away. Rust asks for them again.
        widgets.hide();
        surf.close();
        trailer.hide();
        Native.widgetsGone();
        foldPosture.stop();
        closeSecond();
        Display own = getWindowManager().getDefaultDisplay();
        Display other = yielded ? null : Displays.other(this);
        int mine = Displays.isLower(this, own) != swapped ? 1 : 0;
        if (other != null) {
            whole = docked();
            Native.docked(whole, Native.now());
            if (whole) rest(other);
        } else if (whole && !yielded) {
            whole = false;
            Native.docked(false, Native.now());
        }
        boolean two = other != null && !whole && openSecond(other, 1 - mine), alone = !two && !yielded;
        if (alone) {
            ScreenView both = new ScreenView(this, ScreenView.BOTH, this);
            setContentView(clear(both));
            views = new ScreenView[] {both};
        } else {
            ScreenView first = new ScreenView(this, mine, this);
            setContentView(first);
            views = two ? new ScreenView[] {first, (ScreenView) second.getWindow().getDecorView().findViewWithTag("second")}
                    : new ScreenView[] {first};
        }
        hold(alone && !Displays.hasButtons());
        immersive(getWindow());
        Displays.pace(getWindow(), own);
        lights();
        syncFoldPosture();
    }

    /** A phone can be held any way that its player allows. Everything else stays as wide as it is. */
    private void hold(boolean anyWay) {
        int wanted = anyWay ? ActivityInfo.SCREEN_ORIENTATION_FULL_USER : ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE;
        if (getRequestedOrientation() != wanted) setRequestedOrientation(wanted);
    }

    /** Keeps a view away from the camera of a phone. */
    private View clear(View view) {
        FrameLayout room = new FrameLayout(this);
        room.setBackgroundColor(Color.BLACK);
        room.addView(view);
        // Turned around, the camera is on the other side. The view moves but keeps its size.
        view.addOnLayoutChangeListener((same, left, top, right, bottom, oldLeft, oldTop, oldRight, oldBottom) -> {
            if (left != oldLeft || top != oldTop) main.post(() -> {
                widgets.moved();
                trailer.moved();
                foldPosture.relocate();
            });
        });
        room.setOnApplyWindowInsetsListener((same, insets) -> {
            DisplayCutout cutout = insets.getDisplayCutout();
            if (cutout == null) room.setPadding(0, 0, 0, 0);
            else room.setPadding(cutout.getSafeInsetLeft(), cutout.getSafeInsetTop(), cutout.getSafeInsetRight(), cutout.getSafeInsetBottom());
            return insets;
        });
        return room;
    }

    /** The view with one half of Cartigan: 0 is the upper one. The only view has both. */
    private ScreenView half(int screen) {
        for (ScreenView view : views) if (view.screen == screen || view.screen == ScreenView.BOTH) return view;
        return null;
    }

    private boolean openSecond(Display display, int screen) {
        Presentation window = new Presentation(this, display);
        window.setCancelable(false);
        ScreenView view = new ScreenView(window.getContext(), screen, this);
        view.setTag("second");
        window.setContentView(view);
        Displays.underKeyboards(window.getWindow());
        try {
            window.show();
        } catch (WindowManager.InvalidDisplayException | WindowManager.BadTokenException | SecurityException problem) {
            refused = display.getDisplayId();
            return false;
        }
        refused = -1;
        immersive(window.getWindow());
        Displays.pace(window.getWindow(), display);
        second = window;
        return true;
    }

    private void closeSecond() {
        if (second != null) second.dismiss();
        if (resting != null) resting.dismiss();
        second = resting = null;
    }

    /** Whether a TV should show both halves. It mirrors the upper screen, so they go there. */
    private boolean docked() {
        int wanted = Native.tv();
        return wanted != Native.TV_BOTH && !Displays.isLower(this, getWindowManager().getDefaultDisplay()) && Displays.onTv(this)
                && (wanted == Native.TV_WHOLE || Displays.hasController());
    }

    /** Keeps the lower screen dark, and whatever Android would show there out of sight. */
    private void rest(Display display) {
        Presentation window = new Presentation(this, display);
        window.setCancelable(false);
        View black = new View(window.getContext());
        black.setBackgroundColor(Color.BLACK);
        window.setContentView(black);
        Displays.underKeyboards(window.getWindow());
        try {
            window.show();
        } catch (WindowManager.InvalidDisplayException | WindowManager.BadTokenException | SecurityException refused) {
            return;
        }
        immersive(window.getWindow());
        resting = window;
    }

    private static void immersive(Window window) {
        window.getDecorView().setSystemUiVisibility(View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                | View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                | View.SYSTEM_UI_FLAG_LAYOUT_STABLE | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION);
    }

    @Override public void onConfigurationChanged(Configuration newConfig) {
        super.onConfigurationChanged(newConfig);
        if (closed) return;
        immersive(getWindow());
        if (views.length == 1 && views[0].screen == ScreenView.BOTH) {
            Native.density(getResources().getDisplayMetrics().density);
            settled();
        }
    }

    private void syncFoldPosture() {
        if (active && !closed && views.length == 1 && views[0].screen == ScreenView.BOTH) {
            foldPosture.start(this, views[0], this::settled);
        } else {
            foldPosture.stop();
        }
    }

    @Override protected void onStart() {
        super.onStart();
        active = true;
        syncFoldPosture();
    }

    @Override protected void onStop() {
        active = false;
        foldPosture.stop();
        super.onStop();
    }

    @Override public void onDisplayAdded(int id) {
        refused = -1;
        rearrange();
    }
    @Override public void onDisplayRemoved(int id) {
        refused = -1;
        rearrange();
    }
    @Override public void onDisplayChanged(int id) { rearrange(); }
    @Override public void onInputDeviceAdded(int id) { rearrange(); }
    @Override public void onInputDeviceRemoved(int id) { rearrange(); }
    @Override public void onInputDeviceChanged(int id) {}

    /** Only acts when a screen really came or went. Android reports every brightness step too. */
    private void rearrange() {
        if (yielded || lent || beside || isFinishing()) return;
        boolean on = Displays.other(this) != null;
        // A sleeping screen is still there. Building everything again would only make waking slow.
        if (whole && resting != null && resting.isShowing() && Displays.attached(this, resting.getDisplay()) && (!on || docked())) return;
        if (whole || on && docked()) {
            arrange();
            return;
        }
        if (second != null && second.isShowing() && Displays.attached(this, second.getDisplay())) return;
        Display other = Displays.other(this);
        if (other != null && second == null && other.getDisplayId() == refused) return;
        boolean same = other == null ? second == null
                : second != null && second.isShowing() && second.getDisplay().getDisplayId() == other.getDisplayId();
        if (!same) arrange();
    }

    @Override public void settled(ScreenView from) {
        if (closed) return;
        pictures.kick();
        settled();
    }

    /** Lets every screen follow the shared state and starts whatever work it asked for. */
    private void settled() {
        if (closed) return;
        long revision = Native.revision();
        for (ScreenView view : views) view.follow(revision);
        // Several threads get here. Taking work and queueing it is one step, so its order stays.
        synchronized (Native.class) {
            String effects = Native.effects();
            if (effects != null) main.post(() -> run(effects));
        }
        // A few times a second at most.
        if (!main.hasCallbacks(hear)) main.postDelayed(hear, 250);
    }

    /** What headphones and Bluetooth speakers know about the music. */
    private void hear() {
        if (!closed && remote != null) remote.tell(music.sounds());
    }

    // Life cycle --------------------------------------------------------------------------------

    @Override protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        // The icon among the apps is another way to come back while a game waits.
        homePressed = Intent.ACTION_MAIN.equals(intent.getAction())
                && (intent.hasCategory(Intent.CATEGORY_HOME) || intent.hasCategory(Intent.CATEGORY_LAUNCHER));
    }

    @Override protected void onResume() {
        super.onResume();
        resumed = true;
        interrupted = false;
        // It may only have been too early, while the screens woke up.
        refused = -1;
        surf.stop(false);
        update.front(true);
        starts.resume();
        shownSince = android.os.SystemClock.uptimeMillis();
        main.removeCallbacks(checkStart);
        main.removeCallbacks(leaveStart);
        main.postDelayed(checkStart, Starts.WORKS);
        QuickMenu.drop();
        Rocker.opened(null);
        lights();
        Native.sleep(!getSystemService(PowerManager.class).isInteractive(), Native.now());
        // After sleep the game is still there. Android says below when this window gets the buttons.
        boolean plays = bounced() || playsBelow && !homePressed;
        if (!plays && (yielded || beside)) {
            if (playsBelow) pauseBelow();
            yielded = lent = beside = fromWidget = false;
            arrange();
        } else {
            lent = false;
            // Also asks again for a second window that Android refused.
            rearrange();
        }
        for (ScreenView view : views) view.onResume();
        if (!plays) Native.front(homePressed, !started, Native.now());
        started = true;
        homePressed = false;
        levels.read();
        Notices.watch(this, this::settled);
        AynKeys.watch(this);
        Below.follow(this);
        Rest.start(this);
        tones.check();
        settled();
        work.execute(this::readApps);
        checks.execute(this::device);
        checks.execute(this::checkWaiting);
        checkCards.run();
        // The services of the keyboard and the AYN button can still be starting after an update.
        for (int later : new int[] {4_000, 13_000}) main.postDelayed(() -> checkDevice.run(), later);
    }

    @Override protected void onPause() {
        interrupted = true;
        choosesKeys = choseKeys = false;
        surf.stop(true);
        update.front(false);
        main.removeCallbacks(checkStart);
        boolean soon = android.os.SystemClock.uptimeMillis() - shownSince < Starts.WORKS;
        if (Native.drawn() && !soon && !firstScan) starts.worked();
        // Android shows its question about the Home app over one that crashes, so what comes right after this still counts.
        else if (soon) main.postDelayed(leaveStart, Starts.LEAVES);
        Native.behind();
        pad.release();
        // The music stops when Cartigan is covered.
        settled();
        // The second window keeps drawing. It is the Now Playing panel during a game.
        for (ScreenView view : views) if (second == null || view.getContext() == this) view.onPause();
        super.onPause();
        resumed = false;
    }

    @Override public void onWindowFocusChanged(boolean focused) {
        super.onWindowFocusChanged(focused);
        if (!focused) {
            pad.release();
            return;
        }
        immersive(getWindow());
        if (choosesKeys) chooseKeys();
        else if (choseKeys) {
            choseKeys = false;
            main.postDelayed(checkDevice, 400);
        }
    }

    /**
     * Android's question which keyboard to use. It silently ignores that from a window without the
     * buttons, and hears a moment later than this one who has them.
     */
    private void chooseKeys() {
        waitsForKeys = 0;
        main.removeCallbacks(askForKeys);
        main.postDelayed(askForKeys, 300);
    }

    private void askForKeys() {
        // A look at the device can end while the player is still in Android's list. Then coming back asks.
        if (closed || !choosesKeys || !resumed) return;
        // After two seconds it asks anyway. A try costs nothing, and waiting forever looks broken.
        if (!hasWindowFocus() && ++waitsForKeys < 7) {
            main.postDelayed(askForKeys, 300);
            return;
        }
        choosesKeys = false;
        choseKeys = true;
        getSystemService(android.view.inputmethod.InputMethodManager.class).showInputMethodPicker();
    }

    /** Home is where Back ends. */
    @SuppressWarnings("deprecation")
    @Override public void onBackPressed() {}

    @Override public boolean dispatchKeyEvent(KeyEvent event) {
        return levels.key(event) || pad.key(event) || super.dispatchKeyEvent(event);
    }

    /** A volume button that went to an app on the other screen, from the service that saw it first. */
    void volume(KeyEvent event) {
        if (!closed) levels.key(event);
    }

    /** Whether the upper screen shows Cartigan, whoever has the buttons. */
    boolean showsAbove() {
        if (closed) return false;
        for (ScreenView view : views) {
            boolean there = view.getContext() == this || view.screen == ScreenView.BOTH ? resumed : second != null && second.isShowing();
            Display display = view.getDisplay();
            // That is where the bar is, see draw.rs.
            if (there && view.screen != 1 && display != null && !Displays.isLower(this, display)) return true;
        }
        return false;
    }

    /** The slider stands on the app above, so the lower screen needs none. */
    void volumeAbove() {
        if (closed) return;
        Native.rocker(Levels.ABOVE, Native.now());
        settled();
    }

    @Override public boolean dispatchGenericMotionEvent(MotionEvent event) {
        return pad.motion(event) || super.dispatchGenericMotionEvent(event);
    }

    // Status ------------------------------------------------------------------------------------

    private int battery = -1;
    private boolean charging;
    private int port = Native.PORT_BOTTOM;
    private final BroadcastReceiver clock = new BroadcastReceiver() {
        @Override public void onReceive(Context context, Intent intent) { status(intent); }
    };

    private final Runnable checkCards = () -> {
        if (!closed) checks.execute(() -> {
            Native.cards(folders.cards(this), Native.now());
            settled();
        });
        if (!closed && songs != null) songs.check();
    };
    private final BroadcastReceiver cards = new BroadcastReceiver() {
        @Override public void onReceive(Context context, Intent intent) {
            // Several of these come at once, and Android's own file page needs a moment for a new card.
            main.removeCallbacks(checkCards);
            songs.moved();
            main.postDelayed(checkCards, Intent.ACTION_MEDIA_MOUNTED.equals(intent.getAction()) ? 1_500 : 300);
        }
    };

    private void status(Intent intent) {
        if (intent != null && Intent.ACTION_SCREEN_OFF.equals(intent.getAction())) Native.sleep(true, Native.now());
        if (intent != null && Intent.ACTION_SCREEN_ON.equals(intent.getAction())) Native.sleep(false, Native.now());
        if (intent != null && Intent.ACTION_BATTERY_CHANGED.equals(intent.getAction())) {
            int level = intent.getIntExtra(BatteryManager.EXTRA_LEVEL, -1);
            int scale = intent.getIntExtra(BatteryManager.EXTRA_SCALE, 100);
            battery = level < 0 || scale <= 0 ? -1 : level * 100 / scale;
            int plugged = intent.getIntExtra(BatteryManager.EXTRA_PLUGGED, 0);
            charging = plugged != 0;
            port = plugged == BatteryManager.BATTERY_PLUGGED_WIRELESS ? Native.PORT_BEHIND : Displays.port(this);
        }
        Date time = new Date();
        String pattern = DateFormat.getBestDateTimePattern(Locale.getDefault(), "EEEMMMd");
        Native.status(DateFormat.getTimeFormat(this).format(time), DateFormat.format(pattern, time).toString(), battery, charging,
                java.time.LocalDate.now().toEpochDay(), java.time.LocalTime.now().toSecondOfDay() / 60, port, Native.now());
        settled();
    }

    private void readApps() {
        PackageManager packages = getPackageManager();
        Intent query = new Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER);
        Map<String, String> labels = new LinkedHashMap<>();
        Map<String, Integer> kinds = new HashMap<>();
        Set<String> kept = new HashSet<>();
        for (ResolveInfo row : packages.queryIntentActivities(query, 0)) {
            if (row.activityInfo.packageName.equals(getPackageName())) continue;
            labels.putIfAbsent(row.activityInfo.packageName, row.loadLabel(packages).toString());
            kinds.put(row.activityInfo.packageName, row.activityInfo.applicationInfo.category);
            if ((row.activityInfo.applicationInfo.flags & ApplicationInfo.FLAG_SYSTEM) != 0) kept.add(row.activityInfo.packageName);
        }
        List<Map.Entry<String, String>> sorted = new ArrayList<>(labels.entrySet());
        Collator order = Collator.getInstance();
        sorted.sort((a, b) -> order.compare(a.getValue(), b.getValue()));
        List<String> rows = new ArrayList<>();
        for (Map.Entry<String, String> row : sorted) {
            rows.add(row.getKey());
            rows.add(row.getValue());
            rows.add(String.valueOf(kinds.get(row.getKey())));
            rows.add(kept.contains(row.getKey()) ? "1" : "0");
        }
        Native.setApps(rows.toArray(new String[0]), Native.now());
        settled();
    }

    // Work for Rust -----------------------------------------------------------------------------

    private void run(String effects) {
        if (isDestroyed()) return;
        try {
            JSONArray list = new JSONArray(effects);
            for (int i = 0; i < list.length(); i++) run(list.getJSONObject(i));
        } catch (JSONException impossible) {
            throw new IllegalStateException(impossible);
        }
    }

    private void run(JSONObject effect) throws JSONException {
        switch (effect.getString("do")) {
            case "sound" -> sounds.play(effect.getInt("number"), (float) effect.getDouble("loudness"));
            case "sounds" -> {
                JSONArray numbers = effect.getJSONArray("numbers");
                for (int i = 0; i < numbers.length(); i++) sounds.prepare(numbers.getInt(i));
            }
            case "haptic" -> haptics.play(effect);
            case "save" -> work.execute(this::save);
            case "check" -> {
                interrupted = false;
                checks.execute(() -> check(effect));
            }
            case "launch" -> launch(effect);
            case "forward" -> startActivity(new Intent(this, HomeActivity.class).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
            case "app" -> openApp(effect.getString("package"));
            case "beside" -> openBeside(effect.getString("package"));
            case "any" -> openAny(effect.getString("kind"));
            case "pick" -> pick(effect.getString("kind"));
            case "backup" -> open(new Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE)
                    .setType("application/json").putExtra(Intent.EXTRA_TITLE, "Cartigan backup.json"), SAVE_BACKUP);
            // Some file apps don't know what a .json file is.
            case "restore" -> open(new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE)
                    .setType("*/*"), OPEN_BACKUP);
            case "paper" -> open(new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE)
                    .setType("image/*"), effect.getInt("screen") == 0 ? PAPER_ABOVE : PAPER_BELOW);
            case "save_look" -> open(new Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE)
                    .setType("application/json").putExtra(Intent.EXTRA_TITLE, "Cartigan theme.json"), SAVE_LOOK);
            case "open_look" -> open(new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE)
                    .setType("*/*"), OPEN_LOOK);
            case "go_back" -> work.execute(() -> {
                Native.goBack(effect.optBoolean("undo"), Native.now());
                settled();
            });
            case "scan" -> scan();
            case "home" -> open(new Intent(Settings.ACTION_HOME_SETTINGS), 0);
            case "level" -> levels.set(effect.getInt("stream"), effect.getInt("level"));
            case "allow" -> {
                switch (effect.getString("what")) {
                    case "ayn" -> open(AynKeys.settings(this), 0);
                    case "keys" -> {
                        // With the AYN button on, one press does it all.
                        if (Keyboard.state(this) < 2 && Keyboard.choose(this)) main.postDelayed(checkDevice, 400);
                        else if (Keyboard.state(this) == 0) open(new Intent(Settings.ACTION_INPUT_METHOD_SETTINGS), 0);
                        else {
                            choosesKeys = true;
                            chooseKeys();
                        }
                    }
                    case "below" -> Below.install(this, () -> main.post(checkDevice));
                    case "change" -> open(new Intent(Settings.ACTION_MANAGE_WRITE_SETTINGS,
                            Uri.fromParts("package", getPackageName(), null)), 0);
                    default -> allow();
                }
            }
            case "mend" -> {
                if (Keyboard.choose(this)) main.postDelayed(checkDevice, 800);
            }
            case "device" -> checks.execute(this::device);
            case "light" -> {
                changed(Light.set(this, effect.getInt("level")));
                lights();
            }
            case "same_light" -> {
                Light.same(this, effect.getBoolean("on"));
                lights();
            }
            case "timeout" -> changed(Device.timeout(this, effect.getInt("seconds")));
            case "knob" -> Below.turn(this, effect.getString("name"), effect.getInt("value"), took -> main.post(() -> {
                if (!closed) changed(took);
            }));
            case "deep_rest" -> Rest.set(this, effect.getBoolean("on"));
            case "underclock" -> Clocks.set(this, effect.getInt("level"), () -> main.post(() -> {
                if (!closed) checks.execute(this::device);
            }));
            case "tone" -> tones.set(effect);
            case "widgets" -> widgets.show(half(1), effect.optJSONArray("place"));
            case "update" -> {
                if (effect.optBoolean("get")) update.get();
                else update.look();
            }
            case "web" -> surf.run(half(0), half(1), effect);
            case "film" -> trailer.show(half(0), effect);
            case "presence" -> Discord.show(this, effect, worked -> {
                Native.presenceTold(worked);
                settled();
            });
            case "follow" -> follow.follow(effect.getBoolean("on"));
            case "widget_offers" -> widgets.offers();
            case "add_widget" -> widgets.add(effect.getString("key"));
            case "remove_widget" -> widgets.remove(effect.getInt("at"));
            case "fit" -> open(new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE)
                    .setType("*/*"), OPEN_FIT);
            case "report" -> open(new Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE)
                    .setType("text/plain").putExtra(Intent.EXTRA_TITLE, "Cartigan device report.txt"), SAVE_REPORT);
            case "issue_facts" -> checks.execute(() -> {
                Native.issueFacts(Reports.facts(this), Native.now());
                settled();
            });
            case "issue" -> visit(Reports.page(effect.getString("title"), effect.getString("body")));
            case "system" -> system(effect.getString("what"));
            case "about" -> open(new Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, packageUri(effect)), 0);
            case "uninstall" -> open(new Intent(Intent.ACTION_DELETE, packageUri(effect)), 0);
            case "notice" -> {
                if (!Notices.use(this, effect.getString("key"), effect.getBoolean("open"), upperDisplay())) {
                    Native.say("That notification can't be opened.", Native.now());
                    settled();
                }
            }
            case "guest" -> Players.use(this, effect.getString("what"), upperDisplay());
            case "music" -> {
                boolean polite = effect.getBoolean("polite");
                if (effect.has("uri")) music.play(effect.getString("uri"), effect.getDouble("at"), (float) effect.getDouble("volume"), effect.getBoolean("seek"), polite);
                else music.play(effect.getBoolean("on"), polite);
            }
            case "songs" -> {
                if (effect.getBoolean("pick")) pick(songs.chosen(), PICK_SONGS);
                else songs.look(false);
            }
            case "shots" -> {
                switch (effect.getString("what")) {
                    case "look" -> shots.look();
                    case "ask" -> shots.ask();
                    case "share" -> shots.share(Uri.parse(effect.getString("uri")));
                    case "drop" -> shots.drop(Uri.parse(effect.getString("uri")));
                    default -> shots.rest();
                }
            }
            case "account" -> work.execute(() -> {
                if (Native.saveAccount()) return;
                Native.say("The account couldn't be saved. Free up some storage.", Native.now());
                settled();
            });
            case "ask" -> web.execute(() -> {
                Web.Answer answer = Web.get(effect.optString("url"), "");
                Native.answered(effect.optInt("round"), effect.optInt("part"), answer.status(), answer.text(), Native.now());
                settled();
            });
            case "fetch" -> fetches.execute(() -> fetch(effect));
            case "finds" -> work.execute(() -> {
                if (Native.saveFinds()) return;
                Native.say("The covers couldn't be saved. Free up some storage.", Native.now());
                settled();
            });
            case "keys" -> work.execute(() -> {
                if (Native.saveKeys()) return;
                Native.say("The key couldn't be saved. Free up some storage.", Native.now());
                settled();
            });
            case "paste" -> paste();
            case "manual" -> work.execute(() -> {
                Native.manualOpened(pictures.pages(effect.optString("uri")), Native.now());
                settled();
            });
            default -> { }
        }
    }

    /** Gets a list or a picture for the search. A picture goes into the art folder right here. */
    private void fetch(JSONObject effect) {
        String url = effect.optString("url"), key = effect.optString("key");
        String file = effect.optString("file"), body = "";
        int status;
        try {
            if (url.equals(Web.BOOK)) {
                boolean metered = getSystemService(android.net.ConnectivityManager.class).isActiveNetworkMetered();
                int id = effect.optInt("id");
                status = metered ? 412 : Web.book((piece, size) -> Native.leaf(id, piece, size));
                Native.fetched(id, effect.optInt("reading"), status, "", Native.now());
                settled();
                return;
            }
            Web.Answer answer = file.isEmpty() ? Web.get(url, key) : Web.picture(url, key);
            status = answer.status();
            java.io.File art = new java.io.File(getFilesDir(), "art");
            long room = effect.optLong("room") << 20;
            if (status == 200 && file.endsWith(".mp4")) {
                status = Pictures.keepFilm(answer.body(), new java.io.File(art, file), room);
            } else if (status == 200 && !file.isEmpty()) {
                status = Pictures.keep(answer.body(), new java.io.File(art, file), room);
            } else if (status == 200) {
                body = answer.text();
            }
        } catch (OutOfMemoryError tooBig) {
            // The search goes on with the next one, and never waits for an answer that can't come.
            status = 413;
            body = "";
        }
        Native.fetched(effect.optInt("id"), effect.optInt("reading"), status, body, Native.now());
        settled();
    }

    private static Uri packageUri(JSONObject effect) throws JSONException {
        return Uri.fromParts("package", effect.getString("package"), null);
    }

    private void device() {
        Native.device(Device.facts(this), Native.now());
        settled();
    }

    /** The player can take the permission back at any time. */
    private void changed(boolean worked) {
        if (worked) return;
        Native.refused(Native.now());
        checks.execute(this::device);
        settled();
    }

    /** What the AYN strip hands to Android. */
    private void system(String what) {
        switch (what) {
            case "wifi" -> open(new Intent(Settings.Panel.ACTION_WIFI), 0);
            case "bluetooth" -> open(new Intent(Settings.ACTION_BLUETOOTH_SETTINGS), 0);
            default -> AynKeys.perform(what);
        }
    }

    /** Both screens follow Cartigan's windows. */
    private void lights() {
        Light.window(getWindow());
        if (second != null) Light.window(second.getWindow());
    }

    boolean isBeside() {
        return beside && !closed;
    }

    /** The AYN button, from its service. Returns false if another app is in front of Cartigan. */
    boolean ayn() {
        if (closed || yielded || beside || !resumed) return false;
        Native.ayn(Native.AYN_PRESSED, Native.now());
        settled();
        return true;
    }

    /** Whether a game plays on the lower screen, where Android ignores Home. */
    boolean playsBelow() {
        return !closed && !yielded && beside && playsBelow;
    }

    /** Home was let go of there. Its service has to answer before this does the work, or Android goes Home too. */
    void backFromBelow() {
        main.post(() -> {
            if (playsBelow()) cover();
        });
    }

    void aynAllowed(boolean allowed) {
        if (closed) return;
        lights();
        Native.ayn(allowed ? Native.AYN_ON : Native.AYN_OFF, Native.now());
        settled();
    }

    /** Opens Android's page for something that only the player can turn on. */
    private void allow() {
        Intent list = new Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS);
        if (android.os.Build.VERSION.SDK_INT < 30) {
            open(list, 0);
            return;
        }
        // Straight to Cartigan's own switch where Android has such a page.
        Intent own = new Intent(Settings.ACTION_NOTIFICATION_LISTENER_DETAIL_SETTINGS)
                .putExtra(Settings.EXTRA_NOTIFICATION_LISTENER_COMPONENT_NAME, Notices.name(this).flattenToString());
        try {
            startActivity(own);
        } catch (RuntimeException missing) {
            open(list, 0);
        }
    }

    private void paste() {
        ClipData clip = getSystemService(ClipboardManager.class).getPrimaryClip();
        CharSequence text = clip == null || clip.getItemCount() == 0 ? null : clip.getItemAt(0).coerceToText(this);
        if (text == null || text.length() == 0) Native.say("There's nothing to paste.", Native.now());
        else Native.paste(text.subSequence(0, Math.min(text.length(), 200)).toString(), Native.now());
        settled();
    }

    private void save() {
        if (!Native.save()) {
            Native.say("Your changes couldn't be saved. Free up some storage.", Native.now());
            settled();
        }
        main.post(() -> {
            // The theme or the slider's own choices may have changed.
            Rocker.prepare();
            if (swapped != Native.swapped() && !isDestroyed()) {
                swapped = !swapped;
                // Both halves in one view change places by themselves.
                if (views.length != 1 || views[0].screen != ScreenView.BOTH) arrange();
            }
            // The choice for a TV may have changed.
            if (!closed) rearrange();
        });
    }

    private static String player(JSONObject effect) {
        return effect.isNull("player") ? null : effect.optString("player");
    }

    /** Runs while the case opens, so a problem shows before the screens change. */
    private void check(JSONObject effect) {
        String player = player(effect), system = effect.optString("system"), problem = null;
        boolean computer = Launcher.computer(effect.optString("uri"));
        if (player == null || !launcher.installed(player)) {
            problem = computer ? "This is a computer game. Install GameNative to play it here." : "No emulator for " + system + " is installed. Pick one in Settings.";
        } else if (!computer && !folders.exists(effect.optString("uri"))) {
            problem = "This game's file is missing. Check the card, or scan again in Settings.";
        } else if (RetroArch.is(player)) {
            problem = RetroArch.problem(this, player);
            // If a core is missing, Rust takes another one or says so.
            for (String app : RetroArch.APPS) if (problem == null && launcher.installed(app)) Native.setCores(app, RetroArch.cores(this, app));
        }
        Native.checked(effect.optInt("launch"), problem, Native.now());
        settled();
    }

    private void launch(JSONObject effect) throws JSONException {
        int launch = effect.getInt("launch");
        if (!Native.wanted(launch)) return;
        if (interrupted && !effect.getBoolean("resume")) {
            Native.launchFailed(launch, "Another app came in front, so the game didn't start.", Native.now());
            settled();
            return;
        }
        lent = effect.getBoolean("both");
        // On the only screen Cartigan has no second window that could be in the way.
        if (lent && (second != null || resting != null)) {
            yielded = true;
            ScreenView[] all = views;
            foldPosture.stop();
        closeSecond();
            views = new ScreenView[] {all[0]};
        }
        boolean low = effect.getBoolean("lower");
        // A game on the screen of the second window leaves this one free. Which screen that is depends on the
        // device. On the other one the game covers this window.
        int own = getWindowManager().getDefaultDisplay().getDisplayId(), display = !low || whole ? upperDisplay() : lowerDisplay();
        // An emulator for both screens opens its second window the way Cartigan does, so it starts on Android's main one.
        if (lent && !low && display != own && Displays.other(this) != null) display = Display.DEFAULT_DISPLAY;
        boolean stays = second != null && second.isShowing() && second.getDisplay().getDisplayId() == display;
        String problem = launcher.play(effect.getString("uri"), effect.getString("system"), player(effect),
                effect.isNull("core") ? null : effect.getString("core"), effect.getBoolean("resume"), display);
        if (problem == null) {
            again = RetroArch.quits(this, player(effect)) && !effect.getBoolean("resume") && display == own ? effect : null;
            sent = android.os.SystemClock.uptimeMillis();
            Rocker.opened(player(effect));
            Native.started(launch, low && !stays);
            if (!stays) return;
            lower = display;
            begun = android.os.SystemClock.uptimeMillis();
            // This window is not covered, so Android doesn't say that something else is in front.
            playsBelow = true;
            makeRoom();
            pad.release();
            Native.behind();
            settled();
            return;
        }
        boolean gave = yielded;
        yielded = lent = false;
        if (gave) arrange();
        else rearrange();
        Native.launchFailed(launch, problem, Native.now());
        settled();
    }

    /**
     * RetroArch 1.22 quits when it gets another game than the one that it still has open, and Android
     * shows Cartigan again. The second time it starts as it should. Newer ones start over by themselves,
     * and then this window is gone again before it is asked twice.
     */
    private boolean bounced() {
        JSONObject effect = again;
        again = null;
        if (effect == null || homePressed || android.os.SystemClock.uptimeMillis() - sent > BOUNCES) return false;
        main.postDelayed(() -> {
            int launch = effect.optInt("launch");
            if (closed || !resumed || !Native.wanted(launch)) return;
            String problem = launcher.play(effect.optString("uri"), effect.optString("system"), player(effect),
                    effect.isNull("core") ? null : effect.optString("core"), false, getWindowManager().getDefaultDisplay().getDisplayId());
            if (problem == null) {
                Rocker.opened(player(effect));
            } else {
                // What onResume left out for this try.
                Native.front(false, false, Native.now());
                Native.say(problem, Native.now());
            }
            settled();
        }, 800);
        return true;
    }

    /** Games open on the large screen, wherever Home itself is. */
    private int upperDisplay() {
        Display own = getWindowManager().getDefaultDisplay();
        Display other = Displays.other(this);
        return (Displays.isLower(this, own) && other != null ? other : own).getDisplayId();
    }

    /** The lower one, or the only one. */
    private int lowerDisplay() {
        Display own = getWindowManager().getDefaultDisplay(), other = Displays.other(this);
        return (other != null && !Displays.isLower(this, own) ? other : own).getDisplayId();
    }

    private void openApp(String name) {
        if (launcher.open(name, upperDisplay())) {
            Rocker.opened(name);
            return;
        }
        Native.say("That app isn't available any more.", Native.now());
        work.execute(this::readApps);
        settled();
    }

    /** Puts an app on the lower screen. The game above goes on. */
    private void openBeside(String name) {
        Display own = getWindowManager().getDefaultDisplay();
        if (playsBelow() && Displays.isLower(this, own)) {
            // The game has the screen of the second window, so the app simply covers this one.
            if (!launcher.open(name, own.getDisplayId())) Native.say("That app isn't available any more.", Native.now());
        } else if (second == null || !second.isShowing()) {
            // Only the second window can make room. The first one is covered by the game.
            Native.say("That needs two screens.", Native.now());
        } else if (launcher.open(name, second.getDisplay().getDisplayId())) {
            // It goes after the app was asked for, because Android only lets a visible app open others.
            makeRoom();
        } else {
            Native.say("That app isn't available any more.", Native.now());
            work.execute(this::readApps);
        }
        settled();
    }

    /** Leaves the lower screen to the app that is behind the second window. */
    private void makeRoom() {
        beside = true;
        ScreenView[] all = views;
        foldPosture.stop();
        closeSecond();
        views = new ScreenView[] {all[0]};
    }

    /** A tap on a widget opens its app on the same screen, where the second window would hide it. */
    @Override public void onTopResumedActivityChanged(boolean top) {
        onTop = top;
        // Android ignores Home while the lower screen has the focus, so a tap up here leads back.
        // An emulator can open through a page that closes itself, which looks the same for a moment.
        long early = playsBelow ? begun + OPENS - android.os.SystemClock.uptimeMillis() : 0;
        if (top && early > 0) main.postDelayed(() -> {
            if (onTop && playsBelow()) cover();
        }, early);
        else if (top && beside && (fromWidget || playsBelow) && !closed) cover();
        if (top || widgets == null || !widgets.used()) return;
        main.postDelayed(() -> {
            if (closed || onTop || !resumed || beside || second == null || !widgets.used()) return;
            widgets.hide();
            makeRoom();
            fromWidget = true;
            settled();
        }, 250);
    }

    /** Covers the app on the lower screen with Cartigan again. */
    void cover() {
        if (playsBelow) {
            pauseBelow();
            Native.front(true, false, Native.now());
        }
        beside = fromWidget = false;
        Display other = Displays.other(this);
        if (other != null && docked()) {
            // A TV came meanwhile.
            arrange();
            other = null;
        }
        int mine = Displays.isLower(this, getWindowManager().getDefaultDisplay()) != swapped ? 1 : 0;
        if (other != null && openSecond(other, 1 - mine)) {
            views = new ScreenView[] {views[0], (ScreenView) second.getWindow().getDecorView().findViewWithTag("second")};
        }
        lights();
        // The new window has none of them yet.
        Native.widgetsGone();
        Native.ayn(Native.AYN_BACK, Native.now());
        settled();
    }

    /** Looks, off the main thread, whether a waiting emulator is still running. */
    private void checkWaiting() {
        String waiting = Native.waiting();
        String[] gone = Waiting.gone(this, waiting);
        if (gone.length == 0) return;
        main.post(() -> {
            if (closed) return;
            Native.emulatorsGone(gone, Native.now());
            settled();
        });
    }

    /** Stops the game on the lower screen before Cartigan's window hides it, and takes the buttons back. */
    private void pauseBelow() {
        playsBelow = false;
        try {
            // After sleep this can come before that screen is on, so it goes by the number.
            Curtain.hang(this, lower);
            startActivity(new Intent(this, HomeActivity.class).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
        } catch (RuntimeException refused) {
            // The game plays on behind the window. The player can still go back to it.
        }
    }

    /** Opens whatever the player uses for this. */
    private void openAny(String kind) {
        Intent intent = switch (kind) {
            case "browser" -> Intent.makeMainSelectorActivity(Intent.ACTION_MAIN, Intent.CATEGORY_APP_BROWSER);
            case "autoeq" -> new Intent(Intent.ACTION_VIEW, Uri.parse("https://autoeq.app/"));
            case "jamesdsp" -> new Intent(Intent.ACTION_VIEW, Uri.parse("https://f-droid.org/packages/me.timschneeberger.rootlessjamesdsp/"));
            case "gridkey" -> new Intent(Intent.ACTION_VIEW, Uri.parse("https://www.steamgriddb.com/profile/preferences/api"));
            case "igdbkey" -> new Intent(Intent.ACTION_VIEW, Uri.parse("https://dev.twitch.tv/console/apps"));
            case "trophykey" -> new Intent(Intent.ACTION_VIEW, Uri.parse("https://retroachievements.org/settings"));
            case "achievements" -> new Intent(Intent.ACTION_VIEW, Uri.parse("https://retroachievements.org/"));
            case "developer" -> new Intent(Settings.ACTION_APPLICATION_DEVELOPMENT_SETTINGS);
            case "saver" -> new Intent(Settings.ACTION_BATTERY_SAVER_SETTINGS);
            default -> new Intent(Settings.ACTION_SETTINGS);
        };
        visit(intent);
    }

    private void visit(Intent intent) {
        try {
            // In a task of its own, so Home doesn't close it.
            startActivity(intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
                    ActivityOptions.makeBasic().setLaunchDisplayId(upperDisplay()).toBundle());
        } catch (RuntimeException unavailable) {
            Native.say("There's no app for that on this device.", Native.now());
            settled();
        }
    }

    private void open(Intent intent, int request) {
        try {
            if (request == 0) startActivity(intent);
            else {
                if (isFolderPicker(request)) showPicker(pickerApartFromMenu());
                startActivityForResult(intent, request);
            }
        } catch (RuntimeException unavailable) {
            if (isFolderPicker(request)) showPicker(false);
            Native.say("There's no app for that on this device.", Native.now());
            settled();
        }
    }

    private static boolean isFolderPicker(int request) {
        return request == PICK_ROMS || request == PICK_ES_DE || request == PICK_MORE || request == PICK_SONGS;
    }

    /** The picker opens on Home's display. Read the actual windows, since either one can show the menu. */
    private boolean pickerApartFromMenu() {
        if (second == null || !second.isShowing() || views.length != 2) return false;
        int pickerDisplay = getWindowManager().getDefaultDisplay().getDisplayId();
        for (int i = 0; i < views.length; i++) {
            if (views[i].screen == 1) {
                int menuDisplay = i == 0 ? pickerDisplay : second.getDisplay().getDisplayId();
                return pickerDisplay != menuDisplay;
            }
        }
        return false;
    }

    private void showPicker(boolean open) {
        Native.picker(open, Native.now());
        settled();
    }

    private void pick(String kind) {
        pick(folders.chosen(kind), kind.equals(Folders.ROMS) ? PICK_ROMS : kind.equals(Folders.MORE) ? PICK_MORE : PICK_ES_DE);
    }

    /** Android's page for choosing a folder, open at the one that is chosen now. */
    private void pick(Uri current, int request) {
        Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE);
        if (current != null) {
            intent.putExtra(DocumentsContract.EXTRA_INITIAL_URI,
                    DocumentsContract.buildDocumentUriUsingTree(current, DocumentsContract.getTreeDocumentId(current)));
        }
        open(intent, request);
    }

    private void showFolders() {
        Native.folders(folders.names(Folders.ROMS), folders.names(Folders.ES_DE));
        checkCards.run();
    }

    private void saveBackup(Uri file) { save(file, Native.backup(), "backup"); }

    private void save(Uri file, String text, String what) {
        // "wt" also shortens a longer file that was there before.
        try (OutputStream out = getContentResolver().openOutputStream(file, "wt")) {
            if (out == null) throw new IOException("No file");
            out.write(text.getBytes(StandardCharsets.UTF_8));
            out.flush();
            Native.say("The " + what + " is saved.", Native.now());
        } catch (IOException | RuntimeException problem) {
            Native.say("The " + what + " couldn't be saved. Try another place.", Native.now());
        }
        settled();
    }

    private String read(Uri file, int most) throws IOException {
        try (InputStream in = getContentResolver().openInputStream(file)) {
            if (in == null) throw new IOException("No file");
            ByteArrayOutputStream text = new ByteArrayOutputStream();
            byte[] block = new byte[64 * 1024];
            for (int count; (count = in.read(block)) > 0;) {
                text.write(block, 0, count);
                if (text.size() > most) throw new IOException("Too large");
            }
            return new String(text.toByteArray(), StandardCharsets.UTF_8);
        }
    }

    /** A correction for headphones. Its file is named after them. */
    private void openFit(Uri file) {
        String name = "";
        try (Cursor row = getContentResolver().query(file, new String[] {OpenableColumns.DISPLAY_NAME}, null, null, null)) {
            if (row != null && row.moveToFirst() && !row.isNull(0)) name = row.getString(0);
        } catch (RuntimeException unnamed) {
            // The correction works without one.
        }
        try {
            Native.fit(name, read(file, 256 * 1024), Native.now());
        } catch (IOException | RuntimeException problem) {
            Native.say("That file can't be read, so nothing changed.", Native.now());
        }
        settled();
    }

    private java.io.File art() { return new java.io.File(getFilesDir(), "art"); }

    /** Fills the larger of both screens, so a picture can move from one to the other. */
    private String paper(ImageDecoder.Source from) {
        int width = 1920, height = 1080;
        for (Display display : getSystemService(DisplayManager.class).getDisplays()) {
            Display.Mode mode = display.getMode();
            width = Math.max(width, Math.max(mode.getPhysicalWidth(), mode.getPhysicalHeight()));
            height = Math.max(height, Math.min(mode.getPhysicalWidth(), mode.getPhysicalHeight()));
        }
        return Pictures.paper(from, art(), width, height);
    }

    private void choosePaper(int screen, Uri file) {
        String name = paper(ImageDecoder.createSource(getContentResolver(), file));
        if (name == null) Native.say("That picture can't be read, so nothing changed.", Native.now());
        else Native.paper(screen, name, Native.now());
        settled();
    }

    private void saveLook(Uri file) {
        try {
            JSONObject look = new JSONObject(Native.look());
            JSONArray names = look.optJSONArray("papers"), pictures = new JSONArray();
            for (int i = 0; names != null && i < names.length(); i++) {
                java.io.File picture = names.isNull(i) ? null : new java.io.File(art(), names.getString(i));
                boolean there = picture != null && picture.isFile();
                pictures.put(there ? Base64.encodeToString(Files.readAllBytes(picture.toPath()), Base64.NO_WRAP) : JSONObject.NULL);
            }
            look.remove("papers");
            save(file, look.put("pictures", pictures).toString(), "look");
        } catch (IOException | JSONException | RuntimeException | OutOfMemoryError problem) {
            Native.say("The theme couldn't be saved.", Native.now());
            settled();
        }
    }

    /** The pictures in a look may come from anyone, so they are read and saved like any other picture. */
    private void openLook(Uri file) {
        try {
            String text = read(file, MAX_LOOK);
            String[] names = {"", ""};
            JSONObject look = new JSONObject(text);
            JSONArray pictures = look.has("cartiganLook") ? look.optJSONArray("pictures") : null;
            for (int i = 0; pictures != null && i < Math.min(2, pictures.length()); i++) {
                if (pictures.isNull(i)) continue;
                byte[] bytes = Base64.decode(pictures.getString(i), Base64.DEFAULT);
                String name = paper(ImageDecoder.createSource(ByteBuffer.wrap(bytes)));
                if (name != null) names[i] = name;
            }
            look.remove("pictures");
            Native.openLook(look.toString(), names[0], names[1], Native.now());
        } catch (IOException | JSONException | RuntimeException | OutOfMemoryError | StackOverflowError problem) {
            Native.say("That file isn't a Cartigan theme, so nothing changed.", Native.now());
        }
        settled();
    }

    private void openBackup(Uri file) {
        try {
            Native.restore(read(file, MAX_BACKUP), Native.now());
        } catch (IOException | RuntimeException problem) {
            Native.say("That file can't be read, so nothing changed.", Native.now());
        }
        settled();
    }

    @Override public void onRequestPermissionsResult(int request, String[] wanted, int[] results) {
        super.onRequestPermissionsResult(request, wanted, results);
        if (request == Shots.ACCESS && shots != null) shots.answered();
    }

    @Override protected void onActivityResult(int request, int result, Intent data) {
        super.onActivityResult(request, result, data);
        // Both a choice and a cancel close the picker.
        if (isFolderPicker(request)) showPicker(false);
        if (request == Shots.DROP || request == Shots.DROP_OLD) {
            if (shots != null) shots.dropped(request, result == RESULT_OK);
            return;
        }
        if (request == Below.HELLO) {
            Below.answered(this, result == RESULT_OK);
            checks.execute(this::device);
            return;
        }
        if (request == Widgets.BIND || request == Widgets.CONFIGURE) {
            widgets.answered(request, result == RESULT_OK);
            return;
        }
        if (result != RESULT_OK || data == null || data.getData() == null) return;
        Uri picked = data.getData();
        if (request == SAVE_REPORT) {
            work.execute(() -> save(picked, Device.report(this), "report"));
            return;
        }
        if (request == OPEN_FIT) {
            work.execute(() -> openFit(picked));
            return;
        }
        if (request == PAPER_ABOVE || request == PAPER_BELOW) {
            work.execute(() -> choosePaper(request == PAPER_ABOVE ? 0 : 1, picked));
            return;
        }
        if (request == SAVE_LOOK || request == OPEN_LOOK) {
            work.execute(() -> {
                if (request == SAVE_LOOK) saveLook(picked);
                else openLook(picked);
            });
            return;
        }
        if (request == SAVE_BACKUP || request == OPEN_BACKUP) {
            work.execute(() -> {
                if (request == SAVE_BACKUP) saveBackup(picked);
                else openBackup(picked);
            });
            return;
        }
        if (request == PICK_SONGS) {
            try {
                songs.choose(picked);
            } catch (SecurityException refused) {
                Native.say("Android didn't allow access to that folder. Pick another one.", Native.now());
                settled();
            }
            return;
        }
        try {
            String kind = request == PICK_ROMS ? Folders.ROMS : request == PICK_MORE ? Folders.MORE : Folders.ES_DE;
            if (!folders.choose(kind, picked)) {
                Native.say("Cartigan already reads that folder.", Native.now());
                settled();
                return;
            }
            showFolders();
        } catch (SecurityException refused) {
            Native.say("Android didn't allow access to that folder. Pick another one.", Native.now());
            settled();
            return;
        }
        scan();
    }

    private void scan() {
        if (folders.chosen(Folders.ROMS) == null) {
            Native.say("Now choose your ROMs folder.", Native.now());
            settled();
            return;
        }
        new Thread(() -> {
            int choice = folders.choice();
            int answer = Native.scan(folders, folders.trees(), Native.now(), System.currentTimeMillis());
            if (answer == Native.KEPT || answer == Native.REPLACED) {
                folders.settle(answer == Native.REPLACED, choice);
                showFolders();
            }
            if (firstScan) {
                // Without a new list, the one that Rescue.java took away is better than none.
                java.io.File list = new java.io.File(getFilesDir(), "library.json"), before = new java.io.File(getFilesDir(), "library.before-rescue.json");
                if (!list.exists() && before.exists()) before.renameTo(list);
            }
            firstScan = false;
            settled();
        }, "scan").start();
        settled();
    }
}
