package dev.thor.home;

import android.app.Activity;
import android.app.Instrumentation;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageInfo;
import android.os.Build;
import android.os.Bundle;
import android.util.Log;

/** A separate test APK. No hooks, test certificates or fixtures enter the shipping app. */
public final class Check extends Instrumentation {
    private static final String TARGET = "dev.thor.cartiganpreview316";
    private static Check active;
    private String revision;

    @Override public void onCreate(Bundle arguments) {
        super.onCreate(arguments);
        revision = arguments.getString("revision", "");
        active = this;
        start();
    }

    private static Bundle output(String line) {
        Bundle result = new Bundle();
        result.putString(REPORT_KEY_STREAMRESULT, "\n" + line + "\n");
        return result;
    }

    public static void pass(String message) {
        active.sendStatus(0, output("PASS " + message));
    }

    @Override public void onStart() {
        try {
            Context app = getTargetContext();
            if (Build.VERSION.SDK_INT != 35 || !("ranchu".equals(Build.HARDWARE)
                    || "goldfish".equals(Build.HARDWARE)) || !TARGET.equals(app.getPackageName()))
                throw new AssertionError("Expected a disposable API 35 emulator");
            PackageInfo info = app.getPackageManager().getPackageInfo(TARGET, 0);
            boolean upgraded = "356".equals(revision);
            if (!(upgraded || "355".equals(revision)) || info.getLongVersionCode() != (upgraded ? 377 : 376)
                    || !(upgraded ? "0.0.5-alpha" : "0.0.4-alpha").equals(info.versionName))
                throw new AssertionError("Unexpected installed version");
            if (!app.getSharedPreferences("cartigan.updates", 0).edit().putBoolean("daily", false).commit())
                throw new AssertionError("Could not disable daily checks");
            Activity home = startActivitySync(new Intent(Intent.ACTION_MAIN)
                    .setClassName(TARGET, "dev.thor.home.MainActivity")
                    .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_CLEAR_TASK));
            LauncherProbe.run(this, home, upgraded);
            VolumeProbe.run(this, home);
            if (upgraded) {
                ManualProbe.run(this, home);
                pass("PDF pixels, zoom, pan, swipe, bookmark and removal");
            }
            finish(Activity.RESULT_OK, output("CARTIGAN_VM_OK R" + revision));
        } catch (Throwable error) {
            finish(Activity.RESULT_CANCELED, output("FAIL R" + revision + " " + Log.getStackTraceString(error)));
        }
    }
}
