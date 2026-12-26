package dev.thor.cartigan;

import android.annotation.TargetApi;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.pm.PackageInfo;
import android.content.pm.PackageInstaller;
import android.content.pm.PackageManager;
import android.content.pm.Signature;
import android.content.pm.SigningInfo;
import java.io.File;
import java.io.FileInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.security.GeneralSecurityException;
import java.security.MessageDigest;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * Finds a newer build when the player asks, and hands it to Android's own installer. A file that
 * isn't whole, isn't Cartigan, isn't newer or is from another maker goes away unopened.
 */
final class Update {
    private static final String DONE = "dev.thor.cartigan.UPDATED";
    /** Early builds, and the place where they will be once they are part of the main branch. */
    private static final List<String> PLACES = List.of(
            "https://raw.githubusercontent.com/FateChopper/Cartigan/claude/project-thread-6ovkhf/downloads/",
            "https://raw.githubusercontent.com/FateChopper/Cartigan/main/downloads/");
    private static final long LARGEST = 200L << 20;

    private final HomeActivity activity;
    private final Runnable settled;
    private volatile String place, name, sum;
    private volatile long size;
    private BroadcastReceiver waiting;

    Update(HomeActivity activity, Runnable settled) {
        this.activity = activity;
        this.settled = settled;
    }

    /** Not on the main thread. */
    void look() {
        boolean answered = false;
        long newest = 0;
        String version = "";
        try {
            newest = own(activity).getLongVersionCode();
            for (String from : PLACES) {
                Web.Answer answer = Web.get(from + "latest.json", "");
                if (answer.status() != 200) continue;
                answered = true;
                JSONObject build = new JSONObject(answer.text());
                String file = build.getString("file"), sha = build.getString("sha256");
                long bytes = build.getLong("size"), code = build.getLong("code");
                boolean sound = file.matches("Cartigan-[0-9A-Za-z.-]+\\.apk") && sha.matches("[0-9a-f]{64}") && bytes > 0 && bytes <= LARGEST;
                if (!sound || code <= newest) continue;
                newest = code;
                version = build.getString("version");
                place = from;
                name = file;
                sum = sha;
                size = bytes;
            }
        } catch (JSONException | PackageManager.NameNotFoundException odd) {
            answered = false;
        }
        if (answered) Native.updateFound(version, (int) (size + 500_000) / 1_000_000, Native.now());
        else Native.updateFailed("The list of builds couldn't be reached.", Native.now());
        settled.run();
    }

    /** Not on the main thread. */
    void get() {
        File file = new File(activity.getCacheDir(), "update.apk");
        String problem;
        try {
            int[] told = {-1};
            String got = Web.file(place + name, file, size, part -> {
                // The last step belongs to the installer.
                int now = Math.min(99, part);
                if (now == told[0]) return;
                told[0] = now;
                Native.updateLoads(now, Native.now());
                settled.run();
            });
            if (got == null) problem = "The new version couldn't be loaded.";
            else if (!got.equals(sum)) problem = "The file wasn't whole, so it is gone again.";
            else problem = refuse(file);
            if (problem == null) {
                install(file);
                Native.updateLoads(100, Native.now());
            }
        } catch (IOException | RuntimeException | PackageManager.NameNotFoundException failed) {
            problem = "Android couldn't take the new version.";
        } finally {
            file.delete();
        }
        if (problem != null) Native.updateFailed(problem, Native.now());
        settled.run();
    }

    private static PackageInfo own(Context context) throws PackageManager.NameNotFoundException {
        return context.getPackageManager().getPackageInfo(context.getPackageName(), PackageManager.GET_SIGNING_CERTIFICATES);
    }

    /** Why this file must not be installed, or null. Android checks the maker once more. */
    private String refuse(File file) throws PackageManager.NameNotFoundException {
        PackageInfo mine = own(activity);
        PackageInfo other = activity.getPackageManager().getPackageArchiveInfo(file.getPath(), PackageManager.GET_SIGNING_CERTIFICATES);
        if (other == null || !mine.packageName.equals(other.packageName)) return "The file isn't Cartigan.";
        if (other.getLongVersionCode() <= mine.getLongVersionCode()) return "The file isn't newer.";
        Set<Signature> makers = makers(mine.signingInfo);
        if (makers.isEmpty() || !makers.equals(makers(other.signingInfo))) return "The file is from another maker.";
        return null;
    }

    private static Set<Signature> makers(SigningInfo info) {
        return info == null || info.getApkContentsSigners() == null ? Set.of() : new HashSet<>(List.of(info.getApkContentsSigners()));
    }

    @TargetApi(33)
    private void install(File file) throws IOException {
        Context app = activity.getApplicationContext();
        PackageInstaller installer = app.getPackageManager().getPackageInstaller();
        PackageInstaller.SessionParams form = new PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL);
        form.setAppPackageName(app.getPackageName());
        form.setSize(file.length());
        int id = installer.createSession(form);
        try (PackageInstaller.Session session = installer.openSession(id)) {
            try (InputStream in = new FileInputStream(file); OutputStream out = session.openWrite("cartigan", 0, file.length())) {
                in.transferTo(out);
                session.fsync(out);
            }
            listen(app);
            int flags = PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_MUTABLE;
            Intent answer = new Intent(DONE).setPackage(app.getPackageName());
            session.commit(PendingIntent.getBroadcast(app, 1, answer, flags).getIntentSender());
        } catch (IOException | RuntimeException failed) {
            try {
                installer.abandonSession(id);
            } catch (RuntimeException gone) {
                // It ended by itself.
            }
            throw failed;
        }
    }

    @TargetApi(33)
    private synchronized void listen(Context app) {
        forget();
        waiting = new BroadcastReceiver() {
            @Override public void onReceive(Context from, Intent intent) {
                int status = intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE);
                if (status == PackageInstaller.STATUS_PENDING_USER_ACTION) {
                    @SuppressWarnings("deprecation") Intent question = intent.getParcelableExtra(Intent.EXTRA_INTENT);
                    if (question != null) activity.startActivity(question);
                    return;
                }
                forget();
                if (status == PackageInstaller.STATUS_SUCCESS) return;
                Native.updateFailed(status == PackageInstaller.STATUS_FAILURE_ABORTED ? "Nothing was installed."
                        : status == PackageInstaller.STATUS_FAILURE_STORAGE ? "There isn't enough free storage."
                        : "Android didn't install the new version.", Native.now());
                settled.run();
            }
        };
        if (android.os.Build.VERSION.SDK_INT >= 33) app.registerReceiver(waiting, new IntentFilter(DONE), Context.RECEIVER_NOT_EXPORTED);
        else app.registerReceiver(waiting, new IntentFilter(DONE));
    }

    synchronized void forget() {
        if (waiting != null) activity.getApplicationContext().unregisterReceiver(waiting);
        waiting = null;
    }

    static String hex(byte[] bytes) {
        StringBuilder text = new StringBuilder();
        for (byte b : bytes) text.append(Character.forDigit(b >> 4 & 15, 16)).append(Character.forDigit(b & 15, 16));
        return text.toString();
    }

    static MessageDigest sums() throws IOException {
        try {
            return MessageDigest.getInstance("SHA-256");
        } catch (GeneralSecurityException missing) {
            throw new IOException(missing);
        }
    }
}
