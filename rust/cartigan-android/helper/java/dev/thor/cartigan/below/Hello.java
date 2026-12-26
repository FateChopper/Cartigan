package dev.thor.cartigan.below;

import android.app.Activity;
import android.os.Bundle;

/**
 * Shows nothing. Android asks the player about an app this old before any part of it runs, and only
 * asks nicely when a page of it is opened.
 */
public final class Hello extends Activity {
    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        setResult(RESULT_OK);
        finish();
    }
}
