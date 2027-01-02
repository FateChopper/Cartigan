package dev.thor.cartigan;

import android.app.Activity;
import android.graphics.Rect;
import androidx.core.util.Consumer;
import androidx.window.java.layout.WindowInfoTrackerCallbackAdapter;
import androidx.window.layout.DisplayFeature;
import androidx.window.layout.FoldingFeature;
import androidx.window.layout.WindowInfoTracker;
import androidx.window.layout.WindowLayoutInfo;

/**
 * Listens for Jetpack WindowManager folding features on single-display devices and forwards hinge
 * geometry in surface pixel coordinates to Rust. Never started on two-display handhelds like the Thor.
 */
final class FoldPosture {
    private WindowInfoTrackerCallbackAdapter tracker;
    private Consumer<WindowLayoutInfo> listener;
    private ScreenView surface;
    private Runnable onChange;
    private FoldingFeature lastFeature;

    void start(Activity activity, ScreenView surface, Runnable onChange) {
        if (this.surface == surface && tracker != null) return;
        stop();
        this.surface = surface;
        this.onChange = onChange;
        tracker = new WindowInfoTrackerCallbackAdapter(WindowInfoTracker.getOrCreate(activity));
        listener = this::take;
        tracker.addWindowLayoutInfoListener(activity, activity.getMainExecutor(), listener);
    }

    void stop() {
        if (tracker != null && listener != null) {
            tracker.removeWindowLayoutInfoListener(listener);
        }
        tracker = null;
        listener = null;
        surface = null;
        onChange = null;
        if (lastFeature != null) {
            lastFeature = null;
            Native.hinge(false, false, false, false, false, 0, 0, 0, 0);
        }
    }

    /** Re-converts the last hinge bounds after the surface shifts in the window (cutout/bars). */
    void relocate() {
        if (surface != null && lastFeature != null) forward(lastFeature);
    }

    private void take(WindowLayoutInfo info) {
        FoldingFeature found = null;
        for (DisplayFeature feature : info.getDisplayFeatures()) {
            if (feature instanceof FoldingFeature folding) {
                found = folding;
                break;
            }
        }
        lastFeature = found;
        forward(found);
    }

    private void forward(FoldingFeature feature) {
        if (feature == null || surface == null) {
            Native.hinge(false, false, false, false, false, 0, 0, 0, 0);
        } else {
            Rect bounds = feature.getBounds();
            int[] loc = new int[2];
            surface.getLocationInWindow(loc);
            boolean vertical = feature.getOrientation() == FoldingFeature.Orientation.VERTICAL;
            boolean halfOpened = feature.getState() == FoldingFeature.State.HALF_OPENED;
            boolean separating = feature.isSeparating();
            boolean occluding = feature.getOcclusionType() == FoldingFeature.OcclusionType.FULL;
            Native.hinge(true, vertical, halfOpened, separating, occluding,
                    bounds.left - loc[0], bounds.top - loc[1], bounds.width(), bounds.height());
        }
        if (onChange != null) onChange.run();
    }
}
