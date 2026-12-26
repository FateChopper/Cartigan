package dev.thor.cartigan;

import android.media.AudioAttributes;
import android.media.AudioFormat;
import android.media.AudioTrack;
import android.os.Handler;
import android.os.HandlerThread;
import java.util.Iterator;
import java.util.LinkedHashMap;

/**
 * Plays the short sounds that Rust makes. Each is made once and then kept, a few times over, so a quick
 * second one lets the first one ring out.
 */
final class Sounds {
    /** Android gives an app about 40 tracks, and the music needs one. */
    private static final int COUNT = 40, VOICES = 3, KEPT = 18;
    /** The one that waited longest comes first. */
    private final LinkedHashMap<Integer, AudioTrack> tracks = new LinkedHashMap<>(32, 0.75f, true);
    private final int[] turns = new int[COUNT];
    private final Handler thread;

    Sounds() {
        HandlerThread worker = new HandlerThread("sounds", android.os.Process.THREAD_PRIORITY_AUDIO);
        worker.start();
        thread = new Handler(worker.getLooper());
        thread.post(() -> {
            try {
                for (int i = 0; i < 4 * VOICES; i++) track(i);
            } catch (RuntimeException noAudioYet) {
                // Right after a start Android may not have audio. Playing tries again.
            }
        });
    }

    void play(int sound, float loudness) {
        if (sound < 0 || sound >= COUNT) return;
        thread.post(() -> {
            int index = sound * VOICES + (turns[sound] = (turns[sound] + 1) % VOICES);
            try {
                AudioTrack track = track(index);
                if (track == null) return;
                track.stop();
                track.setPlaybackHeadPosition(0);
                track.setVolume(loudness);
                track.play();
            } catch (RuntimeException audioRestarted) {
                AudioTrack broken = tracks.remove(index);
                if (broken != null) broken.release();
            }
        });
    }

    void close() {
        thread.post(() -> {
            for (AudioTrack track : tracks.values()) track.release();
            thread.getLooper().quit();
        });
    }

    private AudioTrack track(int index) {
        AudioTrack known = tracks.get(index);
        if (known != null) return known;
        float[] samples = Native.sound(index / VOICES);
        if (samples == null || samples.length == 0) return null;
        AudioTrack track = new AudioTrack.Builder()
                .setAudioAttributes(new AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_GAME)
                        .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION).build())
                .setAudioFormat(new AudioFormat.Builder().setSampleRate(48000)
                        .setEncoding(AudioFormat.ENCODING_PCM_FLOAT)
                        .setChannelMask(AudioFormat.CHANNEL_OUT_STEREO).build())
                .setTransferMode(AudioTrack.MODE_STATIC)
                .setBufferSizeInBytes(samples.length * 4)
                .build();
        track.write(samples, 0, samples.length, AudioTrack.WRITE_BLOCKING);
        tracks.put(index, track);
        Iterator<AudioTrack> oldest = tracks.values().iterator();
        while (tracks.size() > KEPT) {
            oldest.next().release();
            oldest.remove();
        }
        return track;
    }
}
