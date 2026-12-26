package dev.thor.cartigan.below;

import android.content.ContentProvider;
import android.content.ContentResolver;
import android.content.ContentValues;
import android.content.Context;
import android.content.pm.PackageManager;
import android.database.Cursor;
import android.net.Uri;
import android.os.Binder;
import android.os.Bundle;
import android.os.Process;
import android.provider.Settings;

/**
 * Changes a few settings that only the Thor has: the volume of its lower screen, its speed, its fan
 * and the lights around its sticks. It takes a number for each, and writes nothing that the Thor
 * could not have chosen by itself.
 */
public final class Dial extends ContentProvider {
    private static final String LOWER = "secondary_screen_volume_level", SPEED = "performance_mode", FAN = "fan_mode",
            STICKS = "joystick_light_enabled", GLOW = "led_light_brightness_percent", TINT = "joystick_led_light_picker_color";
    /** The Thor's own numbers for its fan. */
    private static final int OFF = 0, QUIET = 1, SMART = 4, SPORT = 5, CUSTOM = 6;
    /** One color, or one for each stick. */
    private static final String COLORS = "#[0-9a-fA-F]{8}(,#[0-9a-fA-F]{8})?";

    @Override public Bundle call(String method, String arg, Bundle extras) {
        Context context = getContext();
        // Only for an app that is signed with the same key.
        if (context == null || context.getPackageManager().checkSignatures(Binder.getCallingUid(), Process.myUid())
                != PackageManager.SIGNATURE_MATCH) throw new SecurityException();
        Bundle answer = new Bundle();
        ContentResolver all = context.getContentResolver();
        int level = extras == null ? -1 : extras.getInt("level", -1);
        long own = Binder.clearCallingIdentity();
        try {
            if ("look".equals(method)) {
                for (String name : new String[] {SPEED, FAN, STICKS, GLOW, TINT}) answer.putString(name, Settings.System.getString(all, name));
            } else {
                answer.putBoolean("done", level >= 0 && turn(all, method, level));
            }
        } catch (RuntimeException refused) {
            // The answer says so.
        } finally {
            Binder.restoreCallingIdentity(own);
        }
        return answer;
    }

    /** Without the setting the Thor runs as it came. One that nobody knows counts as the fastest. */
    private static int speed(ContentResolver all) {
        return Settings.System.getString(all, SPEED) == null ? 0 : Settings.System.getInt(all, SPEED, 2);
    }

    private static boolean turn(ContentResolver all, String what, int to) {
        switch (what) {
            case "set":
                return to <= 15 && Settings.System.putInt(all, LOWER, to);
            case "speed":
                if (to > 2 || Settings.System.getString(all, FAN) == null) return false;
                // Never faster with a fan that is too slow for it. The Thor only offers a speed of the
                // player's own at its fastest.
                int fan = Settings.System.getInt(all, FAN, SMART);
                boolean fits = fan == SMART || fan == SPORT || fan == CUSTOM && to == 2 || fan == OFF && to == 0 || fan == QUIET && to < 2;
                if (!fits && !Settings.System.putInt(all, FAN, SMART)) return false;
                return Settings.System.putInt(all, SPEED, to);
            case "fan":
                boolean known = to == OFF || to == QUIET || to == SMART || to == SPORT || to == CUSTOM && speed(all) == 2;
                boolean weak = to == OFF || to == QUIET;
                if (!known || Settings.System.getString(all, FAN) == null || weak && to < speed(all)) return false;
                return Settings.System.putInt(all, FAN, to);
            case "sticks":
                String lit = Settings.System.getString(all, STICKS);
                if (to > 1 || lit == null) return false;
                return Settings.System.putString(all, STICKS, lit.indexOf(',') < 0 ? "" + to : to + "," + to);
            case "glow":
                if (to < 5 || to > 100 || Settings.System.getString(all, GLOW) == null) return false;
                return Settings.System.putString(all, GLOW, Float.toString(to / 100f));
            case "tint":
                String now = Settings.System.getString(all, TINT);
                if (to > 0xffffff || now == null || !now.matches(COLORS)) return false;
                String color = String.format(java.util.Locale.ROOT, "#ff%06x", to);
                return Settings.System.putString(all, TINT, now.indexOf(',') < 0 ? color : color + "," + color);
            default:
                return false;
        }
    }

    @Override public boolean onCreate() { return true; }
    @Override public Cursor query(Uri uri, String[] columns, String where, String[] values, String order) { return null; }
    @Override public String getType(Uri uri) { return null; }
    @Override public Uri insert(Uri uri, ContentValues values) { return null; }
    @Override public int delete(Uri uri, String where, String[] values) { return 0; }
    @Override public int update(Uri uri, ContentValues values, String where, String[] with) { return 0; }
}
