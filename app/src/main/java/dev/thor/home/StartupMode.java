package dev.thor.home;

import android.app.Activity;
import android.os.Bundle;
import android.view.WindowManager;
import android.widget.FrameLayout;
import android.widget.Toast;

/** Change the next cold start even when the full library cannot finish opening.
 * Only an explicit selection can change the option. Ignore all caller payloads.
 */
public final class StartupMode extends Activity {
    private ConsoleDialog choice;
    private boolean active;

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        FrameLayout backdrop = new FrameLayout(this);
        backdrop.setBackground(PocketStyle.background());
        setContentView(backdrop);
    }

    private long currentBuild() {
        try {
            return getPackageManager().getPackageInfo(getPackageName(), 0).getLongVersionCode();
        } catch (android.content.pm.PackageManager.NameNotFoundException | RuntimeException unavailable) {
            return 0;
        }
    }

    @Override protected void onResume() {
        super.onResume();
        DisplayPace.prefer(getWindow());
        if (active || isFinishing() || isDestroyed()) return;
        active = true;
        try {
            // The independent installation setting is shared with Display report.
            // Do not read a profile or update the failed-launch marker here.
            StartupRecord record = new StartupRecord(
                    getSharedPreferences("cartigan.startup", MODE_PRIVATE), currentBuild());
            boolean nativeHome = record.nativeHome();
            String current = nativeHome ? "Native Home" : "Full library";
            String next = nativeHome ? "Full library" : "Native Home";
            choice = new ConsoleDialog.Builder(this)
                .setTitle("Startup mode")
                .setMessage("Current choice · " + current +
                    "\n\nNative Home opens games, apps and controls without WebView. " +
                    (record.needsRetry()
                        ? "Full library starts in recovery. Choose Retry Cartigan to try again."
                        : "Full library includes folders, artwork and both screens.") +
                    "\n\nChanges take effect after you close and reopen Cartigan.")
                .setNegativeButton("Cancel", null)
                .setNeutralButton("Use " + next, (dialog, which) -> {
                    if (!active || choice != dialog || isFinishing() || isDestroyed()) return;
                    active = false;
                    if (record.nativeHome() == nativeHome) record.nativeHome(!nativeHome);
                    Toast.makeText(this, record.nextStart(record.nativeHome()), Toast.LENGTH_SHORT).show();
                }).create();
            choice.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
            choice.setOnDismissListener(dialog -> {
                if (choice == dialog && !isFinishing()) finish();
            });
            choice.show();
            choice.focusCancel();
        } catch (RuntimeException unavailable) {
            Toast.makeText(this, "Startup options unavailable.", Toast.LENGTH_SHORT).show();
            finish();
        }
    }

    @Override protected void onPause() {
        active = false;
        ConsoleDialog old = choice;
        choice = null;
        if (old != null) old.dismiss();
        if (!isFinishing()) finish();
        super.onPause();
    }
}
