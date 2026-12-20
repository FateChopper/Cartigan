package dev.thor.home;

import android.content.Intent;
import android.content.SharedPreferences;
import android.provider.Settings;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;
import java.util.ArrayList;
import java.util.List;

/** Native settings available even when the launcher renderer has stopped. Main thread only. */
final class RecoveryControls {
    static final class Row {
        final String id, label, detail, prompt;
        final boolean confirm;

        Row(String id, String label, String detail) { this(id, label, detail, ""); }

        Row(String id, String label, String detail, String prompt) {
            this.id = id;
            this.label = label;
            this.detail = detail;
            this.prompt = prompt;
            this.confirm = !prompt.isEmpty();
        }
    }

    private final MainActivity host;
    private final SharedPreferences keyboard, rocker, dsp;

    RecoveryControls(MainActivity host) {
        this.host = host;
        keyboard = host.getSharedPreferences("cartigan_keyboard", MainActivity.MODE_PRIVATE);
        rocker = host.getSharedPreferences("cartigan_rocker", MainActivity.MODE_PRIVATE);
        dsp = host.getSharedPreferences("cartigan_dsp", MainActivity.MODE_PRIVATE);
    }

    List<Row> rows(String section) {
        List<Row> out = new ArrayList<>();
        switch (section) {
            case "keyboard" -> keyboard(out);
            case "buttons" -> buttons(out);
            case "sleep" -> sleep(out);
            case "audio" -> audio(out);
        }
        return out;
    }

    private void keyboard(List<Row> out) {
        String state = switch (host.controlKeyboard().state()) {
            case "selected" -> "Selected";
            case "enabled" -> "Ready to select";
            case "off" -> "Off";
            case "missing" -> "Not listed";
            default -> "Check in Android";
        };
        out.add(new Row("keyboard.settings", "Keyboard settings", "Cartigan  ·  " + state));
        out.add(new Row("keyboard.picker", "Switch keyboard", "Choose an enabled keyboard"));
        out.add(new Row("keyboard.test", "Try typing", "Private sample field"));
        out.add(new Row("keyboard.lower", "Lower screen", keyboard.getBoolean("lower", true)
            ? "On for paired Cartigan fields" : "Use Android placement"));
        out.add(new Row("keyboard.hardware", "Physical keyboard", "Android hardware settings"));
    }

    private static Row access() {
        return new Row("accessibility", "Android accessibility", "Cartigan  ·  AYN, volume & sleep");
    }

    private void buttons(List<Row> out) {
        if (OutsideVolume.ayn(host)) {
            out.add(new Row("ayn.off", "Restore AYN button", AynKeyService.active()
                ? "Return to Android" : "Cancel pending setup"));
        } else {
            out.add(new Row("ayn.on", "Use AYN shortcut", "Quick panel or Native Home controls",
                "AYN opens Quick in the library and Console controls on Native Home’s top screen. "
                + "This replaces the system shortcut even in other apps, where no panel opens."));
        }
        String volume = AynKeyService.scope(host);
        if ("off".equals(volume)) {
            out.add(new Row("volume.on", "Use Cartigan volume", "Show the meter in other apps",
                "Use Cartigan’s media volume meter in other apps? Calls and the lock screen keep Android controls."));
        } else {
            String status = "pending".equals(volume) ? "Waiting for accessibility" :
                rocker.getBoolean("themed", false) ? "Cartigan in other apps" : "Paused by the active theme";
            out.add(new Row("volume.off", "Restore Android volume", status));
        }
        out.add(access());
    }

    private JSONObject sleepState() {
        try { return new JSONObject(AynKeyService.sleepState(host)); }
        catch (JSONException unavailable) { return new JSONObject(); }
    }

    private static String lastCycle(JSONObject state) {
        JSONArray cycles = state.optJSONArray("cycles");
        JSONObject last = cycles == null ? null : cycles.optJSONObject(0);
        if (last == null) return "Waiting for the first wake";
        long ms = last.optLong("ms");
        String length = ms < 60000 ? ms / 1000 + " s" : ms / 60000 + " min";
        String suspend = ms < 1000 || last.isNull("suspended") ? "" :
            " · Est. suspend " + Math.round(100.0 * last.optLong("suspended") / ms) + "%";
        String battery = last.isNull("before") || last.isNull("after") ? "" :
            " · " + last.optLong("before") + " → " + last.optLong("after") + "%";
        return length + " off" + suspend + battery;
    }

    private void sleep(List<Row> out) {
        JSONObject state = sleepState();
        boolean connected = state.optBoolean("connected");
        if (!state.optBoolean("enabled")) {
            out.add(new Row("sleep.on", "Enable sleep controls", "Screen lock and timers",
                "Allow Cartigan to lock Android on request and show the last standby duration and battery change?"));
        } else {
            out.add(new Row("sleep.off", "Disable sleep controls",
                connected ? "Also clears timers and media pause" : "Waiting for accessibility"));
            if (connected) {
                long seconds = state.optLong("seconds");
                if (seconds > 0)
                    out.add(new Row("sleep.cancel", "Cancel sleep timer", (seconds + 59) / 60 + " min left"));
                out.add(new Row("sleep.now", "Lock now", "Turn the screen off",
                    "Lock Android now? You’ll need to wake and unlock the device to return."));
                out.add(state.optBoolean("pauseMedia")
                    ? new Row("sleep.pauseOff", "Keep media playing", "Stop sending pause on screen off")
                    : new Row("sleep.pauseOn", "Pause on screen off", "Send a pause to playing media",
                        "Send a media pause when the screen turns off? Waking won’t start playback."));
                out.add(state.optBoolean("reporting")
                    ? new Row("sleep.stopReport", "Stop standby report", lastCycle(state),
                        "Stop measuring and clear all recorded intervals?")
                    : new Row("sleep.startReport", "Start standby report", "Estimate suspend time and battery change",
                        "Keep up to six screen-off intervals in memory until stopped or disconnected?"));
                for (int minutes : new int[]{5, 15, 30, 60, 90, 120}) {
                    out.add(new Row("sleep." + minutes, "Sleep in " + minutes + " min",
                        seconds > 0 ? "Replace the current timer" : "One-time device lock",
                        "Lock Android in " + minutes + " minutes, even in another app? You can cancel here."));
                }
            }
        }
        out.add(access());
    }

    private void audio(List<Row> out) {
        out.add(dsp.getBoolean("enabled", false)
            ? new Row("audio.off", "Turn off EQ", "Keep your output presets")
            : new Row("audio.on", "Enable EQ", "For compatible audio sessions",
                "Use Cartigan’s equalizer in compatible apps? Audio isn’t recorded."));
        output(out, "speaker", "Thor speakers");
        output(out, "wired", "Wired headphones");
        output(out, "bluetooth", "Bluetooth");
        output(out, "usb", "USB audio");
        output(out, "hdmi", "TV / HDMI");
    }

    private String preset(String route) {
        String key = dsp.getString(route, "speaker".equals(route) ? "speaker" : "off");
        return ToneSessions.valid(route, key) ? key : "off";
    }

    private void output(List<Row> out, String route, String title) {
        String name = switch (preset(route)) {
            case "speaker" -> "Thor speakers";
            case "clarity" -> "Clarity";
            case "night" -> "Late night";
            case "warm" -> "Warm";
            case "bass" -> "Bass focus";
            case "detail" -> "Game detail";
            case "soft" -> "Soft highs";
            case "arcade" -> "Arcade";
            default -> "Bypass";
        };
        out.add(new Row("audio." + route, title, name + "  ·  Change preset"));
    }

    private String nextPreset(String route) {
        return switch (preset(route)) {
            case "off" -> "speaker".equals(route) ? "speaker" : "clarity";
            case "speaker" -> "clarity";
            case "clarity" -> "warm";
            case "warm" -> "night";
            case "night" -> "bass";
            case "bass" -> "detail";
            case "detail" -> "soft";
            case "soft" -> "arcade";
            default -> "off";
        };
    }

    // Rebuild the relevant page at execution time. An open confirmation must
    // not survive a revoked service or turn an old off action into an opt-in.
    private Row current(String id) {
        if ("accessibility".equals(id)) return access();
        int split = id.indexOf('.');
        if (split < 1) return null;
        String section = id.substring(0, split);
        if ("ayn".equals(section) || "volume".equals(section)) section = "buttons";
        for (Row row : rows(section)) if (row.id.equals(id)) return row;
        return null;
    }

    String act(String id, boolean confirmed) {
        if (id == null || host.isFinishing() || host.isDestroyed() || !host.hasWindowFocus())
            return "Return to Cartigan to continue.";
        try {
            Row row = current(id);
            if (row == null) return "This control is no longer available.";
            if (row.confirm && !confirmed) return "Confirm this choice first.";
            if (id.startsWith("keyboard.")) {
                host.controlKeyboard().action(id.substring(9));
                return "";
            }
            if (id.startsWith("audio.")) {
                String key = id.substring(6);
                JSONObject change = new JSONObject();
                if ("on".equals(key) || "off".equals(key)) change.put("enabled", "on".equals(key));
                else change.put(key, nextPreset(key));
                host.controlDsp().command(change);
                return "";
            }
            if (id.startsWith("sleep.")) return sleepAction(id.substring(6));
            return buttonsAction(id);
        } catch (RuntimeException | JSONException unavailable) {
            return "Android couldn’t open this control.";
        }
    }

    private String buttonsAction(String id) {
        boolean open = false;
        switch (id) {
            case "accessibility" -> open = AynKeyService.configure(host, "settings");
            case "ayn.on" -> open = AynKeyService.configure(host, "ayn");
            case "ayn.off" -> {
                if (AynKeyService.active()) AynKeyService.restore();
                else OutsideVolume.choose(host, false, OutsideVolume.optedIn(host));
            }
            case "volume.on" -> {
                OutsideVolume.style(host, true, rocker.getString("accent", "#007e71"), rocker.getBoolean("dark", false));
                open = AynKeyService.configure(host, "on");
            }
            case "volume.off" -> AynKeyService.configure(host, "off");
        }
        if (open) host.startActivity(new Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS));
        return "";
    }

    private String sleepAction(String action) {
        if (AynKeyService.sleepAction(host, action))
            host.startActivity(new Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS));
        if (!"now".equals(action) && !Character.isDigit(action.charAt(0))) return "";
        return switch (sleepState().optString("result")) {
            case "locked" -> "";
            case "scheduled" -> "Sleep timer set for " + action + " minutes.";
            case "call" -> "Sleep is unavailable during a call.";
            case "asleep" -> "The device is already locked.";
            default -> "Android couldn’t start sleep.";
        };
    }
}
