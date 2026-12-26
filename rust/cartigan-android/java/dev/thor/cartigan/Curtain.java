package dev.thor.cartigan;

import android.app.Activity;
import android.app.ActivityOptions;
import android.content.Intent;
import android.graphics.Color;
import android.os.Bundle;
import android.os.PowerManager;
import android.view.View;

/**
 * An empty black page on the lower screen. Cartigan's own window there is no page to Android, so a
 * game behind it would play on. This one lies between them, and the game pauses.
 */
public final class Curtain extends Activity {
    /** Something else was in front of it, and what that was has closed. */
    private boolean covered, bare;

    /** Covers a display. The buttons follow the newest page, so Home has to be asked for right after. */
    static void hang(Activity home, int display) {
        home.startActivity(new Intent(home, Curtain.class).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_NO_ANIMATION),
                ActivityOptions.makeBasic().setLaunchDisplayId(display).toBundle());
    }

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        View black = new View(this);
        black.setBackgroundColor(Color.BLACK);
        setContentView(black);
        // Android brought it back by itself, long after the game.
        if (state != null) finish();
    }

    @Override protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        bare = covered = false;
    }

    /** Nobody needs an empty page after a game that ended. Being asked for again can come a moment later. */
    @Override protected void onRestart() {
        super.onRestart();
        bare = covered;
        getWindow().getDecorView().postDelayed(() -> {
            if (bare) finish();
        }, 400);
    }

    @Override protected void onStop() {
        super.onStop();
        // A screen that turns off stops it too, but the game must stay paused after that.
        covered = getSystemService(PowerManager.class).isInteractive();
    }
}
