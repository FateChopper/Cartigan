package dev.thor.cartigan;

import android.app.Activity;
import android.app.role.RoleManager;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.database.Cursor;
import android.net.Uri;
import android.os.BatteryManager;
import android.os.Build;
import android.os.Environment;
import android.os.PowerManager;
import android.os.StatFs;
import android.provider.Settings;
import android.view.Display;
import java.time.Duration;
import java.util.Locale;
import java.util.regex.Pattern;
import org.json.JSONException;
import org.json.JSONObject;

/** Battery, light, storage and what the device calls its own parts. */
final class Device {
    private Device() {}

    /** For Rust, see `power::Device`. What Android doesn't say stays out. */
    static String facts(Context context) {
        JSONObject facts = new JSONObject();
        try {
            battery(context, facts);
            StatFs disk = new StatFs(Environment.getDataDirectory().getPath());
            facts.put("free", disk.getAvailableBytes()).put("total", disk.getTotalBytes());
            facts.put("timeout", Settings.System.getInt(context.getContentResolver(), Settings.System.SCREEN_OFF_TIMEOUT, 0) / 1000);
            facts.put("brightness", Light.level(context));
            facts.put("keys", Keyboard.state(context));
            facts.put("build", build(context));
            facts.put("below", Below.state(context));
            facts.put("thor", Below.look(context));
            facts.put("clocks", Clocks.look());
            facts.put("rest", Rest.look(context));
            facts.put("discord", Discord.state(context));
            facts.put("mayChange", Settings.System.canWrite(context));
            RoleManager roles = context.getSystemService(RoleManager.class);
            // Some of AYN's handhelds call their maker Odin. AYANEO is another maker.
            String name = (Build.MANUFACTURER + ' ' + Build.BRAND + ' ' + Build.MODEL).toUpperCase(Locale.ROOT);
            facts.put("noAyn", !name.matches(".*\\b(AYN|ODIN\\d?|THOR)\\b.*"));
            facts.put("home", roles != null && roles.isRoleHeld(RoleManager.ROLE_HOME));
        } catch (JSONException | IllegalArgumentException partial) {
            // The rest still helps.
        }
        return facts.toString();
    }

    private static void battery(Context context, JSONObject facts) throws JSONException {
        Intent state = context.registerReceiver(null, new IntentFilter(Intent.ACTION_BATTERY_CHANGED));
        BatteryManager battery = context.getSystemService(BatteryManager.class);
        PowerManager power = context.getSystemService(PowerManager.class);
        if (state == null || battery == null || power == null) return;
        int tenths = state.getIntExtra(BatteryManager.EXTRA_TEMPERATURE, 0);
        if (tenths > 0) facts.put("celsius", tenths / 10.0);
        boolean charging = state.getIntExtra(BatteryManager.EXTRA_PLUGGED, 0) != 0;
        double amps = amps(battery.getIntProperty(BatteryManager.BATTERY_PROPERTY_CURRENT_NOW), charging);
        double volts = state.getIntExtra(BatteryManager.EXTRA_VOLTAGE, 0) / 1000.0;
        if (amps > 0 && volts > 1 && volts < 20) facts.put("watts", amps * volts);
        long minutes = -1;
        if (charging) {
            long left = battery.computeChargeTimeRemaining();
            if (left > 0) minutes = left / 60_000;
        } else {
            Duration left = Build.VERSION.SDK_INT >= 31 ? power.getBatteryDischargePrediction() : null;
            double usual = amps(battery.getIntProperty(BatteryManager.BATTERY_PROPERTY_CURRENT_AVERAGE), false);
            double hours = battery.getIntProperty(BatteryManager.BATTERY_PROPERTY_CHARGE_COUNTER) / 1e6;
            if (left != null) minutes = left.toMinutes();
            else if (hours > 0 && Math.max(usual, amps) > 0) minutes = (long) (60 * hours / (usual > 0 ? usual : amps));
        }
        if (minutes > 0 && minutes < 60 * 24 * 7) facts.put("minutes", minutes);
    }

    /** This device counts in millionths, as Android asks for. */
    private static volatile boolean fine;

    /**
     * Some devices count in thousandths. On battery nothing draws under 20 mA, so a small number
     * tells. A full battery takes next to nothing, so while it charges a small number says nothing.
     */
    private static double amps(int current, boolean charging) {
        if (current == Integer.MIN_VALUE || current == 0) return 0;
        double size = Math.abs((double) current);
        if (size >= 20_000) fine = true;
        return fine ? size / 1e6 : charging ? 0 : size / 1e3;
    }

    static boolean light(Context context, int level) {
        return put(context, Settings.System.SCREEN_BRIGHTNESS_MODE, Settings.System.SCREEN_BRIGHTNESS_MODE_MANUAL)
                && put(context, Settings.System.SCREEN_BRIGHTNESS, level);
    }

    static boolean timeout(Context context, int seconds) {
        return put(context, Settings.System.SCREEN_OFF_TIMEOUT, seconds * 1000);
    }

    private static boolean put(Context context, String name, int value) {
        try {
            return Settings.System.putInt(context.getContentResolver(), name, value);
        } catch (SecurityException | IllegalArgumentException refused) {
            return false;
        }
    }

    // The report --------------------------------------------------------------------------------

    /** Names of the parts that Cartigan wants to learn about. */
    private static final Pattern PARTS = Pattern.compile(
            "(^|[_.\\-])(ayn|odin|thor|fan|fans|led|leds|rgb|light|lights|cpu|gpu|temp|fps|freq|perf|performance|power_?mode|cooling|cooler)([_.\\-]|$)"
            + "|fan_?(speed|mode|level)|perf(ormance)?_?mode|bright|refresh_rate|thermal|joystick|trigger_");
    private static final Pattern OTHERS = Pattern.compile("lock_?screen|accessib|notif|night|adb");
    /** A number or a switch says nothing about a person. Anything else stays out. */
    private static final Pattern PLAIN = Pattern.compile("-?[0-9]{1,6}(\\.[0-9]{1,6})?|true|false|on|off|[01],[01]");

    static String report(Activity activity) {
        StringBuilder text = new StringBuilder("Cartigan device report\n\n");
        text.append("Only the names of settings about the fan, power, lights, screens and vibration, with numbers and switches. Other values are left out.\n\n");
        text.append("Cartigan: ").append(version(activity)).append('\n');
        keyboard(activity, text);
        text.append("Device: ").append(Build.MANUFACTURER).append(' ').append(Build.MODEL).append('\n');
        text.append("Firmware: ").append(Build.DISPLAY).append(", Android ").append(Build.VERSION.RELEASE).append('\n');
        if (Build.VERSION.SDK_INT >= 31) text.append("Chip: ").append(Build.SOC_MODEL).append('\n');
        Haptics.describe(activity, text);
        for (Display display : Displays.manager(activity).getDisplays()) {
            text.append("\nScreen ").append(display.getDisplayId()).append(", type ").append(Displays.type(display))
                    .append((display.getFlags() & Display.FLAG_PRESENTATION) != 0 ? ", takes a second window" : "")
                    .append(Displays.own(activity).stream().anyMatch(own -> own.getDisplayId() == display.getDisplayId())
                            ? Displays.isLower(activity, display) ? ", Cartigan's lower screen" : ", Cartigan's upper screen" : "").append(":\n");
            for (Display.Mode mode : display.getSupportedModes()) {
                text.append(String.format(Locale.ROOT, "  %d x %d at %.2f Hz\n", mode.getPhysicalWidth(), mode.getPhysicalHeight(), mode.getRefreshRate()));
            }
        }
        for (String table : new String[] {"system", "global", "secure"}) table(activity, table, text);
        RetroArch.describe(activity, text);
        Clocks.describe(text);
        lights(activity, text);
        return text.toString();
    }

    /** Settings that other apps for the Thor speak of. Android may hide them from a list. */
    private static final String[] NAMED = {"sub_screen_brightness", "dual_screen_brightness_level", "secondary_screen_volume_level",
            "fan_mode", "performance_mode"};

    /** What each screen does when the brightness moves. Everything is as before in the end. */
    private static void lights(Activity activity, StringBuilder text) {
        text.append("\nSettings by name:\n");
        for (String name : NAMED) text.append("  ").append(name).append(" = ").append(named(activity, name)).append('\n');
        boolean allowed = Settings.System.canWrite(activity);
        text.append("\nBrightness test:\n  May change brightness: ").append(allowed)
                .append("\n  AYN button on: ").append(AynKeys.service() != null)
                .append("\n  Both screens alike: ").append(Light.same(activity)).append('\n');
        measure(activity, "before", text);
        if (!allowed) return;
        int before = Light.level(activity);
        int mode = Settings.System.getInt(activity.getContentResolver(), Settings.System.SCREEN_BRIGHTNESS_MODE, 0);
        try {
            for (int level : new int[] {20, 200}) {
                activity.runOnUiThread(() -> Light.set(activity, level));
                android.os.SystemClock.sleep(900);
                measure(activity, "at " + level, text);
            }
        } finally {
            activity.runOnUiThread(() -> {
                Light.set(activity, before);
                put(activity, Settings.System.SCREEN_BRIGHTNESS_MODE, mode);
            });
        }
    }

    private static String named(Context context, String name) {
        try {
            String value = Settings.System.getString(context.getContentResolver(), name);
            return value == null ? "none" : PLAIN.matcher(value).matches() ? value : "(left out)";
        } catch (RuntimeException hidden) {
            return "there, but hidden";
        }
    }

    private static void measure(Activity activity, String when, StringBuilder text) {
        text.append("  ").append(when).append(": setting ").append(named(activity, Settings.System.SCREEN_BRIGHTNESS))
                .append(", lower ").append(named(activity, "dual_screen_brightness_level"));
        for (String panel : new String[] {"panel0-backlight", "panel1-backlight"}) {
            text.append(", ").append(panel).append(' ');
            try {
                String value = new String(java.nio.file.Files.readAllBytes(java.nio.file.Paths.get("/sys/class/backlight/" + panel + "/brightness")),
                        java.nio.charset.StandardCharsets.UTF_8).trim();
                text.append(PLAIN.matcher(value).matches() ? value : "(left out)");
            } catch (java.io.IOException | RuntimeException closed) {
                text.append("not readable");
            }
        }
        text.append('\n');
    }

    /** Why a keyboard stays away: Android hides it while it believes that a real one is there. */
    private static void keyboard(Activity activity, StringBuilder text) {
        android.content.res.Configuration now = activity.getResources().getConfiguration();
        text.append("Cartigan keyboard: ").append(new String[] {"off", "on, another one is chosen", "in use"}[Keyboard.state(activity)])
                .append(Keyboard.runs() ? ", running" : ", not running").append('\n');
        text.append("Real keyboard: kind ").append(now.keyboard).append(", hidden ").append(now.hardKeyboardHidden)
                .append(", show the other one anyway ")
                .append(anyway(activity)).append('\n');
        for (int id : android.view.InputDevice.getDeviceIds()) {
            android.view.InputDevice device = android.view.InputDevice.getDevice(id);
            if (device == null || device.isVirtual() || device.isExternal()) continue;
            text.append("  Built in: ").append(device.getName()).append(", keyboard ").append(device.getKeyboardType())
                    .append(", sources ").append(Integer.toHexString(device.getSources())).append('\n');
        }
    }

    private static String anyway(Context context) {
        try {
            return String.valueOf(Settings.Secure.getInt(context.getContentResolver(), "show_ime_with_hard_keyboard", -1));
        } catch (RuntimeException hidden) {
            return "hidden";
        }
    }

    private static long build(Context context) {
        try {
            return context.getPackageManager().getPackageInfo(context.getPackageName(), 0).getLongVersionCode();
        } catch (android.content.pm.PackageManager.NameNotFoundException never) {
            return 0;
        }
    }

    static String version(Context context) {
        try {
            return context.getPackageManager().getPackageInfo(context.getPackageName(), 0).versionName;
        } catch (android.content.pm.PackageManager.NameNotFoundException never) {
            return "unknown";
        }
    }

    private static void table(Context context, String table, StringBuilder text) {
        text.append("\nSettings, ").append(table).append(":\n");
        try (Cursor rows = context.getContentResolver().query(Uri.parse("content://settings/" + table), new String[] {"name", "value"}, null, null, "name")) {
            while (rows != null && rows.moveToNext()) {
                String name = rows.getString(0), value = rows.getString(1);
                if (name == null) continue;
                String plainName = name.toLowerCase(Locale.ROOT);
                if (!PARTS.matcher(plainName).find() || OTHERS.matcher(plainName).find()) continue;
                boolean plain = value != null && PLAIN.matcher(value).matches();
                text.append("  ").append(name).append(" = ").append(plain ? value : "(left out)").append('\n');
            }
        } catch (RuntimeException refused) {
            text.append("  Android doesn't show this list.\n");
        }
    }
}
