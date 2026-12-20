package dev.thor.home;

import android.app.Activity;
import android.app.Instrumentation;
import android.graphics.Rect;
import android.os.Build;
import android.os.Looper;
import android.os.SystemClock;
import android.view.InputDevice;
import android.view.KeyCharacterMap;
import android.view.KeyEvent;
import android.view.View;
import android.view.ViewGroup;
import android.webkit.WebView;

import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicReference;

/** Offline instrumentation probe. Call on the instrumentation thread, after launching MainActivity. */
public final class LauncherProbe {
    private static final String HOME = "https://appassets.androidplatform.net/index.html";
    private static final String HELPERS =
            "const one=s=>document.querySelector(s), sheet=one('#sheet')," +
            "visible=e=>!!(e&&e.getClientRects().length&&getComputedStyle(e).visibility!=='hidden')," +
            "row=t=>Array.from(document.querySelectorAll('#sheet button')).find(b=>" +
            "visible(b)&&b.querySelector('span')?.textContent===t)," +
            "tap=b=>{if(!visible(b)||b.disabled)return false;b.click();return true;}," +
            "on=t=>visible(one('#sheet .preferences'))&&!!row(t)?.classList.contains('current');";
    private static final String CAROUSEL =
            "sheet.hidden&&!one('[data-opening]')&&visible(one('#home .ld-folders .ld-reel'))";
    private static final String KEYBOARD =
            "visible(one('#sheet .tk-board input'))&&visible(one('#sheet .tk-grid [data-key=q]'))";

    private final Activity activity;
    private final long deadline = SystemClock.elapsedRealtime() + 190_000;
    private String state = "not started";

    private LauncherProbe(Activity activity) { this.activity = activity; }

    public static void run(Instrumentation runner, Activity activity, boolean upgraded) throws Exception {
        if (Looper.myLooper() == Looper.getMainLooper())
            throw new IllegalStateException("LauncherProbe requires the instrumentation worker");
        if (Build.VERSION.SDK_INT != 35 || !("ranchu".equals(Build.HARDWARE) || "goldfish".equals(Build.HARDWARE)))
            throw new IllegalStateException("LauncherProbe requires an isolated API 35 emulator");
        if (!runner.getTargetContext().getPackageName().equals(activity.getPackageName()))
            throw new AssertionError("The activity does not belong to the instrumentation target");
        LauncherProbe probe = new LauncherProbe(activity);
        probe.startup(upgraded);
        probe.updates(upgraded);
        probe.keyboard();
    }

    private void startup(boolean upgraded) throws Exception {
        if (!upgraded) {
            await("first-run setup", "!!row('Skip setup')&&!!row('Folder view')", 90_000);
            click("choose carousel", "row('Folder view')");
            await("folder view changed", "row('Folder view')?.querySelector('small')?.textContent==='Carousel'");
            click("skip setup", "row('Skip setup')");
        }
        await("carousel Home without setup", CAROUSEL, upgraded ? 90_000 : 10_000);
        Check.pass(upgraded ? "Upgrade retained Carousel and skipped completed setup"
                            : "Fresh setup changed Folder view to Carousel and opened Home");
    }

    private void updates(boolean upgraded) throws Exception {
        key(KeyEvent.KEYCODE_BUTTON_START);
        await("Settings opened", "on('Android Home app')");
        key(KeyEvent.KEYCODE_DPAD_DOWN);
        await("D-pad moved to Appearance", "on('Appearance')");
        key(KeyEvent.KEYCODE_DPAD_LEFT);
        await("System tab selected", "on('Software updates')");
        Check.pass("Controller Start and D-pad navigated Settings rows and tabs");

        // Choose only the verified Settings row. The update page requests local state.
        // Never press confirm on the update page, where it might check or install.
        click("open Software updates", "row('Software updates')");
        String version = upgraded ? "0.0.5-alpha" : "0.0.4-alpha";
        String revision = upgraded ? "R356" : "R355";
        await("installed version on Software updates",
                "visible(one('#sheet .updates dl'))&&Array.from(document.querySelectorAll('#sheet dt'))" +
                ".some(t=>t.textContent==='Installed'&&t.nextElementSibling.textContent==='" +
                version + " · " + revision + "')");
        Check.pass("Software updates displayed installed " + version + " " + revision);
        key(KeyEvent.KEYCODE_BUTTON_B);
        await("return to Software updates row", "on('Software updates')");
        key(KeyEvent.KEYCODE_BUTTON_B);
        await("close Settings", CAROUSEL);
    }

    private void keyboard() throws Exception {
        key(KeyEvent.KEYCODE_BUTTON_SELECT);
        await("library search keyboard", KEYBOARD + "&&visible(one('#sheet .tk-search'))");
        // Exercise the reported close-before-typing interval, then edit through an actual keycap.
        SystemClock.sleep(1_200);
        click("keyboard still accepting input", "one('#sheet .tk-grid [data-key=q]')");
        String entered = KEYBOARD + "&&one('#sheet .tk-board input').value==='q'";
        await("keycap inserted a character", entered);
        SystemClock.sleep(600);
        if (!test(entered)) throw new AssertionError("Search keyboard or typed character disappeared");
        key(KeyEvent.KEYCODE_BUTTON_B);
        await("cancel search and return Home", CAROUSEL + "&&!one('#sheet .tk-board')");
        Check.pass("Search keyboard stayed open before and after input and B returned to Home");
    }

    private static WebView launcher(View view) {
        if (!view.isShown() || view.getAlpha() == 0) return null;
        if (view instanceof WebView) {
            WebView web = (WebView)view;
            if (web.getImportantForAccessibility() != View.IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS
                    && web.getGlobalVisibleRect(new Rect()) && HOME.equals(web.getUrl())) return web;
        } else if (view instanceof ViewGroup) {
            ViewGroup group = (ViewGroup)view;
            for (int i = 0; i < group.getChildCount(); i++) {
                WebView web = launcher(group.getChildAt(i));
                if (web != null) return web;
            }
        }
        return null;
    }

    private void key(int code) throws Exception {
        CountDownLatch done = new CountDownLatch(1);
        AtomicReference<String> error = new AtomicReference<>();
        activity.runOnUiThread(() -> {
            try {
                if (!activity.hasWindowFocus()) {
                    error.set("activity lost focus");
                    return;
                }
                long time = SystemClock.uptimeMillis();
                int source = code == KeyEvent.KEYCODE_DPAD_DOWN || code == KeyEvent.KEYCODE_DPAD_LEFT
                        ? InputDevice.SOURCE_DPAD : InputDevice.SOURCE_GAMEPAD;
                for (int action : new int[]{ KeyEvent.ACTION_DOWN, KeyEvent.ACTION_UP }) {
                    KeyEvent event = new KeyEvent(time, SystemClock.uptimeMillis(), action, code, 0, 0,
                            KeyCharacterMap.VIRTUAL_KEYBOARD, 0, 0, source);
                    if (!activity.dispatchKeyEvent(event)) error.set("key not handled");
                }
            } catch (RuntimeException failure) {
                error.set(failure.getClass().getSimpleName());
            } finally {
                done.countDown();
            }
        });
        bounded(done, "controller event", 8_000);
        if (error.get() != null) throw new AssertionError(KeyEvent.keyCodeToString(code) + " " + error.get());
    }

    private void click(String step, String target) throws Exception {
        // An action runs exactly once. Only read-only predicates may be retried.
        if (!test("tap(" + target + ")")) throw new AssertionError(step + " failed: " + state);
    }

    private void await(String step, String predicate) throws Exception {
        await(step, predicate, 15_000);
    }

    private void await(String step, String predicate, long limit) throws Exception {
        long until = Math.min(deadline, SystemClock.elapsedRealtime() + limit);
        do {
            if (test(predicate)) return;
            SystemClock.sleep(125);
        } while (SystemClock.elapsedRealtime() < until);
        throw new AssertionError("Timed out waiting for " + step + " (" + state + ")");
    }

    private boolean test(String expression) throws Exception {
        // Only fixed diagnostic codes cross out of the page. No text, profile or URL logging.
        String script = "(()=>{try{" + HELPERS +
                "if(!sheet)return 2;if(" + expression + ")return 1;" +
                "if(visible(one('.tour')))return 3;if(visible(one('.tk-board')))return 4;" +
                "if(visible(one('.updates')))return 5;if(visible(one('.preferences')))return 6;" +
                "return sheet.hidden?7:8;}catch(e){return 9;}})()";
        CountDownLatch done = new CountDownLatch(1);
        AtomicReference<String> result = new AtomicReference<>();
        activity.runOnUiThread(() -> {
            try {
                if (activity.isFinishing() || activity.isDestroyed()) result.set("activity closed");
                else if (!activity.hasWindowFocus()) result.set("activity not focused");
                else {
                    WebView web = launcher(activity.getWindow().getDecorView());
                    if (web != null) {
                        web.evaluateJavascript(script, value -> {
                            result.set(value == null ? "no renderer response" : value);
                            done.countDown();
                        });
                        return;
                    }
                    result.set("no visible launcher WebView");
                }
            } catch (RuntimeException failure) {
                result.set(failure.getClass().getSimpleName());
            }
            done.countDown();
        });
        // A newly booted software-rendered guest may still be loading the
        // WebView provider on the main thread. Match the VM startup budget.
        bounded(done, "launcher WebView", "Home".equals(state) ? 15_000 : 45_000);
        String code = result.get();
        switch (code) {
            case "1": return true;
            case "2": state = "loading document"; break;
            case "3": state = "setup"; break;
            case "4": state = "keyboard"; break;
            case "5": state = "updates"; break;
            case "6": state = "settings"; break;
            case "7": state = "Home"; break;
            case "8": state = "other sheet"; break;
            case "9": throw new AssertionError("Launcher probe script failed");
            default: state = code;
        }
        return false;
    }

    private void bounded(CountDownLatch done, String step, long limit) throws InterruptedException {
        long wait = Math.min(limit, deadline - SystemClock.elapsedRealtime());
        if (wait <= 0 || !done.await(wait, TimeUnit.MILLISECONDS)) {
            AssertionError failure = new AssertionError("No response from " + step + " (" + state + ")");
            failure.setStackTrace(Looper.getMainLooper().getThread().getStackTrace());
            throw failure;
        }
    }
}
