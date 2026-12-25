package dev.thor.cartigan.below;

import android.content.ContentProvider;
import android.content.ContentValues;
import android.content.Context;
import android.content.pm.PackageManager;
import android.database.Cursor;
import android.net.Uri;
import android.os.Binder;
import android.os.Bundle;
import android.os.Process;
import android.provider.Settings;

/** Takes one number from Cartigan, from 0 to 15, and gives it to the Thor. */
public final class Volume extends ContentProvider {
    @Override public Bundle call(String method, String arg, Bundle extras) {
        Context context = getContext();
        // Only for an app that is signed with the same key.
        if (context == null || context.getPackageManager().checkSignatures(Binder.getCallingUid(), Process.myUid())
                != PackageManager.SIGNATURE_MATCH) throw new SecurityException();
        Bundle answer = new Bundle();
        int level = extras == null ? -1 : extras.getInt("level", -1);
        if (!"set".equals(method) || level < 0 || level > 15) return answer;
        long own = Binder.clearCallingIdentity();
        try {
            answer.putBoolean("done", Settings.System.putInt(context.getContentResolver(), "secondary_screen_volume_level", level));
        } catch (RuntimeException refused) {
            // The answer says so.
        } finally {
            Binder.restoreCallingIdentity(own);
        }
        return answer;
    }

    @Override public boolean onCreate() { return true; }
    @Override public Cursor query(Uri uri, String[] columns, String where, String[] values, String order) { return null; }
    @Override public String getType(Uri uri) { return null; }
    @Override public Uri insert(Uri uri, ContentValues values) { return null; }
    @Override public int delete(Uri uri, String where, String[] values) { return 0; }
    @Override public int update(Uri uri, ContentValues values, String where, String[] with) { return 0; }
}
