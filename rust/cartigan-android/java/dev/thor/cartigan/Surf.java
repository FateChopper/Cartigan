package dev.thor.cartigan;

import android.annotation.SuppressLint;
import android.app.Activity;
import android.app.AlertDialog;
import android.content.ActivityNotFoundException;
import android.content.Context;
import android.content.Intent;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.RectF;
import android.net.Uri;
import android.net.http.SslError;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.view.Gravity;
import android.view.InputDevice;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.View;
import android.view.ViewConfiguration;
import android.view.ViewGroup;
import android.view.WindowManager;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;
import android.webkit.CookieManager;
import android.webkit.GeolocationPermissions;
import android.webkit.JsPromptResult;
import android.webkit.JsResult;
import android.webkit.PermissionRequest;
import android.webkit.RenderProcessGoneDetail;
import android.webkit.SslErrorHandler;
import android.webkit.WebBackForwardList;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceError;
import android.webkit.WebResourceRequest;
import android.webkit.WebSettings;
import android.webkit.WebStorage;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.EditText;
import android.widget.FrameLayout;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * A website over the upper screen, or on both, see {@link Twin}. Its pointer and its text come from the lower
 * screen or from the controller. A page gets nothing of Cartigan: no files, no place, no camera, and no way to call it.
 * Everything here runs on the main thread.
 */
final class Surf {
    /** Heights of the screen in a second, with a stick all the way. */
    private static final float POINTER = 1.25f, SCROLL = 2.4f;
    /** How often to look for a field after a press, and the time between. */
    private static final int LOOKS = 5, PAUSE = 200;
    /**
     * Finds the field that has the cursor, also inside of components and of frames from the same
     * website. A frame from another one stays closed, and the answer says so.
     */
    private static final String FIELD = """
            const deep = () => {
              let at = document.activeElement, left = 0, top = 0;
              for (let i = 0; i < 20 && at; i++) {
                if (at.shadowRoot && at.shadowRoot.activeElement) { at = at.shadowRoot.activeElement; continue; }
                if (at.tagName !== 'IFRAME' && at.tagName !== 'FRAME') break;
                let inner = null;
                try { inner = at.contentDocument; } catch (closed) {}
                if (!inner) return { frame: at, left, top };
                const own = at.getBoundingClientRect();
                left += own.left + at.clientLeft;
                top += own.top + at.clientTop;
                at = inner.activeElement;
              }
              return { field: at, left, top };
            };
            const kinds = ['text', 'search', 'url', 'email', 'tel', 'number', 'password'];
            const writes = (e) => !!e && e.tagName === 'INPUT' && kinds.includes(e.type) && !e.readOnly && !e.disabled;
            const name = (e) => [e.tagName, e.id, e.name, e.type, e.offsetLeft, e.offsetWidth].join();
            const picks = (e) => e.tagName === 'SELECT' && !e.multiple && !e.disabled ? [...e.options].map((o) => o.label || o.text) : null;
            const long = (e) => !!e && (e.isContentEditable || e.tagName === 'TEXTAREA' && !e.readOnly && !e.disabled);
            """;
    /** Takes the place of the click, as parts of what is in sight. */
    private static final String ASK = "((across, down) => {" + FIELD + """
              const { field, frame, left, top } = deep();
              const at = field || frame;
              if (!at) return null;
              // In a frame that Cartigan doesn't know, Android shows the list itself.
              const list = at.ownerDocument.cartigan ? picks(at) : null;
              const r = at.getBoundingClientRect();
              const who = name(at);
              const seen = window.visualViewport;
              const x = seen.offsetLeft + across * seen.width - left, y = seen.offsetTop + down * seen.height - top;
              const over = x >= r.left && x <= r.right && y >= r.top && y <= r.bottom;
              if (frame) return ['frame', '', who, over];
              if (list) return ['select', JSON.stringify([at.selectedIndex, ...list]), who, over];
              if (writes(at)) return at.value.length > 900 ? ['area', '', who, over] : [at.type, at.value, who, over];
              return long(at) ? ['area', '', who, over] : null;
            })""";
    /** The list of a field would open on the hidden screen, where nobody could press it. Cartigan shows it instead. */
    private static final String KEEP = """
            if (!document.cartigan) {
              document.cartigan = true;
              document.addEventListener('mousedown', (event) => {
                const at = event.composedPath()[0], list = at && at.closest ? at.closest('select') : null;
                if (!list || list.multiple || list.disabled) return;
                event.preventDefault();
                list.focus();
              }, true);
            }
            """;
    /** Takes the place in the list and the field. */
    private static final String PICK = "((place, who) => {" + FIELD + """
              const { field } = deep();
              if (!field || name(field) !== who || !picks(field)) return;
              const one = field.options[place];
              if (!one || one.disabled || one.parentNode.disabled) return;
              field.selectedIndex = place;
              field.dispatchEvent(new Event('input', { bubbles: true }));
              field.dispatchEvent(new Event('change', { bubbles: true }));
            })""";
    /**
     * Takes the text, whether it replaces what is there, and the field that it is for. Answers
     * whether nothing else is empty, or nothing if another field has the cursor now.
     */
    private static final String WRITE = "((text, all, who) => {" + FIELD + """
              const { field, frame } = deep();
              const at = field || frame;
              if (!at || name(at) !== who) return null;
              if (frame) return 'frame';
              if (!writes(field) && !long(field)) return null;
              const page = field.ownerDocument;
              if (all) field.select();
              page.execCommand(text ? 'insertText' : 'delete', false, text);
              if (all && field.value !== text) {
                const own = Object.getOwnPropertyDescriptor(page.defaultView.HTMLInputElement.prototype, 'value');
                own.set.call(field, text);
                field.dispatchEvent(new Event('input', { bubbles: true }));
              }
              field.dispatchEvent(new Event('change', { bubbles: true }));
              if (!all || !field.form) return all;
              return ![...field.form.elements].some((e) => e !== field && writes(e) && !e.value && e.offsetParent);
            })""";

    private final Activity activity;
    private final Runnable settled;
    private FrameLayout room;
    private Page page;
    private Arrow arrow;
    /** What puts the page on both screens, if it is there. */
    private Twin twin;
    /** Where the close-up goes on the lower screen, or nothing for a page only above. */
    private RectF lens;
    private float round;
    private ScreenView over, below;
    private final Handler main = new Handler(Looper.getMainLooper());
    /** Something that the page asks. */
    private AlertDialog question;
    /** A video that has the whole screen. */
    private View film;
    private WebChromeClient.CustomViewCallback filmGone;
    private boolean loaded, loading, seen, steers, stopped, moving, wide;
    private float leftX, leftY, right, x, y;
    private long moved;
    /** The field that the player saw last, and whether new text takes the place of the old one. */
    private String last = "";
    /** Counts the pages, so text goes only to the one that it was typed for. */
    private int pages, asked;
    /** Counts the presses, so only the last one opens the keyboard. */
    private int presses;
    /** The address that was last made a safe one. Some websites send that back to where it came from. */
    private String secured = "";
    /** The address that Cartigan asked for last. */
    private String entered = "";
    private boolean replaces, inFrame;
    /** What Cartigan said last about the page, also while there is none yet. */
    private boolean shows, points;
    /** Opens the page as soon as new windows have their size. */
    private Runnable waiting;

    Surf(Activity activity, Runnable settled) {
        this.activity = activity;
        this.settled = settled;
    }

    void run(ScreenView over, ScreenView below, JSONObject effect) throws JSONException {
        this.over = over;
        this.below = below;
        String what = effect.getString("what");
        switch (what) {
            case "ready" -> ready();
            case "open" -> {
                wide = effect.getBoolean("wide");
                open(effect.getString("url"), null);
            }
            case "outside" -> outside(effect.getString("url"));
            case "wide" -> {
                wide = effect.getBoolean("on");
                if (page != null) {
                    page.dress(wide);
                    page.reload();
                }
            }
            case "lens" -> lens(effect);
            case "forget" -> forget();
            case "close" -> close();
            case "show" -> {
                shows = effect.getBoolean("shown");
                points = effect.getBoolean("pointer");
                if (page != null) show(shows, points);
            }
            default -> {
                if (page != null) use(what, effect);
            }
        }
    }

    private void use(String what, JSONObject effect) throws JSONException {
        switch (what) {
            case "past" -> {
                if (film != null) endFilm();
                else if (page.canGoBack()) page.goBack();
            }
            case "ahead" -> page.goForward();
            case "reload" -> page.reload();
            case "move" -> move((float) effect.getDouble("x"), (float) effect.getDouble("y"));
            case "scroll" -> scroll((float) effect.getDouble("by"));
            case "click" -> click();
            case "write" -> write(effect.getString("text"), effect.getBoolean("enter"));
        }
    }

    /** The code for websites is large. Loading it while nothing moves would still cost a few frames. */
    private void ready() {
        if (loaded) return;
        loaded = true;
        new Thread(() -> {
            try {
                WebSettings.getDefaultUserAgent(activity);
            } catch (RuntimeException missing) {
                // Opening a page says so.
            }
        }, "web").start();
    }

    /** The page moves into the close-up, or out of it. Android can't move it while it runs, so it starts again. */
    private void lens(JSONObject effect) throws JSONException {
        JSONArray place = effect.optJSONArray("place");
        RectF wanted = null;
        if (place != null) {
            float left = (float) place.getDouble(0), top = (float) place.getDouble(1);
            wanted = new RectF(left, top, left + (float) place.getDouble(2), top + (float) place.getDouble(3));
            round = (float) effect.getDouble("round");
        }
        boolean same = wanted == null ? lens == null : wanted.equals(lens);
        lens = wanted;
        if (same || page == null) return;
        Bundle kept = new Bundle();
        String url = page.getUrl() == null || loading ? entered : page.getUrl();
        page.saveState(kept);
        close();
        open(url, kept);
        if (page != null) show(shows, points);
    }

    /** Whether the page is where it belongs now. */
    private boolean isPlaced() {
        if (page == null) return false;
        if (twin != null) return lens != null && below != null && twin.isOn(over, below);
        return lens == null && room.getParent() == Twin.root(over);
    }

    private void open(String url, Bundle kept) {
        if (over == null || Twin.root(over) == null) {
            ended("The upper screen isn't there for a website.");
            return;
        }
        if (!isPlaced()) {
            close();
            boolean two = lens != null && below != null && below != over;
            if (two && (below.getWidth() == 0 || over.getWidth() == 0)) {
                waiting = () -> {
                    waiting = null;
                    open(url, kept);
                    if (page != null) show(shows, points);
                };
                main.postDelayed(waiting, stopped ? 500 : 30);
                return;
            }
            if (two && !openTwin()) {
                // Cartigan answers with the pad, and then the page opens above.
                lens = null;
                Native.webFlat(Native.now());
                settled.run();
            }
            Context own = twin != null ? twin.context() : over.getContext();
            try {
                page = new Page(own);
            } catch (RuntimeException missing) {
                // Android replaces its web part now and then, and some devices have none.
                page = null;
                if (twin != null) twin.leave(false);
                twin = null;
                ended("Android has no web view that works right now. Look for updates of Android System WebView.");
                return;
            }
            room = twin != null ? twin.room : new FrameLayout(own);
            room.setBackgroundColor(Color.WHITE);
            room.addView(page, new FrameLayout.LayoutParams(-1, -1));
            int finer = twin != null ? Twin.FINER : 1;
            if (twin == null) {
                room.setAlpha(0);
                arrow = new Arrow(own);
                room.addView(arrow, new FrameLayout.LayoutParams(arrow.side, arrow.side, Gravity.TOP | Gravity.LEFT));
                Twin.root(over).addView(room, new FrameLayout.LayoutParams(-1, -1));
            }
            x = over.getWidth() * finer / 2f;
            y = over.getHeight() * finer / 2f;
            place(true);
            page.requestFocus();
            // The hidden window never has the buttons, but the page may think so, or it shows no cursor.
            if (twin != null) page.dispatchWindowFocusChanged(true);
        }
        entered = url;
        loading = true;
        endFilm();
        page.dress(wide);
        secured = "";
        WebBackForwardList past = kept == null ? null : page.restoreState(kept);
        // Another address may have been on its way.
        if (past == null || past.getCurrentItem() == null || !url.equals(past.getCurrentItem().getUrl())) page.loadUrl(url);
    }

    private boolean openTwin() {
        try {
            twin = new Twin(activity, over, below, lens, round, new Twin.Finger() {
                private float downX, downY;
                /** The finger on the upper screen didn't move, so it can still be a tap. */
                private boolean still;

                @Override public void down() {
                    Native.webTouch(false, Native.now());
                    settled.run();
                }

                @Override public void tap(float toX, float toY) {
                    if (!steers()) return;
                    x = toX;
                    y = toY;
                    place(false);
                    Native.webTouch(true, Native.now());
                    settled.run();
                    click();
                }

                @Override public void above(MotionEvent event) {
                    if (page == null) return;
                    (film != null ? film : page).dispatchTouchEvent(event);
                    int what = event.getActionMasked();
                    if (what == MotionEvent.ACTION_DOWN) {
                        downX = event.getX();
                        downY = event.getY();
                        still = true;
                        down();
                    }
                    int slop = ViewConfiguration.get(page.getContext()).getScaledTouchSlop();
                    if (event.getPointerCount() > 1 || Math.hypot(event.getX() - downX, event.getY() - downY) > slop) still = false;
                    boolean tapped = still && what == MotionEvent.ACTION_UP && event.getEventTime() - event.getDownTime() < 300;
                    if (!tapped || film != null || !steers()) return;
                    x = event.getX();
                    y = event.getY();
                    place(true);
                    look(230);
                }

                @Override public void push(float atX, float atY, float down) {
                    if (steers()) wheel(atX, atY, down);
                }
            });
        } catch (RuntimeException refused) {
            twin = null;
            return false;
        }
        check();
        return true;
    }

    /** Nothing may arrive from the hidden screen. Then there is the pad instead. */
    private void check() {
        Twin own = twin;
        main.postDelayed(() -> {
            if (own == null || twin != own || own.works() || stopped) return;
            Native.webFlat(Native.now());
            settled.run();
        }, 4000);
    }

    private void show(boolean shown, boolean points) {
        seen = shown;
        steers = shown && points;
        if (!steers) leftX = leftY = right = 0;
        keepAway(shown);
        if (shown && !stopped) page.onResume();
        if (!shown) page.onPause();
        if (twin != null) {
            twin.show(shown, steers);
            return;
        }
        arrow.animate().alpha(steers ? 1 : 0).setDuration(140);
        room.animate().cancel();
        if (shown) {
            room.setVisibility(View.VISIBLE);
            room.animate().alpha(1).setDuration(220).withEndAction(null);
        } else {
            FrameLayout own = room;
            room.animate().alpha(0).setDuration(160).withEndAction(() -> own.setVisibility(View.INVISIBLE));
        }
    }

    /** Android's keyboard would cover the page. Cartigan has its own on the lower screen. */
    private void keepAway(boolean on) {
        int flag = WindowManager.LayoutParams.FLAG_ALT_FOCUSABLE_IM;
        activity.getWindow().setFlags(on ? flag : 0, flag);
    }

    void close() {
        steers = false;
        if (waiting != null) main.removeCallbacks(waiting);
        waiting = null;
        if (page == null) return;
        endFilm();
        if (question != null) question.cancel();
        question = null;
        keepAway(false);
        FrameLayout gone = room;
        Page old = page;
        Twin both = twin;
        room = null;
        page = null;
        twin = null;
        arrow = null;
        last = "";
        old.onPause();
        if (both != null) {
            both.leave(!stopped);
            if (stopped) old.destroy();
            else main.postDelayed(old::destroy, 200);
            return;
        }
        gone.animate().cancel();
        // A last look at it while it goes, if its window stays.
        if (stopped || gone.getAlpha() == 0 || !gone.isAttachedToWindow()) remove(gone, old);
        else gone.animate().alpha(0).setDuration(160).withEndAction(() -> remove(gone, old));
    }

    private static void remove(FrameLayout gone, Page old) {
        if (gone.getParent() instanceof ViewGroup root) root.removeView(gone);
        gone.removeAllViews();
        old.destroy();
    }

    /** Cartigan went out of sight, or came back. */
    void stop(boolean stopped) {
        this.stopped = stopped;
        if (page == null) return;
        if (stopped) {
            leftX = leftY = right = 0;
            page.onPause();
        } else if (seen) {
            page.onResume();
        }
        if (!stopped) check();
    }

    private void forget() {
        CookieManager.getInstance().removeAllCookies(null);
        CookieManager.getInstance().flush();
        WebStorage.getInstance().deleteAllData();
        try {
            WebView any = page != null ? page : new WebView(activity);
            any.clearCache(true);
            any.clearHistory();
            any.clearFormData();
            if (any != page) any.destroy();
        } catch (RuntimeException missing) {
            // Without a web view there is no cache either.
        }
    }

    private void outside(String url) {
        try {
            activity.startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(url)).addCategory(Intent.CATEGORY_BROWSABLE));
        } catch (ActivityNotFoundException | SecurityException none) {
            say("No other app opens websites here.");
        }
    }

    private void say(String text) {
        Native.say(text, Native.now());
        settled.run();
    }

    private void ended(String reason) {
        Native.webEnded(reason, Native.now());
        settled.run();
    }

    private void report() {
        if (page == null) return;
        String url = page.getUrl(), title = page.getTitle();
        Native.web(url == null ? "" : url, title == null || title.equals(url) ? "" : title, page.getProgress(),
                film != null || page.canGoBack(), page.canGoForward(), Native.now());
        settled.run();
    }

    // The pointer -------------------------------------------------------------------------------

    /** Whether the sticks belong to the page. */
    boolean steers() {
        return steers && page != null && !stopped;
    }

    void sticks(float leftX, float leftY, float right) {
        this.leftX = leftX;
        this.leftY = leftY;
        this.right = right;
        if (moving || leftX == 0 && leftY == 0 && right == 0) return;
        moving = true;
        moved = SystemClock.uptimeMillis();
        room.postOnAnimation(this::glide);
    }

    private void glide() {
        moving = false;
        if (!steers() || leftX == 0 && leftY == 0 && right == 0) return;
        long now = SystemClock.uptimeMillis();
        float time = Math.min(50, now - moved) / 1000f;
        moved = now;
        // Half of the way is a quarter of the speed, so small links are easy to meet.
        float far = (float) Math.hypot(leftX, leftY);
        if (far > 0) move(leftX * far * POINTER * time, leftY * far * POINTER * time);
        if (right != 0) scroll(right * Math.abs(right) * SCROLL * time);
        moving = true;
        room.postOnAnimation(this::glide);
    }

    private void move(float dx, float dy) {
        // A new page has no size yet.
        if (room.getWidth() == 0) return;
        x = Math.max(0, Math.min(room.getWidth() - 1, x + dx * room.getHeight()));
        y = Math.max(0, Math.min(room.getHeight() - 1, y + dy * room.getHeight()));
        place(true);
        send(x, y, MotionEvent.ACTION_HOVER_MOVE, 0);
    }

    /** Puts the pointer where it is. The close-up goes along with a stick, but not with a finger on it. */
    private void place(boolean follow) {
        if (twin != null) {
            twin.point(x, y, follow);
            return;
        }
        arrow.setTranslationX(x - arrow.tip);
        arrow.setTranslationY(y - arrow.tip);
    }

    private void scroll(float by) { wheel(x, y, by * room.getHeight()); }

    /** The page goes down by this many of its pixels, or the part of it that is there. */
    private void wheel(float atX, float atY, float down) {
        // The page counts a turn of the wheel in the size of its own screen.
        float step = ViewConfiguration.get(page.getContext()).getScaledVerticalScrollFactor();
        send(atX, atY, MotionEvent.ACTION_SCROLL, -down / Math.max(1, step));
    }

    /** What a mouse does. */
    private void send(float atX, float atY, int action, float wheel) {
        long now = SystemClock.uptimeMillis();
        MotionEvent.PointerProperties[] who = {new MotionEvent.PointerProperties()};
        who[0].toolType = MotionEvent.TOOL_TYPE_MOUSE;
        MotionEvent.PointerCoords[] where = {new MotionEvent.PointerCoords()};
        where[0].x = atX;
        where[0].y = atY;
        where[0].setAxisValue(MotionEvent.AXIS_VSCROLL, wheel);
        MotionEvent event = MotionEvent.obtain(now, now, action, 1, who, where, 0, 0, 1, 1, 0, 0, InputDevice.SOURCE_MOUSE, 0);
        (film != null ? film : page).dispatchGenericMotionEvent(event);
        event.recycle();
    }

    private void click() {
        View target = film != null ? film : page;
        secured = "";
        long now = SystemClock.uptimeMillis();
        if (twin != null) twin.press();
        else arrow.press();
        touch(target, now, now, MotionEvent.ACTION_DOWN);
        target.postDelayed(() -> {
            touch(target, now, SystemClock.uptimeMillis(), MotionEvent.ACTION_UP);
            if (target == page) look(180);
        }, 50);
    }

    private void touch(View target, long begun, long now, int action) {
        MotionEvent event = MotionEvent.obtain(begun, now, action, x, y, 0);
        event.setSource(InputDevice.SOURCE_TOUCHSCREEN);
        target.dispatchTouchEvent(event);
        event.recycle();
    }

    // Text --------------------------------------------------------------------------------------

    /**
     * Looks for the field of the last press. A page made for computers waits for a second tap before it
     * takes the first one, and others open their field late, so this looks for a second.
     */
    private void look(long after) {
        // The arrow can be somewhere else by the time that the field is there.
        String find = ASK + "(" + x / room.getWidth() + "," + y / room.getHeight() + ")";
        ask(new Press(page, find, ++presses, pages), LOOKS, after);
    }

    /** One press on a page, and the script that finds the field it chose. */
    private record Press(Page own, String find, int number, int there) {}

    /** Whether nothing came after it, neither another press nor another page. */
    private boolean counts(Press press) {
        return page == press.own && press.number == presses && press.there == pages;
    }

    private void ask(Press press, int left, long after) {
        main.postDelayed(() -> {
            if (counts(press)) ask(press, left);
        }, after);
    }

    /** Nothing of the field is written down. */
    private void ask(Press press, int left) {
        Page own = press.own;
        own.evaluateJavascript(press.find, answer -> {
            if (!counts(press) || !steers()) return;
            try {
                if (answer == null || answer.equals("null")) {
                    if (left > 0) ask(press, left - 1, PAUSE);
                    else last = "";
                    return;
                }
                JSONArray field = new JSONArray(answer);
                String who = field.getString(2), kind = field.getString(0);
                boolean again = who.equals(last) && !field.getBoolean(3);
                last = who;
                asked = pages;
                if (again) {
                    if (left > 0) ask(press, left - 1, PAUSE);
                    return;
                }
                if (kind.equals("select")) {
                    if (field.getBoolean(3)) pick(own, new JSONArray(field.getString(1)), who);
                    return;
                }
                inFrame = kind.equals("frame");
                if (inFrame) {
                    EditorInfo info = new EditorInfo();
                    if (own.field(info) == null) return;
                    int type = info.inputType & (android.text.InputType.TYPE_MASK_CLASS | android.text.InputType.TYPE_MASK_VARIATION);
                    boolean secret = type == (android.text.InputType.TYPE_CLASS_TEXT | android.text.InputType.TYPE_TEXT_VARIATION_WEB_PASSWORD)
                            || type == (android.text.InputType.TYPE_CLASS_TEXT | android.text.InputType.TYPE_TEXT_VARIATION_PASSWORD);
                    kind = secret ? "password" : "text";
                }
                replaces = !inFrame && !kind.equals("area");
                Native.webField(kind, field.getString(1), Native.now());
                settled.run();
            } catch (JSONException odd) {
                // A page can change what these functions answer. Then it gets no text.
            }
        });
    }

    /** Lets the page know that Cartigan shows its lists. */
    private void settle() {
        if (page != null) page.evaluateJavascript(KEEP, null);
    }

    private void pick(Page own, JSONArray list, String who) throws JSONException {
        String[] names = new String[list.length() - 1];
        for (int i = 0; i < names.length; i++) names[i] = list.getString(i + 1);
        if (names.length == 0) return;
        int page = pages;
        question(new AlertDialog.Builder(activity).setSingleChoiceItems(names, list.getInt(0), (dialog, place) -> {
            dialog.dismiss();
            if (this.page == own && pages == page) own.evaluateJavascript(PICK + "(" + place + "," + JSONObject.quote(who) + ")", null);
        }));
    }

    private void question(AlertDialog.Builder asks) {
        if (question != null) question.cancel();
        // The sticks belong to it now, so nobody would hear that they went back.
        leftX = leftY = right = 0;
        question = asks.show();
    }

    private void write(String text, boolean enter) {
        Page own = page;
        if (asked != pages) {
            say("The page changed, so nothing was typed.");
            return;
        }
        own.evaluateJavascript(WRITE + "(" + JSONObject.quote(inFrame ? "" : text) + "," + replaces + "," + JSONObject.quote(last) + ")", answer -> {
            if (page != own) return;
            if (answer == null || answer.equals("null")) say("The page changed, so nothing was typed.");
            else if (answer.equals("\"frame\"")) writeFrame(own, text);
            else if (enter && answer.equals("true")) {
                own.dispatchKeyEvent(new KeyEvent(KeyEvent.ACTION_DOWN, KeyEvent.KEYCODE_ENTER));
                own.dispatchKeyEvent(new KeyEvent(KeyEvent.ACTION_UP, KeyEvent.KEYCODE_ENTER));
            }
        });
    }

    /** Text for a frame of another website, which takes it like from any keyboard. */
    private static void writeFrame(Page own, String text) {
        InputConnection field = own.field(new EditorInfo());
        if (field == null) return;
        android.os.Handler thread = field.getHandler();
        Runnable write = () -> field.commitText(text, 1);
        if (thread != null) thread.post(write);
        else write.run();
    }

    private void endFilm() {
        if (film == null) return;
        View old = film;
        film = null;
        room.removeView(old);
        WebChromeClient.CustomViewCallback gone = filmGone;
        filmGone = null;
        if (gone != null) gone.onCustomViewHidden();
        report();
    }

    /** The website. */
    @SuppressLint("ViewConstructor")
    private final class Page extends WebView {
        private final String usual;

        @SuppressLint("SetJavaScriptEnabled")
        Page(Context context) {
            super(context);
            WebSettings may = getSettings();
            usual = may.getUserAgentString();
            may.setJavaScriptEnabled(true);
            may.setDomStorageEnabled(true);
            may.setAllowFileAccess(false);
            may.setAllowContentAccess(false);
            may.setGeolocationEnabled(false);
            may.setMixedContentMode(WebSettings.MIXED_CONTENT_NEVER_ALLOW);
            may.setSupportMultipleWindows(false);
            may.setJavaScriptCanOpenWindowsAutomatically(false);
            may.setUseWideViewPort(true);
            may.setLoadWithOverviewMode(true);
            may.setBuiltInZoomControls(true);
            may.setDisplayZoomControls(false);
            CookieManager.getInstance().setAcceptThirdPartyCookies(this, false);
            // Android offers to keep passwords otherwise.
            setImportantForAutofill(IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS);
            setWebViewClient(new Client());
            setWebChromeClient(new Chrome());
            setDownloadListener((url, agent, how, type, size) -> {
                loading = false;
                say("Files aren't loaded here. The globe opens this page in your own browser.");
            });
        }

        /** The page for a computer needs the name of one. */
        void dress(boolean wide) {
            getSettings().setUserAgentString(!wide ? usual
                    : usual.replaceFirst("\\([^)]*\\)", "(X11; Linux x86_64)").replace(" Mobile ", " ").replace("Version/4.0 ", ""));
        }

        /** The line to the field with the cursor, wherever it is in the page. */
        InputConnection field(EditorInfo info) {
            return super.onCreateInputConnection(info);
        }

        @Override public boolean onCheckIsTextEditor() { return false; }
        @Override public InputConnection onCreateInputConnection(EditorInfo info) { return null; }
    }

    private final class Client extends WebViewClient {
        @Override public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
            Uri to = request.getUrl();
            String kind = to.getScheme();
            if ("https".equalsIgnoreCase(kind)) return false;
            if ("http".equalsIgnoreCase(kind)) {
                if (!request.isForMainFrame()) return true;
                String safe = to.buildUpon().scheme("https").build().toString();
                if (safe.equals(secured)) {
                    say("This website has no safe page. The globe opens it in your own browser.");
                } else {
                    secured = safe;
                    view.loadUrl(safe);
                }
                return true;
            }
            if ("about".equalsIgnoreCase(kind) || "blob".equalsIgnoreCase(kind) || "data".equalsIgnoreCase(kind)) return request.isForMainFrame();
            if (request.hasGesture()) say("This link needs another app. The globe opens the page in your own browser.");
            return true;
        }

        @Override public void onPageStarted(WebView view, String url, Bitmap icon) {
            last = "";
            loading = false;
            pages++;
            settle();
            report();
        }

        @Override public void onPageFinished(WebView view, String url) {
            settle();
            report();
        }
        @Override public void doUpdateVisitedHistory(WebView view, String url, boolean again) { report(); }

        @Override public void onReceivedError(WebView view, WebResourceRequest request, WebResourceError error) {
            if (request.isForMainFrame() && view == page) say("This website didn't answer.");
        }

        @Override public void onReceivedSslError(WebView view, SslErrorHandler handler, SslError error) {
            handler.cancel();
            if (view == page && error.getUrl() != null && error.getUrl().equals(view.getUrl())) say("This website can't prove who it is, so it stays closed.");
        }

        @Override public boolean onRenderProcessGone(WebView view, RenderProcessGoneDetail detail) {
            if (view == page) {
                close();
                ended("This website needed more than there is, so it was closed.");
            }
            return true;
        }
    }

    private final class Chrome extends WebChromeClient {
        @Override public void onProgressChanged(WebView view, int progress) { report(); }
        @Override public void onReceivedTitle(WebView view, String title) { report(); }
        @Override public void onPermissionRequest(PermissionRequest request) { request.deny(); }

        @Override public void onGeolocationPermissionsShowPrompt(String origin, GeolocationPermissions.Callback answer) {
            answer.invoke(origin, false, false);
        }

        @Override public void onShowCustomView(View view, CustomViewCallback gone) {
            if (page == null || film != null) {
                gone.onCustomViewHidden();
                return;
            }
            film = view;
            filmGone = gone;
            view.setBackgroundColor(Color.BLACK);
            // Right above the page, so the pointer stays in front.
            room.addView(view, 1, new FrameLayout.LayoutParams(-1, -1));
            report();
        }

        @Override public void onHideCustomView() { endFilm(); }

        @Override public boolean onJsAlert(WebView view, String url, String text, JsResult result) {
            return asks(view, url, text, null, result, () -> {});
        }

        @Override public boolean onJsConfirm(WebView view, String url, String text, JsResult result) {
            return asks(view, url, text, null, result, () -> {});
        }

        @Override public boolean onJsBeforeUnload(WebView view, String url, String text, JsResult result) {
            return asks(view, url, "Leave this page? What you typed there may be lost.", null, result, () -> loading = false);
        }

        @Override public boolean onJsPrompt(WebView view, String url, String text, String usual, JsPromptResult result) {
            EditText field = new EditText(activity);
            field.setSingleLine();
            field.setText(usual);
            return asks(view, url, text, field, result, () -> {});
        }

        /** Android would open these on the screen with the page. */
        private boolean asks(WebView view, String url, String text, EditText field, JsResult result, Runnable stays) {
            if (view != page || !seen || stopped) {
                result.cancel();
                return true;
            }
            question(new AlertDialog.Builder(activity).setTitle(Uri.parse(url).getHost()).setMessage(text).setView(field)
                    .setPositiveButton(android.R.string.ok, (dialog, which) -> {
                        if (field != null && result instanceof JsPromptResult typed) typed.confirm(field.getText().toString());
                        else result.confirm();
                    })
                    .setNegativeButton(android.R.string.cancel, (dialog, which) -> {
                        stays.run();
                        result.cancel();
                    })
                    .setOnCancelListener(dialog -> {
                        stays.run();
                        result.cancel();
                    }));
            return true;
        }

        /** Without a picture of its own Android shows a gray triangle before every video. */
        @Override public Bitmap getDefaultVideoPoster() {
            return Bitmap.createBitmap(1, 1, Bitmap.Config.ARGB_8888);
        }
    }

    /** The pointer over a page that is only on the upper screen. */
    private static final class Arrow extends View {
        final int side;
        final float tip;
        private final Pointer pointer;

        Arrow(Context context) {
            super(context);
            float unit = Pointer.unit(context);
            pointer = new Pointer(unit);
            side = Math.round(44 * unit);
            tip = 6 * unit;
            setPivotX(tip);
            setPivotY(tip);
            setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO);
        }

        void press() {
            animate().scaleX(0.8f).scaleY(0.8f).setDuration(60).withEndAction(() -> animate().scaleX(1).scaleY(1).setDuration(140));
        }

        @Override protected void onDraw(Canvas canvas) { pointer.draw(canvas, tip, tip, 1); }
    }
}
