package dev.thor.home;

import android.app.Activity;
import android.app.Instrumentation;
import android.media.AudioManager;
import android.os.Build;
import android.os.Looper;
import android.os.SystemClock;
import android.view.KeyEvent;

import static android.media.AudioManager.STREAM_MUSIC;

/** Exercise the launcher's own hold timer. No firmware or Android key repeats are injected. */
public final class VolumeProbe {
    private VolumeProbe() {}

    public static void run(Instrumentation runner, Activity activity) throws Exception {
        if (Looper.myLooper() == Looper.getMainLooper())
            throw new IllegalStateException("Run the volume probe on the instrumentation worker");
        if (!"ranchu".equals(Build.HARDWARE) && !"goldfish".equals(Build.HARDWARE))
            throw new AssertionError("Volume probe requires an isolated Android emulator");

        AudioManager audio = activity.getSystemService(AudioManager.class);
        int original = audio.getStreamVolume(STREAM_MUSIC);
        int low = audio.getStreamMinVolume(STREAM_MUSIC);
        int high = audio.getStreamMaxVolume(STREAM_MUSIC);
        int start = low + Math.max(1, (high - low) / 5);
        if (audio.isVolumeFixed() || high - start < 3)
            throw new AssertionError("Need an adjustable media stream with room to repeat");

        int released;
        try {
            setVolume(audio, start);
            long downTime = SystemClock.uptimeMillis();
            boolean up;
            try {
                if (!dispatch(runner, activity, downTime, KeyEvent.ACTION_DOWN))
                    throw new AssertionError("Focused launcher did not handle Volume Up");
                SystemClock.sleep(950);
            } finally {
                up = dispatch(runner, activity, downTime, KeyEvent.ACTION_UP);
            }
            released = audio.getStreamVolume(STREAM_MUSIC);
            if (!up || released < start + 2 || released == high)
                throw new AssertionError("Hold must advance twice and leave headroom: " + start + " → " + released);
            SystemClock.sleep(600);
            int settled = audio.getStreamVolume(STREAM_MUSIC);
            if (settled != released)
                throw new AssertionError("Media volume changed after release: " + released + " → " + settled);
        } finally {
            setVolume(audio, original);
        }
        Check.pass("Activity Volume Up held 950 ms, " + start + " → " + released
                + ", stable after release, original level restored");
    }

    private static boolean dispatch(Instrumentation runner, Activity activity, long start, int action) {
        boolean[] handled = new boolean[1];
        runner.runOnMainSync(() -> {
            if (action == KeyEvent.ACTION_UP || activity.hasWindowFocus())
                handled[0] = activity.dispatchKeyEvent(new KeyEvent(start, SystemClock.uptimeMillis(),
                        action, KeyEvent.KEYCODE_VOLUME_UP, 0));
        });
        return handled[0];
    }

    private static void setVolume(AudioManager audio, int level) {
        audio.setStreamVolume(STREAM_MUSIC, level, 0);
        long deadline = SystemClock.uptimeMillis() + 1500;
        while (audio.getStreamVolume(STREAM_MUSIC) != level) {
            if (SystemClock.uptimeMillis() >= deadline)
                throw new AssertionError("Media volume did not reach " + level);
            SystemClock.sleep(25);
        }
    }
}
