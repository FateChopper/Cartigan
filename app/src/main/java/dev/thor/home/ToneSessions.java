package dev.thor.home;

import java.util.HashMap;
import java.util.LinkedHashMap;
import java.util.Map;

/** Session ownership and output policy. All calls are serialized by the audio worker. */
final class ToneSessions {
    interface Effect { void release(); }
    interface Factory { Effect attach(int id, String preset); }

    private static final class Slot {
        final String owner;
        Effect effect;
        Slot(String owner) { this.owner = owner; }

        void clear() {
            Effect previous = effect;
            effect = null;
            if (previous != null) previous.release();
        }
    }

    private final Factory factory;
    private final Map<Integer, Slot> sessions = new HashMap<>();
    final Map<String,String> profiles = new LinkedHashMap<>();
    boolean enabled;
    String route = "other";

    ToneSessions(Factory factory) {
        this.factory = factory;
        profiles.put("speaker", "speaker");
        profiles.put("bluetooth", "off");
        profiles.put("wired", "off");
        profiles.put("usb", "off");
        profiles.put("hdmi", "off");
    }

    static boolean valid(String output, String name) {
        return "off".equals(name) || "warm".equals(name) || "clarity".equals(name) ||
            "bass".equals(name) || "detail".equals(name) || "soft".equals(name) || "arcade".equals(name) ||
            "night".equals(name) || ("speaker".equals(output) && "speaker".equals(name));
    }

    String preset() { return enabled ? profiles.getOrDefault(route, "off") : "off"; }

    void update(boolean on, String output, Map<String,String> changes) {
        String previous = preset();
        boolean moved = !route.equals(output);
        route = output;
        enabled = on;
        for (String key : profiles.keySet()) {
            String next = changes.get(key);
            if (valid(key, next)) profiles.put(key, next);
        }
        if (!enabled || moved || !preset().equals(previous)) {
            for (Map.Entry<Integer,Slot> entry : sessions.entrySet())
                bind(entry.getKey(), entry.getValue());
        }
        if (!enabled) sessions.clear();
    }

    void event(int id, String owner, boolean open) {
        if (!enabled || id <= 0 || owner == null || owner.isEmpty()) return;
        Slot slot = sessions.get(id);
        if (slot != null && !slot.owner.equals(owner)) return;
        if (!open) {
            if (slot != null) sessions.remove(id).clear();
            return;
        }
        if (slot == null) {
            // Bound resource usage even if a player fails to close its session.
            if (sessions.size() >= 8) return;
            slot = new Slot(owner);
            sessions.put(id, slot);
        }
        if (slot.effect == null) bind(id, slot);
    }

    private void bind(int id, Slot slot) {
        slot.clear();
        if (!"off".equals(preset())) slot.effect = factory.attach(id, preset());
    }

    void lost(int id, Effect effect) {
        Slot slot = sessions.get(id);
        if (slot != null && slot.effect == effect) slot.clear();
    }

    int active() {
        int count = 0;
        for (Slot slot : sessions.values()) if (slot.effect != null) count++;
        return count;
    }

    String status(boolean listening) {
        if (!enabled) return "off";
        if ("off".equals(preset())) return "bypass";
        if (!listening) return "unavailable";
        if (sessions.isEmpty()) return "waiting";
        return active() > 0 ? "active" : "unavailable";
    }

    // Android reports band centers in millihertz and accepts gains in millibels.
    // Preserve the original four profiles and their calibrated headroom.
    // Night has an additional 6 dB reduction. No individual band is boosted.
    private static final int[] HZ = {100, 320, 1000, 3200, 10000};
    private static final int[] SPEAKER = {-450,100,-100,150,-100};
    private static final int[] CLARITY = {-150,-120,0,160,50};
    private static final int[] WARM = {180,100,0,-100,-140};
    private static final int[] NIGHT = {-300,-80,50,-100,-300};

    private static final int[] BASS = {360, 160, -60, -180, -80};
    private static final int[] DETAIL = {-400, -300, 180, 210, -30};
    private static final int[] SOFT = {-20, 80, 30, -160, -450};
    private static final int[] ARCADE = {250, 0, -230, 50, 220};

    // Evaluate the two shelves (slope 1) and three Q=1 peaks at each hardware
    // band center. Use a reference mix rate of 48 kHz.
    // This runs only when attaching an effect. No per-frame audio work.
    private static short matched(int[] curve, double hz, short min, short max) {
        double warped = Math.tan(Math.PI * Math.min(hz, 23999) / 48000);
        double power = 1;
        int boost = 0;
        for (int i = 0; i < HZ.length; i++) {
            boost = Math.max(boost, curve[i]);
            double gain = Math.pow(10, curve[i] / 2000.0);
            double ratio = warped / Math.tan(Math.PI * HZ[i] / 48000);
            double square = ratio * ratio;
            if (i == 0 || i == HZ.length - 1) {
                double fourth = square * square;
                double tail = gain * (i == 0 ? fourth : 1 / fourth);
                power *= (gain * gain + tail) / (1 + tail);
            } else {
                double distance = (1 - square) * (1 - square);
                power *= (distance + gain * square) / (distance + square / gain);
            }
        }
        long level = Math.round(1000 * Math.log10(power) - boost * 1.5);
        return (short)Math.max(min, Math.min(Math.min(0, max), level));
    }

    static short level(String preset, int center, short min, short max) {
        if (center <= 0 || min >= 0 || max < min)
            throw new IllegalArgumentException("Unusable equalizer");
        double hz = center / 1000.0;
        int[] curve;
        int trim;
        switch (preset) {
            case "bass" -> { return matched(BASS, hz, min, max); }
            case "detail" -> { return matched(DETAIL, hz, min, max); }
            case "soft" -> { return matched(SOFT, hz, min, max); }
            case "arcade" -> { return matched(ARCADE, hz, min, max); }
            case "speaker" -> { curve = SPEAKER; trim = 225; }
            case "clarity" -> { curve = CLARITY; trim = 240; }
            case "warm" -> { curve = WARM; trim = 270; }
            case "night" -> { curve = NIGHT; trim = 675; }
            default -> throw new IllegalArgumentException("Unknown preset");
        }
        double db = curve[0];
        for (int i = 1; i < HZ.length && hz > HZ[i - 1]; i++) {
            double k = Math.log(hz / HZ[i-1]) / Math.log((double)HZ[i] / HZ[i-1]);
            db = curve[i-1] + Math.min(1, k) * (curve[i] - curve[i-1]);
        }
        return (short)Math.max(min, Math.min(max, Math.round(db) - trim));
    }
}
