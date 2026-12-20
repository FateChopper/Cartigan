package dev.thor.home;

import android.app.Activity;
import android.os.Bundle;
import android.view.WindowManager;
import android.widget.Toast;

/** A launcher shortcut into the same saved game shelf used by Native Home.
 * The caller cannot supply a game, a path, a player or a command.
 */
public final class GamesActivity extends Activity {
    private RescueLibrary shelf;

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
    }

    @Override protected void onResume() {
        super.onResume();
        DisplayPace.prefer(getWindow());
        if (shelf != null || isFinishing() || isDestroyed()) return;
        try {
            RescueLibrary opened = new RescueLibrary(this);
            shelf = opened;
            opened.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
            opened.setOnDismissListener(dialog -> {
                if (shelf == opened) {
                    shelf = null;
                    if (!isFinishing()) finish();
                }
            });
            opened.show();
        } catch (RuntimeException unavailable) {
            closeShelf();
            Toast.makeText(this, "Open Cartigan to check your game library.", Toast.LENGTH_SHORT).show();
            finish();
        }
    }

    private void closeShelf() {
        RescueLibrary current = shelf;
        shelf = null;
        if (current != null) current.dismiss();
    }

    @Override protected void onPause() {
        // A late SD-card lookup must never start a player over another app.
        closeShelf();
        if (!isFinishing()) finish();
        super.onPause();
    }
}
