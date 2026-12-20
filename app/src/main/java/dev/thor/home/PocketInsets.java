package dev.thor.home;

import android.graphics.Insets;
import android.os.Build;
import android.view.View;
import android.view.Window;
import android.view.WindowInsets;

/** Keep artwork full bleed and tappable content clear of the active system bars. */
final class PocketInsets {
    private PocketInsets() {}

    static void protect(Window window, View body) {
        if (Build.VERSION.SDK_INT < 30) return;
        int left = body.getPaddingLeft(), top = body.getPaddingTop();
        int right = body.getPaddingRight(), bottom = body.getPaddingBottom();
        window.setDecorFitsSystemWindows(false);
        body.setOnApplyWindowInsetsListener((view, insets) -> {
            Insets safe = insets.getInsets(WindowInsets.Type.systemBars() |
                    WindowInsets.Type.displayCutout() | WindowInsets.Type.ime());
            // Use the original margins on every update, including keyboard dismissal.
            view.setPadding(left + safe.left, top + safe.top,
                    right + safe.right, bottom + safe.bottom);
            return insets;
        });
    }
}
