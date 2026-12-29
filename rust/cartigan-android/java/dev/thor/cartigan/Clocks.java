package dev.thor.cartigan;

import android.annotation.SuppressLint;
import android.content.Context;
import android.content.SharedPreferences;
import android.os.IBinder;
import android.os.Parcel;
import android.os.RemoteException;
import android.os.SystemClock;
import android.provider.Settings;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.DirectoryStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.Collections;
import java.util.Comparator;
import java.util.List;
import java.util.concurrent.Executors;
import java.util.concurrent.ScheduledExecutorService;
import java.util.concurrent.TimeUnit;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * Underclock: a lower top speed for the processor. Linux only lets the system change that. AYN's and
 * Retroid's handhelds have a service that runs a command for any app, and it gets nothing here but
 * one number for each group of cores. That is never more than the group had, and a restart undoes it.
 */
final class Clocks {
    private static final String SERVICE = "PServerBinder";
    private static final Path CORES = Paths.get("/sys/devices/system/cpu/cpufreq");
    /** For each level, the share of the full speed in percent: the smallest cores, and the others. */
    private static final int[][] SHARES = {{100, 100}, {90, 82}, {80, 70}, {70, 58}};
    /** The service takes a command of up to 255 bytes. */
    private static final int MOST = 255;
    /** The device can set its own speed right after a change of its performance mode. */
    private static final long AGAIN = 2500;

    private static final ScheduledExecutorService work = Executors.newSingleThreadScheduledExecutor();
    private static volatile int wanted, refused;

    private Clocks() {}

    /** Cores that share one speed, in kHz. */
    private static final class Group {
        final Path file;
        final int full;
        Group(Path folder, int full) {
            file = folder.resolve("scaling_max_freq");
            this.full = full;
        }
    }

    /** From the slowest to the fastest. */
    private static List<Group> groups() {
        List<Group> all = new ArrayList<>();
        try (DirectoryStream<Path> folders = Files.newDirectoryStream(CORES, "policy[0-9]*")) {
            for (Path folder : folders) {
                int full = number(folder.resolve("cpuinfo_max_freq"));
                if (full > 0) all.add(new Group(folder, full));
            }
        } catch (IOException | java.nio.file.DirectoryIteratorException | SecurityException closed) {
            return Collections.emptyList();
        }
        all.sort(Comparator.comparingInt(group -> group.full));
        return all;
    }

    /** 0 if the file can't be read. */
    private static int number(Path file) {
        try {
            String text = new String(Files.readAllBytes(file), StandardCharsets.UTF_8).trim();
            return text.matches("[0-9]{1,9}") ? Integer.parseInt(text) : 0;
        } catch (IOException | SecurityException closed) {
            return 0;
        }
    }

    @SuppressLint({"PrivateApi", "DiscouragedPrivateApi"})
    private static IBinder service() {
        try {
            Object found = Class.forName("android.os.ServiceManager").getMethod("getService", String.class).invoke(null, SERVICE);
            return found instanceof IBinder && ((IBinder) found).isBinderAlive() ? (IBinder) found : null;
        } catch (ReflectiveOperationException | RuntimeException missing) {
            return null;
        }
    }

    /** Whether the device has such a service. */
    static boolean there() { return service() != null; }

    /** For Rust, see `clocks::Clocks`. Changes nothing. Not on the main thread. */
    static JSONObject look() throws JSONException {
        List<Group> groups = groups();
        JSONObject clocks = new JSONObject();
        if (groups.isEmpty() || !there()) return clocks;
        Group fastest = groups.get(groups.size() - 1);
        return clocks.put("there", true).put("refused", refused)
                .put("now", number(fastest.file) / 1000).put("full", fastest.full / 1000);
    }

    /** For the device report. */
    static void describe(StringBuilder text) {
        text.append("\nUnderclock:\n  Service: ").append(there() ? "there" : "none").append(", level ").append(wanted)
                .append(refused > 0 ? ", refused" : "").append('\n');
        for (Group group : groups()) {
            text.append("  ").append(group.file.getParent().getFileName()).append(": ").append(number(group.file)).append(" of ").append(group.full).append('\n');
        }
    }

    /** `done` runs on another thread, also after the second try. */
    static void set(Context context, int level, Runnable done) {
        Context app = context.getApplicationContext();
        wanted = Math.max(0, Math.min(level, SHARES.length - 1));
        refused = 0;
        Runnable turn = () -> {
            int now = wanted;
            boolean took = apply(app, now);
            if (now == wanted) refused = took ? 0 : now;
            done.run();
        };
        work.execute(turn);
        if (wanted > 0) work.schedule(() -> {
            if (wanted > 0 && refused == 0) turn.run();
        }, AGAIN, TimeUnit.MILLISECONDS);
    }

    private static boolean apply(Context context, int level) {
        SharedPreferences saved = context.getSharedPreferences("clocks", Context.MODE_PRIVATE);
        // After a restart the device has its own speeds again.
        int start = Settings.Global.getInt(context.getContentResolver(), Settings.Global.BOOT_COUNT, 0);
        if (saved.getInt("start", -1) != start) saved.edit().clear().putInt("start", start).commit();
        List<Group> groups = groups();
        boolean all = !groups.isEmpty();
        for (int i = 0; i < groups.size(); i++) all &= limit(saved, groups.get(i), SHARES[level][i == 0 ? 0 : 1], level > 0);
        return all;
    }

    /** Sets the top speed of one group. Without a limit it gets back what it had. */
    private static boolean limit(SharedPreferences saved, Group group, int share, boolean on) {
        String name = group.file.getParent().getFileName().toString();
        int own = saved.getInt(name, 0), ours = saved.getInt(name + "-ours", 0);
        // Never touched, so there is nothing to give back.
        if (!on && own == 0) return true;
        int now = number(group.file);
        if (now == 0) {
            if (!run("chmod a+r " + group.file)) return false;
            now = settle(group, 0);
            if (now == 0) return false;
        }
        own = own(own, ours, now);
        int to = on ? aim(own, group.full, share) : own;
        saved.edit().putInt(name, own).putInt(name + "-ours", to).commit();
        if (now == to) return true;
        if (!run("chmod a+r " + group.file + ";echo " + to + " >" + group.file)) return false;
        int then = settle(group, now);
        // Linux can take the nearest speed that the cores have.
        if (then > to) saved.edit().putInt(name + "-ours", then).commit();
        return !on || then > 0 && then <= to + group.full / 20;
    }

    /** What the group had without Cartigan. More than its limit is what the device chose since. Less can be the heat, and that passes. */
    static int own(int own, int ours, int now) { return own == 0 || now > ours ? now : own; }

    /** Never more than the group had. */
    static int aim(int own, int full, int share) { return Math.min(own, (int) (full * (long) share / 100)); }

    /** Waits until the file says something else than `before`. The service doesn't say when it is through. */
    private static int settle(Group group, int before) {
        int now = number(group.file);
        for (int i = 0; i < 20 && now == before; i++) {
            SystemClock.sleep(50);
            now = number(group.file);
        }
        return now;
    }

    /** Whether the service took the command. It says nothing about what came of it. */
    static boolean run(String command) {
        IBinder service = service();
        if (service == null || command.getBytes(StandardCharsets.UTF_8).length > MOST) return false;
        Parcel ask = Parcel.obtain(), answer = Parcel.obtain();
        try {
            // The second word says that nobody waits for what the command prints.
            ask.writeStringArray(new String[] {command, "0"});
            return service.transact(0, ask, answer, 0);
        } catch (RemoteException | RuntimeException gone) {
            return false;
        } finally {
            ask.recycle();
            answer.recycle();
        }
    }
}
