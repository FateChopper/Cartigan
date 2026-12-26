package dev.thor.cartigan;

import android.annotation.SuppressLint;
import android.app.Activity;
import android.content.ActivityNotFoundException;
import android.content.Context;
import android.content.Intent;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.Path;
import android.net.Uri;
import android.net.http.SslError;
import android.os.SystemClock;
import android.view.Gravity;
import android.view.InputDevice;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowManager;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;
import android.webkit.CookieManager;
import android.webkit.GeolocationPermissions;
import android.webkit.PermissionRequest;
import android.webkit.RenderProcessGoneDetail;
import android.webkit.SslErrorHandler;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceError;
import android.webkit.WebResourceRequest;
import android.webkit.WebSettings;
import android.webkit.WebStorage;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.FrameLayout;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * A website over the upper screen. Its pointer and its text come from the lower screen or from the
 * controller. A page gets nothing of Cartigan: no files, no place, no camera, and no way to call it.
 * Everything here runs on the main thread.
 */
final class Surf {
    /** Heights of the screen in a second, with a stick all the way. */
    private static final float POINTER = 1.25f, SCROLL = 2.4f;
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
            const long = (e) => !!e && (e.isContentEditable || e.tagName === 'TEXTAREA' && !e.readOnly && !e.disabled);
            """;
    /** Takes the place of the click, as parts of what is in sight. */
    private static final String ASK = "((across, down) => {" + FIELD + """
              const { field, frame, left, top } = deep();
              const at = field || frame;
              if (!at) return null;
              const r = at.getBoundingClientRect();
              const who = name(at);
              const seen = window.visualViewport;
              const x = seen.offsetLeft + across * seen.width - left, y = seen.offsetTop + down * seen.height - top;
              const over = x >= r.left && x <= r.right && y >= r.top && y <= r.bottom;
              if (frame) return ['frame', '', who, over];
              if (writes(at)) return at.value.length > 900 ? ['area', '', who, over] : [at.type, at.value, who, over];
              return long(at) ? ['area', '', who, over] : null;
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
    private Pointer pointer;
    /** A video that has the whole screen. */
    private View film;
    private WebChromeClient.CustomViewCallback filmGone;
    private boolean loaded, steers, stopped, moving, wide;
    private float leftX, leftY, right, x, y;
    private long moved;
    /** The field that the player saw last, and whether new text takes the place of the old one. */
    private String last = "";
    /** Counts the pages, so text goes only to the one that it was typed for. */
    private int pages, asked;
    /** The address that was last made a safe one. Some websites send that back to where it came from. */
    private String secured = "";
    private boolean replaces, inFrame;

    Surf(Activity activity, Runnable settled) {
        this.activity = activity;
        this.settled = settled;
    }

    void run(ScreenView over, JSONObject effect) throws JSONException {
        String what = effect.getString("what");
        switch (what) {
            case "ready" -> ready();
            case "open" -> {
                wide = effect.getBoolean("wide");
                open(over, effect.getString("url"));
            }
            case "outside" -> outside(effect.getString("url"));
            case "wide" -> {
                wide = effect.getBoolean("on");
                if (page != null) {
                    page.dress(wide);
                    page.reload();
                }
            }
            case "forget" -> forget();
            case "close" -> close();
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
            case "show" -> show(effect.getBoolean("shown"), effect.getBoolean("pointer"));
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

    private void open(ScreenView over, String url) {
        ViewGroup root = over == null ? null : over.getRootView().findViewById(android.R.id.content);
        if (root == null) {
            ended("The upper screen isn't there for a website.");
            return;
        }
        if (page == null || room.getParent() != root) {
            close();
            try {
                page = new Page(over.getContext());
            } catch (RuntimeException missing) {
                // Android replaces its web part now and then, and some devices have none.
                page = null;
                ended("Android has no web view that works right now. Look for updates of Android System WebView.");
                return;
            }
            room = new FrameLayout(over.getContext());
            room.setBackgroundColor(Color.WHITE);
            room.setAlpha(0);
            room.addView(page, new FrameLayout.LayoutParams(-1, -1));
            pointer = new Pointer(over.getContext());
            room.addView(pointer, new FrameLayout.LayoutParams(pointer.side, pointer.side, Gravity.TOP | Gravity.LEFT));
            root.addView(room, new FrameLayout.LayoutParams(-1, -1));
            x = root.getWidth() / 2f;
            y = root.getHeight() / 2f;
            place();
            page.requestFocus();
        }
        endFilm();
        page.dress(wide);
        secured = "";
        page.loadUrl(url);
    }

    private void show(boolean shown, boolean points) {
        steers = shown && points;
        if (!steers) leftX = leftY = right = 0;
        pointer.animate().alpha(steers ? 1 : 0).setDuration(140);
        keepAway(shown);
        room.animate().cancel();
        if (shown) {
            room.setVisibility(View.VISIBLE);
            if (!stopped) page.onResume();
            room.animate().alpha(1).setDuration(220).withEndAction(null);
        } else {
            page.onPause();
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
        if (page == null) return;
        endFilm();
        keepAway(false);
        room.animate().cancel();
        FrameLayout gone = room;
        Page old = page;
        room = null;
        page = null;
        last = "";
        old.onPause();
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
        } else if (room.getVisibility() == View.VISIBLE) {
            page.onResume();
        }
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
        x = Math.max(0, Math.min(room.getWidth() - 1, x + dx * room.getHeight()));
        y = Math.max(0, Math.min(room.getHeight() - 1, y + dy * room.getHeight()));
        place();
        send(MotionEvent.ACTION_HOVER_MOVE, 0);
    }

    private void place() {
        pointer.setTranslationX(x - pointer.tip);
        pointer.setTranslationY(y - pointer.tip);
    }

    private void scroll(float by) {
        float step = android.view.ViewConfiguration.get(activity).getScaledVerticalScrollFactor();
        send(MotionEvent.ACTION_SCROLL, -by * room.getHeight() / Math.max(1, step));
    }

    /** What a mouse does. */
    private void send(int action, float wheel) {
        long now = SystemClock.uptimeMillis();
        MotionEvent.PointerProperties[] who = {new MotionEvent.PointerProperties()};
        who[0].toolType = MotionEvent.TOOL_TYPE_MOUSE;
        MotionEvent.PointerCoords[] where = {new MotionEvent.PointerCoords()};
        where[0].x = x;
        where[0].y = y;
        where[0].setAxisValue(MotionEvent.AXIS_VSCROLL, wheel);
        MotionEvent event = MotionEvent.obtain(now, now, action, 1, who, where, 0, 0, 1, 1, 0, 0, InputDevice.SOURCE_MOUSE, 0);
        (film != null ? film : page).dispatchGenericMotionEvent(event);
        event.recycle();
    }

    private void click() {
        View target = film != null ? film : page;
        secured = "";
        long now = SystemClock.uptimeMillis();
        pointer.press();
        touch(target, now, now, MotionEvent.ACTION_DOWN);
        target.postDelayed(() -> {
            touch(target, now, SystemClock.uptimeMillis(), MotionEvent.ACTION_UP);
            if (target != page) return;
            page.postDelayed(this::ask, 180);
        }, 50);
    }

    private void touch(View target, long begun, long now, int action) {
        MotionEvent event = MotionEvent.obtain(begun, now, action, x, y, 0);
        event.setSource(InputDevice.SOURCE_TOUCHSCREEN);
        target.dispatchTouchEvent(event);
        event.recycle();
    }

    // Text --------------------------------------------------------------------------------------

    /** Looks whether the player pressed on a field. Nothing of it is written down. */
    private void ask() {
        if (page == null) return;
        Page own = page;
        own.evaluateJavascript(ASK + "(" + x / room.getWidth() + "," + y / room.getHeight() + ")", answer -> {
            if (page != own || !steers()) return;
            try {
                if (answer == null || answer.equals("null")) {
                    last = "";
                    return;
                }
                JSONArray field = new JSONArray(answer);
                String who = field.getString(2), kind = field.getString(0);
                boolean again = who.equals(last) && !field.getBoolean(3);
                last = who;
                asked = pages;
                if (again) return;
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
            setDownloadListener((url, agent, how, type, size) ->
                    say("Files aren't loaded here. The globe opens this page in your own browser."));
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
            pages++;
            report();
        }

        @Override public void onPageFinished(WebView view, String url) { report(); }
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
            // Below the pointer, which is the last one.
            room.addView(view, room.getChildCount() - 1, new FrameLayout.LayoutParams(-1, -1));
            report();
        }

        @Override public void onHideCustomView() { endFilm(); }

        /** Without a picture of its own Android shows a gray triangle before every video. */
        @Override public Bitmap getDefaultVideoPoster() {
            return Bitmap.createBitmap(1, 1, Bitmap.Config.ARGB_8888);
        }
    }

    /** A round white hand-made arrow that shows on every page. */
    private static final class Pointer extends View {
        final int side;
        final float tip;
        private final Path arrow = new Path();
        private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);

        Pointer(Context context) {
            super(context);
            float unit = Math.max(1, context.getResources().getDisplayMetrics().heightPixels / 720f);
            side = Math.round(44 * unit);
            tip = 6 * unit;
            arrow.moveTo(tip, tip);
            arrow.lineTo(tip + 7 * unit, tip + 26 * unit);
            arrow.lineTo(tip + 13 * unit, tip + 15 * unit);
            arrow.lineTo(tip + 25 * unit, tip + 11 * unit);
            arrow.close();
            paint.setStrokeJoin(Paint.Join.ROUND);
            paint.setStrokeCap(Paint.Cap.ROUND);
            setPivotX(tip);
            setPivotY(tip);
            setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO);
        }

        void press() {
            animate().scaleX(0.8f).scaleY(0.8f).setDuration(60).withEndAction(() -> animate().scaleX(1).scaleY(1).setDuration(140));
        }

        @Override protected void onDraw(Canvas canvas) {
            paint.setStyle(Paint.Style.FILL_AND_STROKE);
            paint.setStrokeWidth(tip * 1.3f);
            paint.setColor(0xff1b2430);
            canvas.drawPath(arrow, paint);
            paint.setStrokeWidth(tip * 0.5f);
            paint.setColor(Color.WHITE);
            canvas.drawPath(arrow, paint);
        }
    }
}
