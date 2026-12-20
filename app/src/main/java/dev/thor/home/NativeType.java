package dev.thor.home;

import android.content.Context;
import android.content.res.Resources;
import android.graphics.Typeface;

/** Match the bundled Nunito in assets/type.css. The same file contains its OFL license. */
final class NativeType {
    private NativeType() {}
    private static volatile Typeface face;

    // Source builds with aapt2 have no generated Java R class. Get the ID
    // with the installed package name so separate test builds work too.
    static Typeface round(Context context) {
        Typeface cached = face;
        if (cached != null) return cached;
        Resources res = context.getResources();
        int id = res.getIdentifier("nunito_bold", "font", context.getPackageName());
        try {
            cached = id == 0 ? Typeface.DEFAULT_BOLD : res.getFont(id);
        } catch (Resources.NotFoundException unavailable) {
            cached = Typeface.DEFAULT_BOLD;
        }
        face = cached;
        return cached;
    }
}
