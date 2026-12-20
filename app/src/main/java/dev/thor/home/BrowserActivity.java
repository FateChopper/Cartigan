package dev.thor.home;

import android.app.Activity;
import android.app.Presentation;
import android.graphics.Color;
import android.graphics.drawable.GradientDrawable;
import android.hardware.display.DisplayManager;
import android.os.Bundle;
import android.os.SystemClock;
import android.text.InputFilter;
import android.text.InputType;
import android.text.TextUtils;
import android.view.Display;
import android.view.Gravity;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.View;
import android.view.Window;
import android.view.WindowManager;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;
import android.view.inputmethod.InputMethodManager;
import android.webkit.CookieManager;
import android.webkit.PermissionRequest;
import android.webkit.RenderProcessGoneDetail;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.Button;
import android.widget.EditText;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.TextView;
import android.widget.Toast;

import static android.view.ViewGroup.LayoutParams.MATCH_PARENT;
import static android.view.ViewGroup.LayoutParams.WRAP_CONTENT;

/** An isolated browser. The lower deck can only drive views owned by this activity. */
public final class BrowserActivity extends Activity
        implements DisplayManager.DisplayListener, BrowserDeck.Target {
    private static boolean initialized;
    private WebView web;
    private EditText address;
    private Button origin, submit;
    private View pointer, welcome;
    private Presentation panel;
    private BrowserDeck deck;
    private boolean resumed;
    private float x = -1, y = -1;

    static Display findLower(Activity host) {
        try {
            Display top = host.getWindow().getDecorView().getDisplay();
            return top == null ? null : CartiganIme.trustedLowerPanel(host, top);
        } catch (RuntimeException disconnected) {
            return null;
        }
    }

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        // A suffix belongs to a process, not to an activity instance. Never
        // reuse Home's WebView data if a provider cannot create this profile.
        try {
            if (!initialized) {
                WebView.setDataDirectorySuffix("cartigan-browser");
                initialized = true;
            }
            web = new WebView(this);
        } catch (RuntimeException unavailable) {
            notice("Android WebView is unavailable.");
            finish();
            return;
        }
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
        DisplayPace.prefer(getWindow());
        DisplayPace.bind(web);
        configureBrowser();
        buildWindow();
    }

    private void configureBrowser() {
        WebSettings settings = web.getSettings();
        settings.setAllowContentAccess(false);
        settings.setAllowFileAccess(false);
        settings.setMixedContentMode(WebSettings.MIXED_CONTENT_NEVER_ALLOW);
        settings.setGeolocationEnabled(false);
        settings.setJavaScriptCanOpenWindowsAutomatically(false);
        settings.setSupportMultipleWindows(true);
        settings.setJavaScriptEnabled(true);
        settings.setBuiltInZoomControls(true);
        settings.setDisplayZoomControls(false);
        settings.setSafeBrowsingEnabled(true);
        CookieManager.getInstance().setAcceptThirdPartyCookies(web, false);
        web.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS);
        web.setSaveEnabled(false);
        web.setWebViewClient(new WebViewClient() {
            @Override public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
                if (BrowserAddress.origin(request.getUrl().toString()) != null) return false;
                if (request.isForMainFrame()) notice("Only HTTPS websites can open here.");
                return true;
            }
            @Override public WebResourceResponse shouldInterceptRequest(WebView view, WebResourceRequest request) {
                if (BrowserAddress.origin(request.getUrl().toString()) != null) return null;
                return new WebResourceResponse("text/plain", "UTF-8", 403, "Blocked", null, null);
            }
            @Override public void onPageStarted(WebView view, String url, android.graphics.Bitmap favicon) {
                if (BrowserAddress.origin(url) == null) {
                    view.stopLoading();
                    notice("Blocked an unsupported address.");
                    return;
                }
                origin.setText("Opening…");
            }
            @Override public void onPageCommitVisible(WebView view, String url) {
                showOrigin(url);
            }
            @Override public void onPageFinished(WebView view, String url) {
                if (url != null && url.equals(view.getUrl())) showOrigin(url);
            }
            @Override public boolean onRenderProcessGone(WebView view, RenderProcessGoneDetail detail) {
                releasePage();
                notice("Browser closed. Open it again from Cartigan.");
                finish();
                return true;
            }
        });
        web.setWebChromeClient(new WebChromeClient() {
            @Override public void onPermissionRequest(PermissionRequest request) { request.deny(); }
            @Override public boolean onShowFileChooser(WebView view,
                    android.webkit.ValueCallback<android.net.Uri[]> files, FileChooserParams params) {
                files.onReceiveValue(null);
                return true;
            }
        });
        web.setDownloadListener((url, agent, disposition, type, length) ->
                notice("Use your Android browser to download files."));
    }

    private void showOrigin(String url) {
        String site = BrowserAddress.origin(url);
        origin.setText(site == null ? "Address" : site);
    }

    private int dp(int n) { return Math.round(n * getResources().getDisplayMetrics().density); }

    private Button button(String label, Runnable action) {
        Button b = new Button(this);
        b.setText(label);
        b.setAllCaps(false);
        b.setTypeface(NativeType.round(this));
        b.setTextColor(PocketStyle.INK);
        b.setTextSize(14);
        b.setBackground(PocketStyle.button(this));
        b.setPadding(dp(10), 0, dp(10), 0);
        b.setMinWidth(dp(42));
        b.setMinimumWidth(dp(42));
        b.setOnClickListener(v -> action.run());
        return b;
    }

    private void buildWindow() {
        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setBackground(PocketStyle.background());
        LinearLayout bar = new LinearLayout(this);
        bar.setPadding(dp(6), dp(5), dp(6), dp(5));
        root.addView(bar, MATCH_PARENT, dp(54));
        bar.addView(button("Home", this::finish), WRAP_CONTENT, MATCH_PARENT);
        Button previous = button("‹", this::back);
        previous.setTextSize(23);
        previous.setContentDescription("Back");
        bar.addView(previous, WRAP_CONTENT, MATCH_PARENT);
        FrameLayout field = new FrameLayout(this);
        LinearLayout.LayoutParams fill = new LinearLayout.LayoutParams(0, MATCH_PARENT, 1);
        fill.setMargins(dp(6), 0, dp(6), 0);
        bar.addView(field, fill);
        origin = button("Address", this::location);
        origin.setSingleLine();
        origin.setEllipsize(TextUtils.TruncateAt.MIDDLE);
        origin.setTextDirection(View.TEXT_DIRECTION_LTR);
        field.addView(origin, MATCH_PARENT, MATCH_PARENT);
        address = new EditText(this);
        address.setTypeface(NativeType.round(this));
        address.setTextSize(15);
        address.setTextColor(PocketStyle.INK);
        address.setHintTextColor(PocketStyle.MUTED);
        address.setHint("Search or enter a website");
        address.setBackground(PocketStyle.tile(this));
        address.setPadding(dp(12), 0, dp(12), 0);
        address.setSingleLine();
        address.setSaveEnabled(false);
        address.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO);
        address.setFilters(new InputFilter[]{new InputFilter.LengthFilter(4096)});
        address.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_URI |
                InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS);
        address.setImeOptions(EditorInfo.IME_ACTION_GO | EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING);
        address.setOnEditorActionListener((v, action, e) -> {
            if (e == null || e.getAction() == KeyEvent.ACTION_DOWN) navigate();
            return true;
        });
        address.setOnClickListener(v -> { if (deck != null) deck.showKeyboard(); });
        field.addView(address, MATCH_PARENT, MATCH_PARENT);
        origin.setVisibility(View.GONE);
        submit = button("Go", () -> {
            if (editing()) navigate(); else if (web != null) web.reload();
        });
        bar.addView(submit, WRAP_CONTENT, MATCH_PARENT);

        FrameLayout stage = new FrameLayout(this);
        root.addView(stage, new LinearLayout.LayoutParams(MATCH_PARENT, 0, 1));
        stage.addView(web, MATCH_PARENT, MATCH_PARENT);
        web.setVisibility(View.INVISIBLE);
        LinearLayout intro = new LinearLayout(this);
        intro.setOrientation(LinearLayout.VERTICAL);
        intro.setGravity(Gravity.CENTER);
        intro.setPadding(dp(12), 0, dp(12), 0);
        title(intro, "Cartigan Browser", 25, PocketStyle.INK);
        title(intro, "Move and tap below to browse above.", 15, PocketStyle.MUTED);
        title(intro, "HTTPS sites  ·  Search with DuckDuckGo", 13, PocketStyle.MUTED);
        welcome = intro;
        stage.addView(welcome, MATCH_PARENT, MATCH_PARENT);
        pointer = new View(this);
        GradientDrawable dot = new GradientDrawable();
        dot.setShape(GradientDrawable.OVAL);
        dot.setColor(PocketStyle.ACCENT);
        dot.setStroke(dp(2), Color.WHITE);
        pointer.setBackground(dot);
        pointer.setElevation(dp(4));
        pointer.setVisibility(View.GONE);
        pointer.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
        stage.addView(pointer, dp(15), dp(15));
        stage.addOnLayoutChangeListener((v,l,t,r,b,ol,ot,or,ob) -> {
            if (x < 0) { x = (r-l)/2f; y = (b-t)/2f; }
            position();
        });
        setContentView(root);
        address.requestFocus();
    }

    private void title(LinearLayout host, String text, int size, int color) {
        TextView line = new TextView(this);
        line.setTypeface(NativeType.round(this));
        line.setGravity(Gravity.CENTER);
        line.setTextColor(color);
        line.setTextSize(size);
        line.setText(text);
        host.addView(line, MATCH_PARENT, WRAP_CONTENT);
    }

    private void notice(String text) { Toast.makeText(this, text, Toast.LENGTH_SHORT).show(); }
    private boolean editing() { return address.getVisibility() == View.VISIBLE; }

    @Override public void location() {
        if (!resumed || web == null) return;
        if (!editing()) {
            address.setText(web.getUrl());
            origin.setVisibility(View.GONE);
            address.setVisibility(View.VISIBLE);
        }
        submit.setText("Go");
        address.requestFocus();
        address.selectAll();
        if (deck != null) deck.showKeyboard();
        else getSystemService(InputMethodManager.class).showSoftInput(address, 0);
    }

    private void navigate() {
        String target = BrowserAddress.destination(address.getText().toString());
        if (target == null) {
            notice("Enter an HTTPS address or search words.");
            return;
        }
        welcome.setVisibility(View.GONE);
        web.setVisibility(View.VISIBLE);
        origin.setText("Opening…");
        leaveAddress();
        web.loadUrl(target);
    }

    private void leaveAddress() {
        if (!editing()) return;
        address.setVisibility(View.GONE);
        address.setText("");
        origin.setVisibility(View.VISIBLE);
        submit.setText("Reload");
        getSystemService(InputMethodManager.class).hideSoftInputFromWindow(address.getWindowToken(), 0);
        web.requestFocus();
        if (deck != null) deck.showPad();
    }

    @Override public void back() {
        if (web == null || !web.isShown()) { finish(); return; }
        if (editing()) leaveAddress();
        else if (web.canGoBack()) web.goBack();
        else finish();
    }

    @Override public void onBackPressed() { back(); }

    @Override public boolean dispatchKeyEvent(KeyEvent event) {
        if (deck != null && deck.handleKey(event)) return true;
        if (event.getKeyCode() == KeyEvent.KEYCODE_BUTTON_B) {
            if (event.getAction() == KeyEvent.ACTION_UP && !event.isCanceled()) back();
            return true;
        }
        return super.dispatchKeyEvent(event);
    }

    private void position() {
        if (web == null || web.getWidth() == 0 || web.getHeight() == 0) return;
        x = Math.max(0, Math.min(web.getWidth()-1, x));
        y = Math.max(0, Math.min(web.getHeight()-1, y));
        pointer.setTranslationX(x - pointer.getWidth()/2f);
        pointer.setTranslationY(y - pointer.getHeight()/2f);
    }

    @Override public void move(float dx, float dy) {
        if (deck == null || web == null || !web.isShown()) return;
        x += dx;
        y += dy;
        position();
        pointer.setVisibility(View.VISIBLE);
    }

    @Override public void tap() {
        if (deck == null || web == null) return;
        if (!web.isShown()) { location(); return; }
        leaveAddress();
        web.requestFocus();
        position();
        pointer.setVisibility(View.VISIBLE);
        long now = SystemClock.uptimeMillis();
        for (int action = MotionEvent.ACTION_DOWN; action <= MotionEvent.ACTION_UP; action++) {
            MotionEvent touch = MotionEvent.obtain(now, SystemClock.uptimeMillis(), action, x, y, 0);
            touch.setSource(android.view.InputDevice.SOURCE_TOUCHSCREEN);
            try { web.dispatchTouchEvent(touch); }
            finally { touch.recycle(); }
        }
    }

    @Override public void scroll(float dy) {
        if (deck != null && web != null && web.isShown()) web.scrollBy(0, Math.round(dy));
    }

    @Override public void key(String token) {
        if (deck == null || web == null || !hasWindowFocus()) return;
        if (editing()) {
            if (!address.hasFocus()) return;
            if ("@enter".equals(token)) { navigate(); return; }
            if (token.codePointCount(0, token.length()) == 1) {
                int a = address.getSelectionStart(), b = address.getSelectionEnd();
                if (a >= 0 && b >= 0) address.getText().replace(Math.min(a, b), Math.max(a, b), token);
                return;
            }
            int code = "@delete".equals(token) ? KeyEvent.KEYCODE_DEL :
                    "@left".equals(token) ? KeyEvent.KEYCODE_DPAD_LEFT : KeyEvent.KEYCODE_DPAD_RIGHT;
            address.dispatchKeyEvent(new KeyEvent(KeyEvent.ACTION_DOWN, code));
            address.dispatchKeyEvent(new KeyEvent(KeyEvent.ACTION_UP, code));
            return;
        }
        if (!web.hasFocus()) return;
        EditorInfo info = new EditorInfo();
        InputConnection input = web.onCreateInputConnection(info);
        if (input == null) {
            notice("Tap a text field or choose Address.");
            return;
        }
        switch (token) {
            case "@enter":
                int action = info.imeOptions & EditorInfo.IME_MASK_ACTION;
                if (action > EditorInfo.IME_ACTION_NONE &&
                        (info.imeOptions & EditorInfo.IME_FLAG_NO_ENTER_ACTION) == 0 &&
                        input.performEditorAction(action)) return;
                sendKey(input, KeyEvent.KEYCODE_ENTER);
                break;
            case "@left": sendKey(input, KeyEvent.KEYCODE_DPAD_LEFT); break;
            case "@right": sendKey(input, KeyEvent.KEYCODE_DPAD_RIGHT); break;
            case "@delete": sendKey(input, KeyEvent.KEYCODE_DEL); break;
            default:
                if (token.codePointCount(0, token.length()) == 1) input.commitText(token, 1);
        }
    }

    private static void sendKey(InputConnection input, int code) {
        input.sendKeyEvent(new KeyEvent(KeyEvent.ACTION_DOWN, code));
        input.sendKeyEvent(new KeyEvent(KeyEvent.ACTION_UP, code));
    }

    private void syncPanel() {
        if (!resumed || web == null) return;
        Display lower = findLower(this);
        if (lower == null) { dismissPanel(); return; }
        if (panel != null && panel.isShowing() && panel.getDisplay().getDisplayId() == lower.getDisplayId()) {
            DisplayPace.prefer(panel.getWindow(), lower);
            return;
        }
        dismissPanel();
        try {
            Presentation next = new Presentation(this, lower);
            Window window = next.getWindow();
            window.addFlags(WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE |
                    WindowManager.LayoutParams.FLAG_SECURE);
            DisplayPace.prefer(window, lower);
            BrowserDeck controls = new BrowserDeck(next.getContext(), this);
            next.setContentView(controls);
            next.setCancelable(false);
            next.setOnDismissListener(dialog -> { if (panel == dialog) dismissPanel(); });
            panel = next;
            deck = controls;
            next.show();
            getWindow().addFlags(WindowManager.LayoutParams.FLAG_ALT_FOCUSABLE_IM);
            address.setShowSoftInputOnFocus(false);
            if (editing()) controls.showKeyboard();
        } catch (RuntimeException disconnected) {
            dismissPanel();
        }
    }

    private void dismissPanel() {
        Presentation previous = panel;
        panel = null;
        deck = null;
        if (previous != null) {
            previous.dismiss();
            getWindow().clearFlags(WindowManager.LayoutParams.FLAG_ALT_FOCUSABLE_IM);
            address.setShowSoftInputOnFocus(true);
            pointer.setVisibility(View.GONE);
        }
    }

    @Override protected void onResume() {
        super.onResume();
        if (web == null) return;
        resumed = true;
        web.onResume();
        getSystemService(DisplayManager.class).registerDisplayListener(this, null);
        syncPanel();
    }

    @Override public void onWindowFocusChanged(boolean focus) {
        super.onWindowFocusChanged(focus);
        if (focus) syncPanel();
    }

    @Override public void onDisplayAdded(int id) { syncPanel(); }
    @Override public void onDisplayRemoved(int id) { syncPanel(); }
    @Override public void onDisplayChanged(int id) {
        if (resumed && web != null) {
            DisplayPace.prefer(getWindow());
            DisplayPace.refresh(web);
            syncPanel();
        }
    }

    @Override protected void onPause() {
        resumed = false;
        getSystemService(DisplayManager.class).unregisterDisplayListener(this);
        dismissPanel();
        if (web != null) web.onPause();
        super.onPause();
    }

    private void releasePage() {
        if (web == null) return;
        dismissPanel();
        ((FrameLayout)web.getParent()).removeView(web);
        web.destroy();
        web = null;
    }

    @Override protected void onDestroy() {
        releasePage();
        super.onDestroy();
    }
}
