package dev.thor.cartigan;

import android.media.audiofx.DynamicsProcessing;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.function.Consumer;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * The equalizer and the speaker fix for everything the device plays. Android runs it on its main output, session 0, so
 * apps with an output of their own go around it.
 */
final class Tones {
    /** The output that everything ends up in. */
    private static final int ALL = 0;
    /** In milliseconds. Shorter blocks are coarser in the bass, longer ones let the sound of a game lag. */
    private static final float BLOCK = 10;
    /** Changing the effect takes a while, so it has a thread of its own. */
    private final ExecutorService work = Executors.newSingleThreadExecutor();
    /** Hears whether Android did it. */
    private final Consumer<Boolean> answer;
    private volatile JSONObject wanted;
    private DynamicsProcessing effect;
    /** The parts of the speaker fix that `effect` was made with. Android can't add them later. */
    private int parts;

    Tones(Consumer<Boolean> answer) { this.answer = answer; }

    void set(JSONObject shape) {
        wanted = shape;
        work.execute(() -> {
            // A finger on a slider is faster than Android. Only the newest one counts.
            if (wanted == shape) answer.accept(apply(shape));
        });
    }

    /** Android drops the effect when its sound service starts over. */
    void check() {
        work.execute(() -> {
            JSONObject shape = wanted;
            if (shape == null || (effect != null && alive())) return;
            answer.accept(apply(shape));
        });
    }

    void close() {
        wanted = null;
        work.execute(this::release);
        work.shutdown();
    }

    private boolean alive() {
        try {
            return effect.hasControl() && effect.getEnabled();
        } catch (RuntimeException gone) {
            return false;
        }
    }

    private boolean apply(JSONObject shape) {
        JSONArray edges = shape.optJSONArray("edges"), gains = shape.optJSONArray("gains");
        if (edges == null || gains == null || edges.length() == 0) {
            release();
            return true;
        }
        try {
            int count = edges.length();
            DynamicsProcessing.Eq tones = new DynamicsProcessing.Eq(true, true, count);
            for (int i = 0; i < count; i++) {
                tones.setBand(i, new DynamicsProcessing.EqBand(true, (float) edges.getDouble(i), (float) gains.getDouble(i)));
            }
            JSONArray presses = shape.getJSONArray("presses");
            int parts = presses.length();
            DynamicsProcessing.Mbc fix = new DynamicsProcessing.Mbc(parts > 0, parts > 0, parts);
            for (int i = 0; i < parts; i++) {
                JSONArray part = presses.getJSONArray(i);
                // Bass is slower than the rest, or its own waves would be bent.
                fix.setBand(i, new DynamicsProcessing.MbcBand(true, (float) part.getDouble(0), i == 0 ? 15 : 6, i == 0 ? 180 : 120,
                        (float) part.getDouble(2), (float) part.getDouble(1), 8, -90, 1, 0, (float) part.getDouble(3)));
            }
            float gain = (float) shape.optDouble("gain", 0);
            if (effect != null && parts == this.parts && alive()) {
                // The one that plays only changes, so nothing stutters.
                effect.setInputGainAllChannelsTo(gain);
                effect.setPreEqAllChannelsTo(tones);
                if (parts > 0) effect.setMbcAllChannelsTo(fix);
                return true;
            }
            release();
            DynamicsProcessing.Config config = new DynamicsProcessing.Config.Builder(
                    DynamicsProcessing.VARIANT_FAVOR_FREQUENCY_RESOLUTION, 2, true, count, parts > 0, parts, false, 0, true)
                    .setPreferredFrameDuration(BLOCK).build();
            config.setPreEqAllChannelsTo(tones);
            if (parts > 0) config.setMbcAllChannelsTo(fix);
            config.setInputGainAllChannelsTo(gain);
            // Fast, linked and just below the top, so louder never cracks.
            config.setLimiterAllChannelsTo(new DynamicsProcessing.Limiter(true, true, 0, 1, 60, 10, -1, 0));
            effect = new DynamicsProcessing(1, ALL, config);
            this.parts = parts;
            if (effect.setEnabled(true) == DynamicsProcessing.SUCCESS) return true;
        } catch (RuntimeException | JSONException refused) {
            // Below.
        }
        release();
        return false;
    }

    private void release() {
        if (effect != null) effect.release();
        effect = null;
    }
}
