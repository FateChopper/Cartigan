package dev.thor.home;

import android.app.Activity;
import android.app.Dialog;
import android.content.DialogInterface;
import android.view.KeyEvent;
import android.view.View;
import android.view.WindowManager;
import android.widget.FrameLayout;
import java.util.Collections;
import java.util.Set;
import java.util.WeakHashMap;

/** The focused game shelf or one of its child windows owns volume on the main looper. */
final class ShelfRocker implements DialogInterface.OnKeyListener {
    // The dialog retains its listener. Tracking listeners weakly also covers a
    // focused child while its parent is visible, with no extra dismiss hooks.
    private static final Set<ShelfRocker> windows =
        Collections.newSetFromMap(new WeakHashMap<>());
    private final Activity owner;
    private final Dialog dialog;
    private VolumeMeter meter;

    private ShelfRocker(Activity owner, Dialog dialog) {
        this.owner = owner;
        this.dialog = dialog;
        dialog.setOnKeyListener(this);
        windows.add(this);
    }

    static void install(Activity owner, Dialog parent) {
        new ShelfRocker(owner, parent);
    }

    static boolean volumeKey(int code) {
        return code == KeyEvent.KEYCODE_VOLUME_UP || code == KeyEvent.KEYCODE_VOLUME_DOWN ||
            code == KeyEvent.KEYCODE_VOLUME_MUTE;
    }

    private static ShelfRocker focusedWindow() {
        for (ShelfRocker rocker : windows) {
            if (rocker.ownsFocus()) return rocker;
        }
        return null;
    }

    static boolean focused() { return focusedWindow() != null; }

    static boolean filteredVolume(KeyEvent event) {
        if (!volumeKey(event.getKeyCode())) return false;
        ShelfRocker rocker = focusedWindow();
        return rocker != null && rocker.adjustVolume(event);
    }

    private boolean ownsFocus() {
        return !owner.isFinishing() && !owner.isDestroyed() && dialog.isShowing() &&
            dialog.getWindow().getDecorView().hasWindowFocus();
    }

    static void prepareChild(Activity owner, Dialog parent, Dialog child) {
        int secure = WindowManager.LayoutParams.FLAG_SECURE;
        if ((parent.getWindow().getAttributes().flags & secure) != 0)
            child.getWindow().addFlags(secure);
        new ShelfRocker(owner, child);
    }

    @Override public boolean onKey(DialogInterface target, int code, KeyEvent event) {
        if (target != dialog) return false;
        if (!volumeKey(code)) {
            // ConsoleDialog normally supplies its own A/B listener.
            return dialog instanceof ConsoleDialog && ConsoleDialog.pad(target, code, event);
        }
        return ownsFocus() && adjustVolume(event);
    }

    private boolean adjustVolume(KeyEvent event) {
        if (meter == null) {
            // The child may create its content only when shown.
            View content = dialog.findViewById(android.R.id.content);
            if (!(content instanceof FrameLayout)) return false;
            meter = new VolumeMeter((FrameLayout)content);
            OutsideVolume.restoreMeter(owner, meter);
        }
        return meter.key(event);
    }
}
