package dev.thor.home;

import android.content.Context;
import android.os.Build;
import android.os.PowerManager;
import android.view.Display;
import android.view.View;
import android.view.Window;
import android.view.WindowManager;
import java.util.Locale;

/** Local window and animation hints. Never switch resolution or change OS settings. */
final class DisplayPace {
    private DisplayPace() {}

    static float target(Display display) {
        try {
            if (display == null || !display.isValid()) return 0;
            Display.Mode active = display.getMode();
            float best = 0;
            for (Display.Mode mode : display.getSupportedModes()) {
                if (mode.getPhysicalWidth() != active.getPhysicalWidth()
                        || mode.getPhysicalHeight() != active.getPhysicalHeight()) continue;
                float rate = mode.getRefreshRate();
                if (rate > best && rate <= 120.5f) best = rate;
            }
            return best;
        } catch (RuntimeException disconnected) {
            return 0;
        }
    }

    private static float requested(Context context, Display display) {
        try {
            if (display == null || display.getState() != Display.STATE_ON) return 0;
            PowerManager power = context.getSystemService(PowerManager.class);
            return power != null && power.isPowerSaveMode() ? 0 : target(display);
        } catch (RuntimeException disconnected) {
            return 0;
        }
    }

    static void prefer(Window window) {
        if (window == null) return;
        Display display;
        try {
            display = window.getWindowManager().getDefaultDisplay();
        } catch (RuntimeException detached) {
            display = null;
        }
        prefer(window, display);
    }

    // A Presentation can have a different panel from the activity's default display.
    static void prefer(Window window, Display display) {
        if (window == null) return;
        try {
            float rate = requested(window.getContext(), display);
            WindowManager.LayoutParams attrs = window.getAttributes();
            if (attrs.preferredRefreshRate == rate) return;
            attrs.preferredRefreshRate = rate;
            window.setAttributes(attrs);
        } catch (RuntimeException detached) {
            // A hinge or external display can disconnect during window creation.
        }
    }

    // A WebView keeps its original Context when moved between panels. Follow its
    // actual attachment, with one shared listener that holds no view references.
    private static final View.OnAttachStateChangeListener ATTACH = new View.OnAttachStateChangeListener() {
        @Override public void onViewAttachedToWindow(View view) { refresh(view); }
        @Override public void onViewDetachedFromWindow(View view) { requestViewRate(view, 0); }
    };

    static void bind(View view) {
        if (view == null || Build.VERSION.SDK_INT < 35) return;
        view.removeOnAttachStateChangeListener(ATTACH);
        view.addOnAttachStateChangeListener(ATTACH);
        refresh(view);
    }

    static void refresh(View view) {
        if (view == null || Build.VERSION.SDK_INT < 35 || !view.isAttachedToWindow()) return;
        float rate;
        try {
            rate = requested(view.getContext(), view.getDisplay());
        } catch (RuntimeException detached) {
            rate = 0;
        }
        requestViewRate(view, rate);
    }

    private static void requestViewRate(View view, float rate) {
        // The platform default is NaN. Float.compare also suppresses repeat resets.
        float hint = rate > 0 ? rate : View.REQUESTED_FRAME_RATE_CATEGORY_DEFAULT;
        try {
            if (Float.compare(view.getRequestedFrameRate(), hint) != 0)
                view.setRequestedFrameRate(hint);
        } catch (RuntimeException detached) {
            // The rendering surface can disappear during a panel transfer.
        }
    }

    static String describe(String label, Display d) {
        try {
            if (d == null || !d.isValid()) return "";
            return String.format(Locale.US, "\n%s  %.1f Hz  ·  supported target %.1f Hz",
                    label, d.getRefreshRate(), target(d));
        } catch (RuntimeException disconnected) {
            return "";
        }
    }
}
