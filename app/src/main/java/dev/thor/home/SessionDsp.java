package dev.thor.home;

import android.Manifest;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.media.AudioAttributes;
import android.media.AudioDeviceCallback;
import android.media.AudioDeviceInfo;
import android.media.AudioManager;
import android.media.audiofx.AudioEffect;
import android.media.audiofx.Equalizer;
import android.os.Build;
import android.os.Handler;
import android.os.HandlerThread;
import org.json.JSONException;
import org.json.JSONObject;
import java.util.Arrays;
import java.util.Collections;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.function.BiConsumer;

import static android.media.AudioDeviceInfo.*;

/** Opt-in, per-session Android EQ. No playback capture, global mix, or audio focus. */
final class SessionDsp {
    private final Context app;
    private final SharedPreferences prefs;
    private final AudioManager manager;
    private final BiConsumer<String,String> emit;
    private final HandlerThread thread = new HandlerThread("Cartigan EQ");
    private final Handler worker;
    private final ToneSessions tones = new ToneSessions(this::attach);
    private boolean visible, listening, watching, closed;

    SessionDsp(Context host, BiConsumer<String,String> emit) {
        this.emit = emit;
        app = host.getApplicationContext();
        manager = app.getSystemService(AudioManager.class);
        prefs = app.getSharedPreferences("cartigan_dsp", Context.MODE_PRIVATE);
        thread.start();
        worker = new Handler(thread.getLooper());
        worker.post(() -> {
            Map<String,String> initial = new HashMap<>();
            for (String key : tones.profiles.keySet()) initial.put(key, prefs.getString(key, null));
            tones.update(prefs.getBoolean("enabled", false), output(), initial);
            monitor();
        });
    }

    void foreground(boolean value) {
        worker.post(() -> {
            visible = value;
            monitor();
            refresh();
        });
    }

    void command(JSONObject json) {
        worker.post(() -> {
            if (closed) return;
            boolean on = json.opt("enabled") instanceof Boolean ? json.optBoolean("enabled") : tones.enabled;
            Map<String,String> changes = new HashMap<>();
            for (String key : tones.profiles.keySet()) {
                String value = json.optString(key, "");
                if (ToneSessions.valid(key, value) && !value.equals(tones.profiles.get(key)))
                    changes.put(key, value);
            }
            if (on != tones.enabled || !changes.isEmpty()) {
                SharedPreferences.Editor edit = prefs.edit().putBoolean("enabled", on);
                for (Map.Entry<String,String> e : changes.entrySet()) edit.putString(e.getKey(),e.getValue());
                edit.apply();
            }
            tones.update(on, output(), changes);
            monitor();
            report();
        });
    }

    private static String kind(int type) {
        return switch (type) {
            case TYPE_BUILTIN_SPEAKER, TYPE_BUILTIN_SPEAKER_SAFE -> "speaker";
            case TYPE_WIRED_HEADPHONES, TYPE_WIRED_HEADSET, TYPE_LINE_ANALOG -> "wired";
            case TYPE_BLUETOOTH_A2DP, TYPE_BLE_HEADSET, TYPE_BLE_SPEAKER, TYPE_BLUETOOTH_SCO -> "bluetooth";
            case TYPE_USB_HEADSET, TYPE_USB_ACCESSORY, TYPE_USB_DEVICE -> "usb";
            // A TV layout alone says nothing about the current audio route.
            case TYPE_HDMI, TYPE_HDMI_ARC, TYPE_HDMI_EARC -> "hdmi";
            default -> "other";
        };
    }

    private String output() {
        try {
            // API 33+ returns Android's anticipated route, not just connected devices.
            // On older systems only accept a single unambiguous output category.
            List<AudioDeviceInfo> devices;
            if (Build.VERSION.SDK_INT >= 33) {
                AudioAttributes media = new AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_MEDIA).build();
                devices = manager.getAudioDevicesForAttributes(media);
            } else devices = Arrays.asList(manager.getDevices(AudioManager.GET_DEVICES_OUTPUTS));
            String result = null;
            for (AudioDeviceInfo device : devices) {
                if (device.getType() == TYPE_BUILTIN_EARPIECE && Build.VERSION.SDK_INT < 33) continue;
                String current = kind(device.getType());
                if (result != null && !result.equals(current)) return "other";
                result = current;
            }
            return result == null ? "other" : result;
        } catch (RuntimeException unavailable) { return "other"; }
    }

    private void refresh() {
        if (closed) return;
        tones.update(tones.enabled, output(), Collections.emptyMap());
        report();
    }

    private final Runnable settled = this::refresh;
    private final AudioDeviceCallback devices = new AudioDeviceCallback() {
        private void changed() {
            if (!watching) return;
            refresh();
            worker.removeCallbacks(settled);
            worker.postDelayed(settled, 400);
        }
        @Override public void onAudioDevicesAdded(AudioDeviceInfo[] devices) { changed(); }
        @Override public void onAudioDevicesRemoved(AudioDeviceInfo[] devices) { changed(); }
    };

    private final BroadcastReceiver sessions = new BroadcastReceiver() {
        @Override public void onReceive(Context context, Intent intent) {
            if (!listening || !tones.enabled || closed || intent == null) return;
            try {
                String action = intent.getAction();
                boolean open = AudioEffect.ACTION_OPEN_AUDIO_EFFECT_CONTROL_SESSION.equals(action);
                if (!open && !AudioEffect.ACTION_CLOSE_AUDIO_EFFECT_CONTROL_SESSION.equals(action)) return;
                int id = intent.getIntExtra(AudioEffect.EXTRA_AUDIO_SESSION, -1);
                String owner = intent.getStringExtra(AudioEffect.EXTRA_PACKAGE_NAME);
                if (id <= 0 || owner == null || owner.length() > 255 || owner.equals(app.getPackageName())) return;
                if (open && intent.getIntExtra(AudioEffect.EXTRA_CONTENT_TYPE, AudioEffect.CONTENT_TYPE_MUSIC)
                        == AudioEffect.CONTENT_TYPE_VOICE) return;
                // Android may redact the sender. Require an installed package,
                // matching identity when provided, and a matching owner on close.
                int uid = app.getPackageManager().getPackageUid(owner, 0);
                if (Build.VERSION.SDK_INT >= 34 && getSentFromUid() >= 0 && getSentFromUid() != uid) return;
                tones.update(true, output(), Collections.emptyMap());
                tones.event(id, owner, open);
                report();
            } catch (PackageManager.NameNotFoundException | RuntimeException ignored) {
                // Unknown callers or malformed extras do not affect launcher input.
            }
        }
    };

    private void monitor() {
        if (tones.enabled && !listening) {
            IntentFilter filter = new IntentFilter(AudioEffect.ACTION_OPEN_AUDIO_EFFECT_CONTROL_SESSION);
            filter.addAction(AudioEffect.ACTION_CLOSE_AUDIO_EFFECT_CONTROL_SESSION);
            try {
                String permission = Manifest.permission.MODIFY_AUDIO_SETTINGS;
                if (Build.VERSION.SDK_INT >= 33)
                    app.registerReceiver(sessions, filter, permission, worker, Context.RECEIVER_EXPORTED);
                else app.registerReceiver(sessions, filter, permission, worker);
                listening = true;
            } catch (RuntimeException unavailable) { listening = false; }
        } else if (!tones.enabled && listening) {
            listening = false;
            try { app.unregisterReceiver(sessions); } catch (RuntimeException ignored) {}
        }
        if ((visible || tones.enabled) && !watching) {
            try {
                manager.registerAudioDeviceCallback(devices, worker);
                watching = true;
            } catch (RuntimeException unavailable) { watching = false; }
        } else if (!(visible || tones.enabled) && watching) {
            watching = false;
            worker.removeCallbacks(settled);
            try { manager.unregisterAudioDeviceCallback(devices); } catch (RuntimeException ignored) {}
        }
    }

    private ToneSessions.Effect attach(int id, String preset) {
        if (id <= 0) return null;
        final Equalizer eq;
        try { eq = new Equalizer(0, id); }
        catch (RuntimeException unsupported) { return null; }

        ToneSessions.Effect lease = () -> {
            try { eq.setControlStatusListener(null); } catch (RuntimeException ignored) {}
            try { if (eq.hasControl()) eq.setEnabled(false); } catch (RuntimeException ignored) {}
            try { eq.release(); } catch (RuntimeException ignored) {}
        };
        try {
            if (!eq.hasControl() || eq.getEnabled()) {
                eq.release();
                return null;
            }
            int count = eq.getNumberOfBands();
            short[] limits = eq.getBandLevelRange();
            if (count <= 0 || count > 128 || limits == null || limits.length < 2)
                throw new IllegalStateException("Unsupported bands");
            for (short band = 0; band < count; band++) {
                short level = ToneSessions.level(preset, eq.getCenterFreq(band), limits[0], limits[1]);
                eq.setBandLevel(band, level);
            }
            eq.setControlStatusListener((effect, control) -> {
                if (!control) worker.post(() -> { tones.lost(id, lease); report(); });
            });
            if (eq.setEnabled(true) == AudioEffect.SUCCESS && eq.getEnabled()) return lease;
        } catch (RuntimeException unavailable) {
            // Unsupported hardware or another controller took the effect.
        }
        lease.release();
        return null;
    }

    private void report() {
        if (!visible || closed) return;
        try {
            JSONObject state = new JSONObject().put("enabled", tones.enabled)
                .put("route", tones.route).put("preset", tones.preset())
                .put("active", tones.active()).put("status", tones.status(listening))
                .put("profiles", new JSONObject(tones.profiles));
            emit.accept("audioDsp", state.toString());
        } catch (JSONException ignored) {}
    }

    void close() {
        worker.post(() -> {
            closed = true;
            visible = false;
            tones.update(false, "other", Collections.emptyMap());
            monitor();
            thread.quitSafely();
        });
    }
}
