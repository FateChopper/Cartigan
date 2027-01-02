package dev.thor.cartigan;

import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.util.Log;

/**
 * QA only. A broadcast shows one error card without touching the library:
 * adb shell am broadcast -a dev.thor.cartigan.qa.SHOW -n dev.thor.cartigan.qa/dev.thor.cartigan.QaTriggers --es case panic
 * case is no-emulator, missing-file or panic.
 */
public final class QaTriggers extends BroadcastReceiver {
    static final String ACTION = "dev.thor.cartigan.qa.SHOW";

    private static native void fail(String reason, double now);

    private static native void panic();

    @Override
    public void onReceive(Context context, Intent intent) {
        if (intent == null || !ACTION.equals(intent.getAction())) return;
        String which = intent.getStringExtra("case");
        if (which == null) which = "";
        Log.i("Cartigan", "QA trigger " + which);
        switch (which) {
            case "no-emulator" ->
                    fail("No emulator for SNES is installed. Pick one in Settings.", Native.now());
            case "missing-file" -> {
                // A path that is not on the card, checked the same way a launch checks its file.
                String fake = "content://com.android.externalstorage.documents/document/primary%3ACartiganQaMissing%2Fmissing.sfc";
                if (!new Folders(context).exists(fake)) {
                    fail("This game's file is missing. Check the card, or scan again in Settings.", Native.now());
                }
            }
            case "panic" -> panic();
            default -> Log.i("Cartigan", "QA trigger unknown");
        }
    }
}
