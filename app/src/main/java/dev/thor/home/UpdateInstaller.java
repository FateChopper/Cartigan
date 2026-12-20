package dev.thor.home;

import android.app.Activity;
import android.content.ContentProvider;
import android.content.ContentValues;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ActivityInfo;
import android.content.pm.PackageInfo;
import android.content.pm.PackageManager;
import android.content.pm.ResolveInfo;
import android.content.pm.Signature;
import android.database.Cursor;
import android.database.MatrixCursor;
import android.net.Uri;
import android.os.ParcelFileDescriptor;
import android.provider.OpenableColumns;
import android.provider.Settings;

import java.io.File;
import java.io.FileInputStream;
import java.io.FileNotFoundException;
import java.io.IOException;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.UUID;

/** Hands one verified APK to the system installer, with a temporary read grant. */
public final class UpdateInstaller extends ContentProvider {
    static final int PERMISSION_REQUEST = 8421, INSTALL_REQUEST = 8422;
    private static final String NAME = "cartigan-update.apk";
    private static final String MIME = "application/vnd.android.package-archive";
    private static final String[] COLUMNS = {OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE};

    /** Only fixed, app-authored rejection reasons may be shown in the update menu. */
    static final class Rejected extends IOException {
        private Rejected(String message) { super(message); }
    }

    // The provider and the installer request live in the same app process.
    // Process death invalidates every grant instead of trusting a stale file.
    private static volatile Ticket ticket;
    private static final class Ticket {
        final int revision;
        final Uri uri;
        final long size;
        final byte[] digest;
        Ticket(Context c, int revision, long size, byte[] digest) {
            this.revision = revision;
            this.size = size;
            this.digest = digest;
            uri = new Uri.Builder().scheme("content").authority(c.getPackageName() + ".update")
                    .appendPath(UUID.randomUUID().toString()).appendPath(NAME).build();
        }
    }

    static File file(Context c) {
        return new File(c.getCacheDir(), NAME);
    }

    private static byte[] hash(FileInputStream input) throws IOException {
        try {
            MessageDigest md = MessageDigest.getInstance("SHA-256");
            byte[] block = new byte[32768];
            for (int n; (n = input.read(block)) != -1;) md.update(block, 0, n);
            return md.digest();
        } catch (NoSuchAlgorithmException e) {
            throw new IOException("SHA-256 is unavailable.", e);
        }
    }

    // This distribution uses a single signer. Do not accept past certificates,
    // a different signing line, or an APK with an additional signer.
    private static Signature signer(PackageInfo app) throws Rejected {
        Signature[] signatures = app.signingInfo == null ? null : app.signingInfo.getApkContentsSigners();
        if (signatures == null || signatures.length != 1 || signatures[0] == null) {
            throw new Rejected("Expected one Cartigan signing certificate.");
        }
        return signatures[0];
    }

    /** Invoke on the download worker, after checking the release asset digest. */
    static void verify(Context c, File candidate, int revision) throws IOException {
        verify(c, candidate, revision, null);
    }

    static void verify(Context c, File candidate, int revision, String expectedVersionName) throws IOException {
        revoke(c);
        File expected = new File(c.getCacheDir().getCanonicalFile(), NAME);
        if (!candidate.getCanonicalFile().equals(expected) || !candidate.isFile() || candidate.length() == 0) {
            throw new IOException("The Cartigan download is missing.");
        }
        PackageManager pm = c.getPackageManager();
        try {
            PackageInfo current = pm.getPackageInfo(c.getPackageName(), PackageManager.GET_SIGNING_CERTIFICATES);
            PackageInfo next = pm.getPackageArchiveInfo(expected.getPath(), PackageManager.GET_SIGNING_CERTIFICATES);
            if (next == null) throw new Rejected("Android could not read this APK. Download it again.");
            if (!c.getPackageName().equals(next.packageName)) {
                throw new Rejected("This APK is for another app or a different Cartigan edition.");
            }
            if (revision < 1 || next.getLongVersionCode() != revision + 21L
                    || next.getLongVersionCode() <= current.getLongVersionCode()
                    || (expectedVersionName != null && !expectedVersionName.equals(next.versionName))) {
                throw new Rejected("The APK version does not match a newer Cartigan release.");
            }
            if (!signer(current).equals(signer(next))) {
                throw new Rejected("This update was signed with a different key.");
            }
            byte[] digest;
            try (FileInputStream input = new FileInputStream(expected)) {
                digest = hash(input);
            }
            ticket = new Ticket(c, revision, expected.length(), digest);
        } catch (PackageManager.NameNotFoundException | RuntimeException ex) {
            throw new IOException("Android could not verify the Cartigan update.", ex);
        }
    }

    static boolean allowed(Context c) {
        return c.getPackageManager().canRequestPackageInstalls();
    }

    // Cheap availability check for the UI. openFile still verifies every byte.
    private static Ticket available(Context c, int revision) {
        Ticket t = ticket;
        if (t == null || t.revision != revision) return null;
        try {
            File apk = file(c);
            return apk.isFile() && apk.length() == t.size ? t : null;
        } catch (RuntimeException unavailable) {
            return null;
        }
    }

    static boolean reusable(Context c, int revision) {
        return available(c, revision) != null;
    }

    /** A cancelled installer must lose its grant before the next explicit attempt. */
    static boolean renew(Context c, int revision) {
        Ticket previous = available(c, revision);
        revoke(c);
        if (previous == null) return false;
        // Never rebuild the trusted digest from a possibly replaced cache file.
        ticket = new Ticket(c, revision, previous.size, previous.digest);
        return true;
    }

    static void permission(Activity a) throws IOException {
        Intent settings = new Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                Uri.fromParts("package", a.getPackageName(), null));
        try {
            a.startActivityForResult(settings, PERMISSION_REQUEST);
        } catch (RuntimeException ex) {
            throw new IOException("Open Android settings to allow installs from Cartigan.", ex);
        }
    }

    /** Only after the user requests installation. Android owns the confirmation. */
    static void install(Activity a, int revision) throws IOException {
        Ticket t = available(a, revision);
        if (t == null) {
            throw new IOException("Download the update again before installing.");
        }
        if (!allowed(a)) throw new IOException("Android has not allowed installs from Cartigan.");
        Intent view = new Intent(Intent.ACTION_VIEW).setDataAndType(t.uri, MIME)
                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                .putExtra(Intent.EXTRA_RETURN_RESULT, true);
        PackageManager pm = a.getPackageManager();
        try {
            int flags = PackageManager.MATCH_DEFAULT_ONLY | PackageManager.MATCH_SYSTEM_ONLY;
            for (ResolveInfo match : pm.queryIntentActivities(view, flags)) {
                ActivityInfo handler = match.activityInfo;
                if (handler == null || !handler.exported || pm.checkPermission("android.permission.INSTALL_PACKAGES",
                        handler.packageName) != PackageManager.PERMISSION_GRANTED) continue;
                view.setClassName(handler.packageName, handler.name);
                a.startActivityForResult(view, INSTALL_REQUEST);
                return;
            }
        } catch (RuntimeException ex) {
            throw new IOException("Android could not open its installer.", ex);
        }
        throw new IOException("Android's system installer is unavailable.");
    }

    private static void revoke(Context c) {
        Ticket old = ticket;
        ticket = null;
        if (old != null) {
            try {
                c.revokeUriPermission(old.uri, Intent.FLAG_GRANT_READ_URI_PERMISSION);
            } catch (RuntimeException ignored) {
                // The ticket is already invalid, including if the grant expired.
            }
        }
    }

    static void clear(Context c) {
        revoke(c);
        file(c).delete();
    }

    private static Ticket match(Uri uri) {
        Ticket t = ticket;
        return t != null && t.uri.equals(uri) ? t : null;
    }

    @Override public boolean onCreate() { return true; }
    @Override public String getType(Uri uri) { return match(uri) == null ? null : MIME; }

    @Override public Cursor query(Uri uri, String[] projection, String where, String[] args, String sort) {
        Ticket t = match(uri);
        if (t == null) return null;
        String[] columns = projection == null ? COLUMNS : projection;
        MatrixCursor out = new MatrixCursor(columns, 1);
        MatrixCursor.RowBuilder row = out.newRow();
        for (String column : columns) {
            if (OpenableColumns.DISPLAY_NAME.equals(column)) row.add(NAME);
            else if (OpenableColumns.SIZE.equals(column)) row.add(t.size);
            else row.add(null);
        }
        return out;
    }

    @Override public ParcelFileDescriptor openFile(Uri uri, String mode) throws FileNotFoundException {
        Ticket t = match(uri);
        if (t == null || !"r".equals(mode)) throw new FileNotFoundException("No update grant.");
        // Recheck the exact descriptor we hand to Android, even if the private
        // cache entry was removed or replaced while the permission UI was open.
        try (FileInputStream in = new FileInputStream(file(getContext()))) {
            if (MessageDigest.isEqual(t.digest, hash(in)) && t == ticket) {
                in.getChannel().position(0);
                return ParcelFileDescriptor.dup(in.getFD());
            }
        } catch (IOException ignored) {
            // Do not expose private filesystem paths to a caller.
        }
        throw new FileNotFoundException("Update expired. Download it again.");
    }

    @Override public Uri insert(Uri uri, ContentValues values) { throw new UnsupportedOperationException(); }
    @Override public int update(Uri uri, ContentValues values, String where, String[] args) { throw new UnsupportedOperationException(); }
    @Override public int delete(Uri uri, String where, String[] args) { throw new UnsupportedOperationException(); }
}
