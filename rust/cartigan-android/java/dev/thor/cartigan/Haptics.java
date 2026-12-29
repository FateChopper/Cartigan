package dev.thor.cartigan;

import android.content.Context;
import android.media.AudioAttributes;
import android.os.Build;
import android.os.Handler;
import android.os.HandlerThread;
import android.os.SystemClock;
import android.os.VibrationEffect;
import android.os.Vibrator;
import java.util.Locale;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * Plays the vibrations that Rust composes, see `haptics.rs`. The beats that the maker of the device
 * tuned for its motor come first, then Android's ready-made clicks. The set of before goes on to a
 * waveform, then to plain on and off. On a thread of its own, so a slow motor never holds up a
 * picture.
 */
final class Haptics {
    /** Rust's kinds of beats: tick, low, click, thud, and the hardest click. */
    static final int TICK = 0, LOW = 1, CLICK = 2, THUD = 3, HIT = 4;
    /** The sets that can be compared, see `Tact` in `prefs.rs`. */
    static final int CRISP = 0, BEFORE = 2;
    private static final int[] PREDEFINED = {
        VibrationEffect.EFFECT_TICK, VibrationEffect.EFFECT_TICK, VibrationEffect.EFFECT_CLICK, VibrationEffect.EFFECT_HEAVY_CLICK
    };
    /** Android's ready-made clicks, from light to hard. */
    private static final int[] READY = {VibrationEffect.EFFECT_TICK, VibrationEffect.EFFECT_CLICK, VibrationEffect.EFFECT_HEAVY_CLICK};
    /** Milliseconds after the strongest beat in which nothing weaker is felt. Closer beats only buzz. */
    private static final int APART = 45;
    /** Marks the beats that still wait for their time. */
    private static final Object NEXT = new Object();
    /** Milliseconds in which the last beat still counts as going on. */
    private static final int TAIL = 20;
    /** Counts as a game, like the sounds, so Cartigan's own setting decides and not the one for touches. */
    private static final AudioAttributes GAME = new AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_GAME)
            .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION).build();

    private final Vibrator motor;
    private final Handler thread;
    /** Android's primitive for each kind and how long it takes, or null without them. */
    private int[] primitives;
    private int[] lengths;
    private boolean graded;
    /** Whether a tick is really short here. Otherwise it is left out, because none is better than a buzz. */
    private boolean fine;
    private long until;
    private double strongest;

    Haptics(Context context) {
        motor = context.getSystemService(Vibrator.class);
        HandlerThread worker = new HandlerThread("haptics", android.os.Process.THREAD_PRIORITY_URGENT_DISPLAY);
        worker.start();
        thread = new Handler(worker.getLooper());
        thread.post(() -> {
            if (motor == null) return;
            graded = motor.hasAmplitudeControl();
            primitives = primitives(motor);
            fine = graded || Build.VERSION.SDK_INT >= 30
                    && motor.areEffectsSupported(VibrationEffect.EFFECT_TICK)[0] == Vibrator.VIBRATION_EFFECT_SUPPORT_YES;
            if (primitives == null) return;
            lengths = Build.VERSION.SDK_INT >= 31 ? motor.getPrimitiveDurations(primitives) : new int[] {10, 15, 15, 40, 15};
        });
    }

    void play(JSONObject effect) {
        thread.post(() -> {
            if (motor == null || !motor.hasVibrator()) return;
            try {
                start(effect);
            } catch (JSONException impossible) {
                throw new IllegalStateException(impossible);
            } catch (RuntimeException refused) {
                // A driver may turn down what it says it can do. It isn't asked for that again.
                primitives = null;
                until = 0;
            }
        });
    }

    /** One beat of a key that types into another app. `strength` is 0 for light, 1 for medium and 2 for strong. */
    void key(int kind, float force, int touch, int strength) {
        try {
            JSONArray beat = new JSONArray().put(0).put(kind).put(force * new float[] {0.5f, 0.7f, 1}[strength]);
            play(new JSONObject().put("beats", new JSONArray().put(beat)).put("touch", touch).put("strength", strength));
        } catch (JSONException impossible) {
            throw new IllegalStateException(impossible);
        }
    }

    void close() {
        thread.post(() -> {
            if (motor != null) motor.cancel();
            thread.getLooper().quit();
        });
    }

    private void start(JSONObject effect) throws JSONException {
        JSONArray beats = effect.getJSONArray("beats");
        if (beats.length() == 0) {
            until = 0;
            thread.removeCallbacksAndMessages(NEXT);
            motor.cancel();
            return;
        }
        int touch = effect.optInt("touch", CRISP);
        if (touch != BEFORE) {
            sharp(beats, touch == CRISP, effect.optInt("strength", 1));
            return;
        }
        thread.removeCallbacksAndMessages(NEXT);
        double peak = 0;
        for (int i = 0; i < beats.length(); i++) peak = Math.max(peak, beats.getJSONArray(i).getDouble(2));
        long now = SystemClock.uptimeMillis();
        // A tick never cuts off something stronger.
        if (now < until && peak < strongest) return;
        strongest = peak;
        until = now + beats.getJSONArray(beats.length() - 1).getInt(0) + TAIL;
        VibrationEffect feel;
        if (primitives != null && Build.VERSION.SDK_INT >= 30) feel = composed(beats);
        else if (graded) feel = wave(effect.getJSONArray("wave"));
        else if (beats.length() == 1) feel = VibrationEffect.createPredefined(PREDEFINED[beats.getJSONArray(0).getInt(1)]);
        else feel = wave(effect.getJSONArray("bare"));
        motor.vibrate(feel, GAME);
    }

    /** Clean clicks: the maker's, as strong as each should be, or else Android's ready-made ones. Never a waveform. */
    private void sharp(JSONArray beats, boolean crisp, int strength) throws JSONException {
        double peak = 0;
        int at = 0;
        for (int i = 0; i < beats.length(); i++) {
            JSONArray beat = beats.getJSONArray(i);
            if (beat.getDouble(2) <= peak) continue;
            peak = beat.getDouble(2);
            at = beat.getInt(0);
        }
        long now = SystemClock.uptimeMillis();
        if (now < until && peak <= strongest) return;
        strongest = peak;
        until = now + at + APART;
        thread.removeCallbacksAndMessages(NEXT);
        if (crisp && primitives != null && Build.VERSION.SDK_INT >= 30) {
            try {
                motor.vibrate(composed(beats), GAME);
                return;
            } catch (RuntimeException refused) {
                primitives = null;
            }
        }
        for (int i = 0; i < beats.length(); i++) {
            JSONArray beat = beats.getJSONArray(i);
            int kind = beat.getInt(1);
            if (kind == TICK && !fine) continue;
            int level = (kind == TICK ? 0 : kind == HIT ? 2 : 1) + strength - 1;
            VibrationEffect ready = VibrationEffect.createPredefined(READY[Math.max(0, Math.min(2, level))]);
            thread.postAtTime(() -> tap(ready), NEXT, now + beat.getInt(0));
        }
    }

    /** A driver that turns down a click leaves it out. It comes too late for whoever asked to catch that. */
    private void tap(VibrationEffect ready) {
        try {
            motor.vibrate(ready, GAME);
        } catch (RuntimeException refused) {
            until = 0;
        }
    }

    private VibrationEffect composed(JSONArray beats) throws JSONException {
        VibrationEffect.Composition all = VibrationEffect.startComposition();
        int end = 0;
        for (int i = 0; i < beats.length(); i++) {
            JSONArray beat = beats.getJSONArray(i);
            int kind = beat.getInt(1);
            // Android counts the pause from the end of the beat before.
            int pause = Math.max(0, beat.getInt(0) - end);
            all.addPrimitive(primitives[kind], (float) Math.min(1, beat.getDouble(2)), pause);
            end += pause + lengths[kind];
        }
        return all.compose();
    }

    private static VibrationEffect wave(JSONArray parts) throws JSONException {
        long[] times = new long[parts.length()];
        int[] forces = new int[parts.length()];
        for (int i = 0; i < times.length; i++) {
            times[i] = parts.getJSONArray(i).getLong(0);
            forces[i] = parts.getJSONArray(i).getInt(1);
        }
        return VibrationEffect.createWaveform(times, forces, -1);
    }

    private static int[] primitives(Vibrator motor) {
        if (Build.VERSION.SDK_INT < 30) return null;
        int tick = VibrationEffect.Composition.PRIMITIVE_TICK, click = VibrationEffect.Composition.PRIMITIVE_CLICK;
        if (!motor.areAllPrimitivesSupported(tick, click)) return null;
        int[] all = {tick, tick, click, click, click};
        if (Build.VERSION.SDK_INT >= 31) {
            if (motor.areAllPrimitivesSupported(VibrationEffect.Composition.PRIMITIVE_LOW_TICK)) all[LOW] = VibrationEffect.Composition.PRIMITIVE_LOW_TICK;
            if (motor.areAllPrimitivesSupported(VibrationEffect.Composition.PRIMITIVE_THUD)) all[THUD] = VibrationEffect.Composition.PRIMITIVE_THUD;
        }
        return all;
    }

    /** For the device report: what the motor says it can do. */
    static void describe(Context context, StringBuilder text) {
        Vibrator motor = context.getSystemService(Vibrator.class);
        text.append("\nVibration:\n");
        if (motor == null || !motor.hasVibrator()) {
            text.append("  No motor\n");
            return;
        }
        text.append("  Strength can change: ").append(motor.hasAmplitudeControl()).append('\n');
        if (Build.VERSION.SDK_INT >= 30) {
            String[] names = {"click", "thud", "spin", "quick rise", "slow rise", "quick fall", "tick", "low tick"};
            for (int i = 0; i < names.length; i++) {
                // Android numbers them from 1, in this order.
                boolean has = motor.areAllPrimitivesSupported(i + 1);
                text.append("  ").append(names[i]).append(": ").append(has);
                if (has && Build.VERSION.SDK_INT >= 31) text.append(", ").append(motor.getPrimitiveDurations(i + 1)[0]).append(" ms");
                text.append('\n');
            }
            int[] known = motor.areEffectsSupported(VibrationEffect.EFFECT_TICK, VibrationEffect.EFFECT_CLICK, VibrationEffect.EFFECT_HEAVY_CLICK);
            text.append("  Ready-made tick, click and heavy click (1 is yes, 2 is no): ")
                    .append(known[0]).append(' ').append(known[1]).append(' ').append(known[2]).append('\n');
        }
        if (Build.VERSION.SDK_INT >= 34) {
            text.append(String.format(Locale.ROOT, "  Swings at %.1f Hz\n", motor.getResonantFrequency()));
        }
    }
}
