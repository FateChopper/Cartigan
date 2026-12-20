package dev.thor.home;

import android.graphics.Insets;
import android.os.Build;
import android.view.WindowInsets;
import android.widget.FrameLayout;

/** Local IME window only. A detached lower-screen deck leaves a one-pixel anchor. */
final class ImeInsets {
    private ImeInsets() {}

    static void install(FrameLayout frame) {
        if (Build.VERSION.SDK_INT < 30) return;
        frame.setOnApplyWindowInsetsListener((view, insets) -> {
            apply(frame, insets);
            return insets;
        });
        frame.addOnLayoutChangeListener((view, l, t, r, b, pl, pt, pr, pb) ->
                apply(frame, frame.getRootWindowInsets()));
    }

    private static void apply(FrameLayout frame, WindowInsets insets) {
        int left = 0, right = 0, bottom = 0;
        if (Build.VERSION.SDK_INT >= 30 && frame.getChildCount() > 0 && insets != null) {
            // Asking for Type.ime() would feed our own height back into the layout.
            Insets safe = insets.getInsets(WindowInsets.Type.navigationBars() |
                    WindowInsets.Type.displayCutout());
            left = safe.left;
            right = safe.right;
            bottom = safe.bottom;
        }
        if (frame.getPaddingBottom() != bottom || frame.getPaddingLeft() != left ||
                frame.getPaddingRight() != right) {
            frame.setPadding(left, 0, right, bottom);
        }
    }
}
