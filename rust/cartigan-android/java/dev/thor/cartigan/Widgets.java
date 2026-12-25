package dev.thor.cartigan;

import android.app.Activity;
import android.appwidget.AppWidgetHost;
import android.appwidget.AppWidgetHostView;
import android.appwidget.AppWidgetManager;
import android.appwidget.AppWidgetProviderInfo;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.os.Bundle;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import java.text.Collator;
import java.util.ArrayList;
import java.util.List;
import org.json.JSONArray;
import org.json.JSONException;

/**
 * Widgets of other apps, over the room that Cartigan leaves for them on the lower screen. Android
 * draws them, so Cartigan never sees what is in them. Everything here runs on the main thread.
 */
final class Widgets {
    static final int BIND = 20, CONFIGURE = 21;
    private static final int HOST = 1;
    private final Activity activity;
    private final Runnable changed;
    private final AppWidgetManager manager;
    private final AppWidgetHost host;
    private final SharedPreferences kept;
    /** In the order in which the player added them. */
    private final List<Integer> ids = new ArrayList<>();
    private View shown;
    /** The one that waits for Android's question or for its own settings. */
    private int waiting = AppWidgetManager.INVALID_APPWIDGET_ID;

    Widgets(Activity activity, Runnable changed) {
        this.activity = activity;
        this.changed = changed;
        manager = AppWidgetManager.getInstance(activity);
        host = new AppWidgetHost(activity.getApplicationContext(), HOST);
        kept = activity.getSharedPreferences("widgets", Context.MODE_PRIVATE);
        try {
            JSONArray list = new JSONArray(kept.getString("ids", "[]"));
            for (int i = 0; i < list.length(); i++) ids.add(list.getInt(i));
        } catch (JSONException broken) {
            // The page starts empty.
        }
        // Android can close Cartigan while its question or the widget's own page is open.
        waiting = kept.getInt("waiting", waiting);
        // What was asked for but never added.
        for (int id : host.getAppWidgetIds()) if (id != waiting && !ids.contains(id)) host.deleteAppWidgetId(id);
        tell();
    }

    /** Whether they are on the screen, and none of them asks for something. */
    boolean used() {
        return shown != null && waiting == AppWidgetManager.INVALID_APPWIDGET_ID;
    }

    private void await(int id) {
        waiting = id;
        kept.edit().putInt("waiting", id).apply();
    }

    /** The names of those on the page. An app that is away for a while, on a card, keeps its place. */
    private void tell() {
        List<String> names = new ArrayList<>();
        for (int id : ids) {
            AppWidgetProviderInfo info = manager.getAppWidgetInfo(id);
            names.add(info == null ? "Its app is away" : info.loadLabel(activity.getPackageManager()));
        }
        kept.edit().putString("ids", new JSONArray(ids).toString()).apply();
        Native.widgets(names.toArray(new String[0]), Native.now());
        changed.run();
    }

    /** What every app offers: its key, name, app and package in turn. */
    void offers() {
        PackageManager packages = activity.getPackageManager();
        List<String[]> all = new ArrayList<>();
        for (AppWidgetProviderInfo info : manager.getInstalledProviders()) {
            if ((info.widgetCategory & AppWidgetProviderInfo.WIDGET_CATEGORY_HOME_SCREEN) == 0) continue;
            String name = info.provider.getPackageName(), app = name;
            try {
                app = packages.getApplicationInfo(name, 0).loadLabel(packages).toString();
            } catch (PackageManager.NameNotFoundException gone) {
                // Its package name has to do.
            }
            all.add(new String[] {info.provider.flattenToString(), info.loadLabel(packages), app, name});
        }
        Collator order = Collator.getInstance();
        all.sort((a, b) -> {
            int apps = order.compare(a[2], b[2]);
            return apps != 0 ? apps : order.compare(a[1], b[1]);
        });
        List<String> rows = new ArrayList<>();
        for (String[] row : all) rows.addAll(List.of(row));
        Native.widgetOffers(rows.toArray(new String[0]), Native.now());
        if (all.isEmpty()) Native.say("Your apps offer no widgets.", Native.now());
        changed.run();
    }

    void add(String key) {
        ComponentName provider = ComponentName.unflattenFromString(key);
        if (provider == null) return;
        drop();
        await(host.allocateAppWidgetId());
        if (manager.bindAppWidgetIdIfAllowed(waiting, provider)) {
            configure();
            return;
        }
        ask(new Intent(AppWidgetManager.ACTION_APPWIDGET_BIND)
                .putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, waiting)
                .putExtra(AppWidgetManager.EXTRA_APPWIDGET_PROVIDER, provider), BIND);
    }

    private void ask(Intent intent, int request) {
        try {
            activity.startActivityForResult(intent, request);
        } catch (RuntimeException unavailable) {
            fail();
        }
    }

    /** Some widgets have settings of their own that come first. */
    private void configure() {
        AppWidgetProviderInfo info = manager.getAppWidgetInfo(waiting);
        if (info == null) {
            fail();
        } else if (info.configure == null || optional(info)) {
            finish();
        } else {
            try {
                host.startAppWidgetConfigureActivityForResult(activity, waiting, 0, CONFIGURE, null);
            } catch (RuntimeException unavailable) {
                fail();
            }
        }
    }

    private static boolean optional(AppWidgetProviderInfo info) {
        int both = AppWidgetProviderInfo.WIDGET_FEATURE_CONFIGURATION_OPTIONAL | AppWidgetProviderInfo.WIDGET_FEATURE_RECONFIGURABLE;
        return (info.widgetFeatures & both) == both;
    }

    /** The answer to one of the two questions. */
    void answered(int request, boolean yes) {
        if (waiting == AppWidgetManager.INVALID_APPWIDGET_ID) return;
        if (!yes) {
            drop();
        } else if (request == BIND) {
            configure();
        } else {
            finish();
        }
    }

    private void finish() {
        ids.add(waiting);
        await(AppWidgetManager.INVALID_APPWIDGET_ID);
        rebuild();
        tell();
    }

    private void fail() {
        drop();
        Native.say("That widget can't be added here.", Native.now());
        changed.run();
    }

    private void drop() {
        if (waiting != AppWidgetManager.INVALID_APPWIDGET_ID) host.deleteAppWidgetId(waiting);
        await(AppWidgetManager.INVALID_APPWIDGET_ID);
    }

    void remove(int place) {
        if (place < 0 || place >= ids.size()) return;
        host.deleteAppWidgetId(ids.remove(place));
        rebuild();
        tell();
    }

    private ScreenView below;
    private JSONArray room;

    /** Shows them over a part of this view, given in shares of its size. */
    void show(ScreenView below, JSONArray room) {
        hide();
        this.below = below;
        this.room = room;
        if (below == null || room == null || ids.isEmpty()) return;
        ViewGroup root = below.getRootView().findViewById(android.R.id.content);
        if (root == null) return;
        if (below.getWidth() == 0) {
            // A new window has not measured it yet.
            below.postDelayed(() -> {
                if (this.below == below && shown == null) show(below, room);
            }, 100);
            return;
        }
        int[] at = new int[2], origin = new int[2];
        below.getLocationInWindow(at);
        root.getLocationInWindow(origin);
        int left = at[0] - origin[0] + (int) (room.optDouble(0) * below.getWidth());
        int top = at[1] - origin[1] + (int) (room.optDouble(1) * below.getHeight());
        int wide = (int) (room.optDouble(2) * below.getWidth()), high = (int) (room.optDouble(3) * below.getHeight());
        FrameLayout.LayoutParams place = new FrameLayout.LayoutParams(wide, high, Gravity.TOP | Gravity.LEFT);
        place.setMargins(left, top, 0, 0);
        shown = page(below.getContext(), wide, high);
        shown.setAlpha(0);
        root.addView(shown, place);
        shown.animate().alpha(1).setDuration(180);
        host.startListening();
    }

    /** The view below them has another place now. */
    void moved() {
        rebuild();
    }

    private void rebuild() {
        if (room != null) show(below, room);
    }

    void hide() {
        room = null;
        below = null;
        if (shown == null) return;
        ((ViewGroup) shown.getParent()).removeView(shown);
        shown = null;
        host.stopListening();
    }

    /** Rows with one wide widget or two narrow ones, as tall as they want to be. */
    private View page(Context context, int wide, int high) {
        float dp = context.getResources().getDisplayMetrics().density;
        int gap = Math.round(8 * dp), half = (wide - 3 * gap) / 2;
        LinearLayout rows = new LinearLayout(context);
        rows.setOrientation(LinearLayout.VERTICAL);
        rows.setPadding(gap, gap, gap, 0);
        LinearLayout open = null;
        int tall = 0;
        for (int id : ids) {
            AppWidgetProviderInfo info = manager.getAppWidgetInfo(id);
            if (info == null) continue;
            boolean narrow = info.minWidth <= half;
            int width = narrow ? half : wide - 2 * gap;
            int height = Math.max(Math.round(72 * dp), Math.min(info.minHeight, high - 2 * gap));
            AppWidgetHostView view = host.createView(context, id, info);
            view.setPadding(0, 0, 0, 0);
            Bundle size = new Bundle();
            int w = Math.round(width / dp), h = Math.round(height / dp);
            size.putInt(AppWidgetManager.OPTION_APPWIDGET_MIN_WIDTH, w);
            size.putInt(AppWidgetManager.OPTION_APPWIDGET_MAX_WIDTH, w);
            size.putInt(AppWidgetManager.OPTION_APPWIDGET_MIN_HEIGHT, h);
            size.putInt(AppWidgetManager.OPTION_APPWIDGET_MAX_HEIGHT, h);
            manager.updateAppWidgetOptions(id, size);
            boolean joins = narrow && open != null;
            if (!joins) {
                LinearLayout row = new LinearLayout(context);
                LinearLayout.LayoutParams line = new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, height);
                line.bottomMargin = gap;
                rows.addView(row, line);
                tall = height;
                open = row;
            } else if (height > tall) {
                open.getLayoutParams().height = height;
            }
            LinearLayout.LayoutParams own = new LinearLayout.LayoutParams(width, height);
            if (joins) own.leftMargin = gap;
            open.addView(view, own);
            if (joins || !narrow) open = null;
        }
        ScrollView page = new ScrollView(context);
        page.setVerticalScrollBarEnabled(false);
        page.addView(rows);
        return page;
    }
}
