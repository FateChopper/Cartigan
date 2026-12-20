package dev.thor.home;

import android.animation.ArgbEvaluator;
import android.animation.ValueAnimator;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.Typeface;
import android.media.AudioManager;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.view.Gravity;
import android.view.HapticFeedbackConstants;
import android.view.KeyEvent;
import android.view.View;
import android.widget.FrameLayout;
import java.util.function.BooleanSupplier;

import static android.media.AudioManager.*;
import static android.view.KeyEvent.*;

/** Non-interactive media meter shared by the launcher and the opt-in rocker service. */
final class VolumeMeter extends View {
    private static final int READBACK_MS = 180;
    private static final int HOLD_MS = 360;
    private static final int REPEAT_MS = 112;
    private final AudioManager audio;
    private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final ArgbEvaluator blend = new ArgbEvaluator();
    private final Path speaker = new Path();
    private final long[] presses = {-1, -1, -1};
    private final Runnable hide = () -> setVisibility(GONE);
    private final Runnable refresh = this::refreshLevel;
    private final Runnable repeat = this::repeatStep;
    private final Handler clock = new Handler(Looper.getMainLooper());
    private final MeterWave wave = new MeterWave();
    private boolean enabled, muted, dark, motion, haptics;
    private int held = -1;
    private long lastSignal, nextStep, confirmBy;
    // A route may silently ignore app volume requests. Share this short
    // fallback even if the external meter is torn down between presses.
    private static long androidUntil;
    private int pendingLevel = -1, pendingDirection;
    private boolean pendingMute;
    private int accent, percent;
    private String label = "";

    private final BooleanSupplier outside;
    VolumeMeter(FrameLayout shell) { this(shell, null); }
    VolumeMeter(FrameLayout shell, BooleanSupplier outside) {
        super(shell.getContext());
        DisplayPace.bind(this);
        this.outside = outside;
        audio = getContext().getSystemService(AudioManager.class);
        setVisibility(GONE);
        setAccessibilityLiveRegion(ACCESSIBILITY_LIVE_REGION_POLITE);
        setElevation(dp(4));
        paint.setTypeface(Typeface.DEFAULT_BOLD);
        paint.setTextAlign(Paint.Align.CENTER);
        paint.setStrokeCap(Paint.Cap.ROUND);
        speaker.moveTo(16, 18);
        speaker.lineTo(21, 18);
        speaker.lineTo(28, 12);
        speaker.lineTo(28, 32);
        speaker.lineTo(21, 26);
        speaker.lineTo(16, 26);
        speaker.close();
        FrameLayout.LayoutParams params = new FrameLayout.LayoutParams(
            -2, -2, Gravity.TOP | Gravity.CENTER_HORIZONTAL);
        params.topMargin = dp(14);
        shell.addView(this, params);
    }

    private int dp(int units) {
        return Math.round(units * getResources().getDisplayMetrics().density);
    }

    @Override protected void onMeasure(int width, int height) {
        int w = Math.min(resolveSize(dp(248), width), resolveSize(dp(44), height) * 248 / 44);
        setMeasuredDimension(w, Math.round(w * 44f / 248));
    }

    void style(boolean enabled, String color, boolean dark, boolean motion, boolean haptics) {
        this.enabled = enabled;
        this.dark = dark;
        this.motion = motion;
        this.haptics = haptics;
        if (!motion) wave.snap(percent);
        if (!enabled) pause();
        try { accent = Color.parseColor(color.trim()); }
        catch (IllegalArgumentException invalid) { accent = dark ? 0xff71efd9 : 0xff007f71; }
        // Keep even a custom white-on-white or black-on-black accent readable.
        int original = accent;
        for (int step = 1; step <= 10; step++) {
            float light = Color.luminance(accent);
            if (dark ? light >= .25f : light <= .22f) break;
            accent = (int) blend.evaluate(step / 10f, original, dark ? Color.WHITE : Color.BLACK);
        }
        invalidate();
    }

    void pause() {
        stopHold();
        pendingLevel = -1;
        java.util.Arrays.fill(presses, -1);
        removeCallbacks(refresh);
        removeCallbacks(hide);
        setVisibility(GONE);
    }

    @Override protected void onDetachedFromWindow() {
        pause();
        super.onDetachedFromWindow();
    }

    @Override public void onWindowFocusChanged(boolean focused) {
        super.onWindowFocusChanged(focused);
        if (!focused && outside == null) pause();
    }

    boolean key(KeyEvent event) {
        int code = event.getKeyCode();
        int slot = code == KEYCODE_VOLUME_UP ? 0 : code == KEYCODE_VOLUME_DOWN ? 1 :
                   code == KEYCODE_VOLUME_MUTE ? 2 : -1;
        if (slot < 0 || !enabled || audio == null) return false;
        // A late filtered key must neither step nor release a newer hold.
        if (event.getDownTime() < presses[slot]) return true;
        boolean ours = presses[slot] == event.getDownTime();
        if (event.getAction() == ACTION_UP || event.isCanceled()) {
            if (ours) {
                presses[slot] = -1;
                if (held == slot) stopHold();
            }
            return ours;
        }
        if (event.getAction() != ACTION_DOWN) return false;
        // Either a hardware repeat or the timer may arrive first. Share a
        // single deadline so a fast firmware stream cannot double the rate.
        if (event.getRepeatCount() != 0 || ours) {
            if (ours && held == slot) {
                lastSignal = SystemClock.uptimeMillis();
                if (lastSignal >= nextStep) repeatStep();
            }
            return ours;
        }
        stopHold();
        presses[slot] = -1;
        if (SystemClock.uptimeMillis() < androidUntil) return false;
        if (!step(slot)) return false;
        presses[slot] = event.getDownTime();
        if (haptics) {
            try { performHapticFeedback(HapticFeedbackConstants.CLOCK_TICK); }
            catch (RuntimeException unavailable) { /* Audio already changed. */ }
        }
        // A temporary read error can hide the meter after a successful write.
        // Arm the timer, but require confirmation before stepping again.
        if (slot != 2) {
            held = slot;
            lastSignal = SystemClock.uptimeMillis();
            scheduleStep(HOLD_MS);
        }
        return true;
    }

    // An accessibility window may still be attaching on the first down.
    // Start the hold clock now, independently of the view's drawing queue.
    private void scheduleStep(int delay) {
        clock.removeCallbacks(repeat);
        nextStep = SystemClock.uptimeMillis() + delay;
        clock.postDelayed(repeat, delay);
    }

    private void stopHold() {
        held = -1;
        clock.removeCallbacks(repeat);
    }

    private void repeatStep() {
        if (held < 0 || SystemClock.uptimeMillis() < nextStep) return;
        try {
            // A lost UP or a focus transfer must stop both adjustments and readbacks.
            if (!enabled || !isAttachedToWindow() || SystemClock.uptimeMillis() - lastSignal > 4000 ||
                    !(outside == null ? hasWindowFocus() : outside.getAsBoolean())) {
                stopHold();
                removeCallbacks(refresh);
                pendingLevel = -1;
                return;
            }
            // A hardware repeat can reach us before the delayed readback.
            // Settle that request before sending another one to the route.
            if (pendingLevel >= 0) {
                removeCallbacks(refresh);
                refreshLevel();
                if (held < 0 || pendingLevel >= 0) return;
            }
            // A failed cosmetic refresh can hide a confirmed adjustment.
            // The next step checks the route again before changing volume.
            if (!step(held)) {
                stopHold();
                return;
            }
            // A silent route or headset limit must get its full readback
            // window. Otherwise each fast repeat cancels the fallback check.
            scheduleStep(pendingLevel >= 0 ? READBACK_MS : REPEAT_MS);
        } catch (RuntimeException detached) {
            pause();
        }
    }

    private boolean step(int slot) {
        try {
            // Let Android handle telephony, fixed-volume routes and policy errors.
            if (audio.isVolumeFixed() || audio.getMode() != MODE_NORMAL) return false;
            int low = audio.getStreamMinVolume(STREAM_MUSIC);
            int high = audio.getStreamMaxVolume(STREAM_MUSIC);
            if (high <= low) return false;
            int level = audio.getStreamVolume(STREAM_MUSIC);
            boolean silent = audio.isStreamMute(STREAM_MUSIC);
            boolean limit = slot == 0 ? level >= high && !silent : slot == 1 && level <= low;
            if (held >= 0 && limit) return false;
            int direction = slot == 0 ? ADJUST_RAISE : slot == 1 ? ADJUST_LOWER : ADJUST_TOGGLE_MUTE;
            audio.adjustStreamVolume(STREAM_MUSIC, direction, 0);
            pendingLevel = limit ? -1 : level;
            pendingDirection = direction;
            pendingMute = silent;
            confirmBy = SystemClock.uptimeMillis() + HOLD_MS;
        } catch (RuntimeException unavailable) {
            pause();
            return false;
        }
        // After a successful adjustment, never hand the same press back to Android.
        removeCallbacks(refresh);
        removeCallbacks(hide);
        readLevel();
        postDelayed(refresh, READBACK_MS);
        postDelayed(hide, 1600);
        return true;
    }

    private void refreshLevel() {
        readLevel();
        if (pendingLevel < 0) return;
        // Give each held step the same bounded confirmation window as the
        // initial press. The view poll and the key timer can run in either order.
        long now = SystemClock.uptimeMillis();
        long remaining = confirmBy - now;
        if (held >= 0 && remaining > 0) {
            if (now >= nextStep) scheduleStep((int) remaining);
            postDelayed(refresh, (int) remaining);
            return;
        }
        // No change even after delayed readback. Never retry the adjustment:
        // Android can enforce a headset limit or route this key elsewhere.
        pendingLevel = -1;
        stopHold();
        if (getVisibility() != VISIBLE) return;
        setVisibility(GONE);
        try {
            if (!isAttachedToWindow() || !(outside == null ? hasWindowFocus() : outside.getAsBoolean()) ||
                    audio.getMode() != MODE_NORMAL || audio.isVolumeFixed()) return;
            androidUntil = SystemClock.uptimeMillis() + 3000;
            audio.adjustStreamVolume(STREAM_MUSIC, ADJUST_SAME, FLAG_SHOW_UI);
        } catch (RuntimeException unavailable) { /* The next press belongs to Android. */ }
    }

    private void readLevel() {
        try {
            int min = audio.getStreamMinVolume(STREAM_MUSIC);
            int range = audio.getStreamMaxVolume(STREAM_MUSIC) - min;
            int level = audio.getStreamVolume(STREAM_MUSIC);
            boolean silent = audio.isStreamMute(STREAM_MUSIC);
            if (silent != pendingMute ||
                    (pendingDirection == ADJUST_RAISE && level > pendingLevel) ||
                    (pendingDirection == ADJUST_LOWER && level < pendingLevel)) pendingLevel = -1;
            muted = silent || level == 0;
            int next = muted ? 0 : Math.max(0, Math.min(100,
                Math.round(100f * (level - min) / Math.max(1, range))));
            if (next != percent || getVisibility() != VISIBLE) {
                if (motion && ValueAnimator.areAnimatorsEnabled())
                    wave.move(next, SystemClock.uptimeMillis(), getVisibility() != VISIBLE);
                else wave.snap(next);
            }
            percent = next;
            label = muted ? "Mute" : percent + "%";
            setContentDescription("Media volume " + label);
            setVisibility(VISIBLE);
            invalidate();
        } catch (RuntimeException unavailable) {
            setVisibility(GONE);
        }
    }

    @Override protected void onDraw(Canvas c) {
        float scale = getWidth() / 248f;
        c.scale(scale, scale);
        paint.setStyle(Paint.Style.FILL);
        paint.setColor(dark ? 0xff162637 : 0xfff8fcfc);
        c.drawRoundRect(0, 0, 248, 44, 22, 22, paint);
        paint.setColor(accent);
        paint.setStyle(Paint.Style.STROKE);
        paint.setStrokeWidth(1);
        paint.setAlpha(125);
        c.drawRoundRect(.5f, .5f, 247.5f, 43.5f, 22, 22, paint);
        paint.setAlpha(255);
        paint.setStyle(Paint.Style.FILL);
        c.drawPath(speaker, paint);
        paint.setStyle(Paint.Style.STROKE);
        paint.setStrokeWidth(2.2f);
        if (muted) {
            c.drawLine(33, 19, 39, 25, paint);
            c.drawLine(33, 25, 39, 19, paint);
        } else {
            c.drawArc(23, 16, 35, 28, -49, 98, false, paint);
            if (percent > 45) c.drawArc(18, 11, 40, 33, -49, 98, false, paint);
        }
        paint.setStyle(Paint.Style.FILL);
        long now = SystemClock.uptimeMillis();
        float level = wave.position(now);
        float pulse = wave.strength(now);
        for (int i = 0; i < 20; i++) {
            float x = 52 + 7 * i;
            float lift = MeterWave.lift(i, level, pulse);
            paint.setAlpha(42 + Math.round(213 * Math.min(1, Math.max(0, level-i))));
            c.drawRoundRect(x, 15-lift, x + 5, 29+lift, 2, 2, paint);
        }
        if (wave.running(now)) postInvalidateOnAnimation();
        paint.setColor(dark ? Color.WHITE : 0xff17303e);
        paint.setTextSize(13);
        c.drawText(label, 216, 26.5f, paint);
    }
}
