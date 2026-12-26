package dev.thor.cartigan;

import android.annotation.SuppressLint;
import android.content.Context;
import android.graphics.Matrix;
import android.graphics.Outline;
import android.graphics.SurfaceTexture;
import android.media.MediaPlayer;
import android.net.Uri;
import android.view.Gravity;
import android.view.Surface;
import android.view.TextureView;
import android.view.View;
import android.view.ViewGroup;
import android.view.ViewOutlineProvider;
import android.widget.FrameLayout;
import java.io.IOException;
import org.json.JSONArray;
import org.json.JSONObject;

/**
 * A video over a part of the upper screen, without sound and in a loop. The picture that Cartigan
 * draws there stays until the first frame, and if the video can't play. Everything here runs on the
 * main thread.
 */
final class Trailer {
    private Film shown;
    private ScreenView over;
    private JSONObject told;

    /** Plays what Rust asks for, or stops. */
    void show(ScreenView over, JSONObject film) {
        Film same = this.over == over && over != null && over.getWidth() > 0 ? shown : null;
        if (same == null || !same.plays(film.optString("uri"))) {
            hide();
            same = null;
        }
        JSONArray room = film.optJSONArray("place");
        if (over == null || room == null || film.optString("uri").isEmpty()) {
            hide();
            return;
        }
        this.over = over;
        told = film;
        ViewGroup root = over.getRootView().findViewById(android.R.id.content);
        if (root == null) {
            hide();
            return;
        }
        if (over.getWidth() == 0) {
            // A new window has not measured it yet.
            over.postDelayed(() -> {
                if (told == film && shown == null) show(over, film);
            }, 100);
            return;
        }
        int[] at = new int[2], origin = new int[2];
        over.getLocationInWindow(at);
        root.getLocationInWindow(origin);
        int left = at[0] - origin[0] + (int) Math.round(room.optDouble(0) * over.getWidth());
        int top = at[1] - origin[1] + (int) Math.round(room.optDouble(1) * over.getHeight());
        int wide = (int) Math.round(room.optDouble(2) * over.getWidth());
        int high = (int) Math.round(room.optDouble(3) * over.getHeight());
        FrameLayout.LayoutParams place = new FrameLayout.LayoutParams(wide, high, Gravity.TOP | Gravity.LEFT);
        place.setMargins(left, top, 0, 0);
        float round = (float) film.optDouble("round") * high;
        if (same != null && same.getParent() == root) {
            // It only gets another size, and plays on.
            same.round = round;
            same.setLayoutParams(place);
            return;
        }
        if (same != null) {
            hide();
            this.over = over;
            told = film;
        }
        shown = new Film(over.getContext(), film.optString("uri"), round);
        root.addView(shown, place);
    }

    /** The view stands somewhere else in its window now. */
    void moved() {
        if (told != null) show(over, told);
    }

    void hide() {
        over = null;
        told = null;
        if (shown == null) return;
        Film old = shown;
        shown = null;
        old.end();
        ((ViewGroup) old.getParent()).removeView(old);
    }

    /** The view belongs to one video, and so does its player. */
    @SuppressLint("ViewConstructor")
    private static final class Film extends TextureView implements TextureView.SurfaceTextureListener {
        private final String uri;
        /** Its corners in pixels. A video without any has the whole screen. */
        float round;
        private MediaPlayer player;
        private Surface surface;

        Film(Context context, String uri, float round) {
            super(context);
            this.uri = uri;
            this.round = round;
            setAlpha(0);
            // A touch goes to the screen below.
            setClickable(false);
            setFocusable(false);
            setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
            setClipToOutline(true);
            setOutlineProvider(new ViewOutlineProvider() {
                @Override public void getOutline(View view, Outline outline) {
                    outline.setRoundRect(0, 0, view.getWidth(), view.getHeight(), Film.this.round);
                }
            });
            setSurfaceTextureListener(this);
        }

        @Override public void onSurfaceTextureAvailable(SurfaceTexture texture, int width, int height) {
            end();
            surface = new Surface(texture);
            MediaPlayer started = new MediaPlayer();
            player = started;
            started.setOnPreparedListener(ready -> {
                if (player == ready) ready.start();
            });
            started.setOnInfoListener((ready, what, extra) -> {
                if (what == MediaPlayer.MEDIA_INFO_VIDEO_RENDERING_START && player == ready) {
                    animate().alpha(1).setDuration(220);
                }
                return false;
            });
            started.setOnVideoSizeChangedListener((ready, w, h) -> fill(w, h));
            started.setOnErrorListener((broken, what, extra) -> {
                // The picture below stays.
                if (player == broken) end();
                return true;
            });
            try {
                started.setDataSource(getContext(), Uri.parse(uri));
                started.setSurface(surface);
                started.setVolume(0, 0);
                started.setLooping(true);
                started.prepareAsync();
            } catch (IOException | RuntimeException unreadable) {
                end();
            }
        }

        /** Whether it is this video, and still can play. */
        boolean plays(String other) {
            return player != null && uri.equals(other);
        }

        /** Fills the room and cuts what is too much, but on the whole screen all of it shows. */
        private void fill(int w, int h) {
            float wide = getWidth(), high = getHeight();
            if (w <= 0 || h <= 0 || wide <= 0 || high <= 0) return;
            float own = (float) w / h, room = wide / high;
            Matrix change = new Matrix();
            float across = own / room, down = room / own;
            if (round > 0) change.setScale(Math.max(1, across), Math.max(1, down), wide / 2, high / 2);
            else change.setScale(Math.min(1, across), Math.min(1, down), wide / 2, high / 2);
            setTransform(change);
        }

        void end() {
            MediaPlayer old = player;
            player = null;
            if (old != null) old.release();
            if (surface != null) surface.release();
            surface = null;
        }

        @Override public void onSurfaceTextureSizeChanged(SurfaceTexture texture, int width, int height) {
            invalidateOutline();
            try {
                if (player != null) fill(player.getVideoWidth(), player.getVideoHeight());
            } catch (IllegalStateException notReady) {
                // It says its size once it knows it.
            }
        }

        @Override public boolean onSurfaceTextureDestroyed(SurfaceTexture texture) {
            end();
            return true;
        }

        @Override public void onSurfaceTextureUpdated(SurfaceTexture texture) {}
    }
}
