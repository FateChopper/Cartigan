package dev.thor.cartigan;

import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.media.AudioDeviceCallback;
import android.media.AudioDeviceInfo;
import android.media.AudioManager;
import android.os.Handler;
import android.os.Looper;
import android.view.KeyEvent;

/** Android's own volumes, and what the sound comes out of. */
final class Levels {
    private static final int[] STREAMS = {AudioManager.STREAM_MUSIC, AudioManager.STREAM_NOTIFICATION, AudioManager.STREAM_ALARM};
    /** Android sends this for every change, but has no public name for it. */
    static final String CHANGED = "android.media.VOLUME_CHANGED_ACTION";
    private final Context context;
    private final AudioManager audio;
    private final Runnable settled;
    private final Handler main = new Handler(Looper.getMainLooper());
    /** Android needs a moment until it reports a volume that was just set. */
    private final Runnable late = this::read;
    private final BroadcastReceiver changed = new BroadcastReceiver() {
        @Override public void onReceive(Context from, Intent intent) { read(); }
    };
    private final AudioDeviceCallback plugged = new AudioDeviceCallback() {
        @Override public void onAudioDevicesAdded(AudioDeviceInfo[] added) { read(); }
        @Override public void onAudioDevicesRemoved(AudioDeviceInfo[] removed) { read(); }
    };

    Levels(Context context, Runnable settled) {
        this.context = context;
        this.settled = settled;
        audio = context.getSystemService(AudioManager.class);
        IntentFilter filter = new IntentFilter(CHANGED);
        // Only Android may send it, so no other app can.
        if (android.os.Build.VERSION.SDK_INT >= 33) context.registerReceiver(changed, filter, Context.RECEIVER_NOT_EXPORTED);
        else context.registerReceiver(changed, filter);
        // Reports what is plugged in right away, which also reads the volumes once.
        audio.registerAudioDeviceCallback(plugged, main);
    }

    void close() {
        context.unregisterReceiver(changed);
        audio.unregisterAudioDeviceCallback(plugged);
        main.removeCallbacks(late);
    }

    void read() {
        byte[] now = new byte[STREAMS.length], min = new byte[STREAMS.length], max = new byte[STREAMS.length];
        for (int i = 0; i < STREAMS.length; i++) {
            now[i] = (byte) audio.getStreamVolume(STREAMS[i]);
            min[i] = (byte) audio.getStreamMinVolume(STREAMS[i]);
            max[i] = (byte) audio.getStreamMaxVolume(STREAMS[i]);
        }
        Native.levels(now, min, max, output(), Native.now());
        settled.run();
        Below.follow(context);
    }

    /** Headphones win over the speakers, as they do in Android. */
    private String output() {
        String found = "Speakers";
        for (AudioDeviceInfo device : audio.getDevices(AudioManager.GET_DEVICES_OUTPUTS)) {
            switch (device.getType()) {
                case AudioDeviceInfo.TYPE_BLUETOOTH_A2DP, AudioDeviceInfo.TYPE_BLE_HEADSET -> {
                    return device.getProductName().toString();
                }
                case AudioDeviceInfo.TYPE_WIRED_HEADPHONES, AudioDeviceInfo.TYPE_WIRED_HEADSET,
                        AudioDeviceInfo.TYPE_USB_HEADSET, AudioDeviceInfo.TYPE_USB_DEVICE -> found = "Headphones";
                case AudioDeviceInfo.TYPE_HDMI, AudioDeviceInfo.TYPE_HDMI_ARC -> {
                    if (found.equals("Speakers")) found = "HDMI";
                }
                default -> { }
            }
        }
        return found;
    }

    void set(int stream, int level) {
        if (stream == 0) Rocker.forget();
        try {
            audio.setStreamVolume(STREAMS[stream], level, 0);
        } catch (SecurityException quiet) {
            // Do Not Disturb keeps the notification volume to itself.
            Native.say("Do Not Disturb is on, so Android keeps that volume.", Native.now());
        }
        main.removeCallbacks(late);
        main.postDelayed(late, 500);
    }

    /** The other numbers that the core knows beside a step: a button came up, and an app above shows its own slider. */
    static final int LET_GO = 2, ABOVE = 3;

    /** The device's own buttons, while Cartigan is in front. */
    boolean key(KeyEvent event) {
        int step = switch (event.getKeyCode()) {
            case KeyEvent.KEYCODE_VOLUME_UP -> 1;
            case KeyEvent.KEYCODE_VOLUME_DOWN -> -1;
            case KeyEvent.KEYCODE_VOLUME_MUTE -> 0;
            default -> 2;
        };
        if (step == 2) return false;
        // The core repeats a held button by itself, whatever the device does.
        boolean down = event.getAction() == KeyEvent.ACTION_DOWN;
        if (!down || event.getRepeatCount() == 0) {
            Native.rocker(down ? step : LET_GO, Native.now());
            settled.run();
        }
        return true;
    }
}
