package dev.thor.home;

import android.content.Context;
import android.content.Intent;
import android.graphics.Bitmap;
import android.graphics.drawable.BitmapDrawable;
import android.graphics.drawable.GradientDrawable;
import android.text.TextUtils;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.widget.BaseAdapter;
import android.widget.GridView;
import android.widget.LinearLayout;
import android.widget.TextView;

import java.util.Collections;
import java.util.List;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.function.Predicate;

/** Installed launcher entries, owned only while the gameplay Apps tab is visible. */
final class PlayApps extends LinearLayout {
    private final PocketApps catalog;
    private final Predicate<Intent> launch;
    private final TextView notice;
    private List<PocketApps.Entry> entries = Collections.emptyList();
    private int ink, face;
    private volatile int epoch;
    private boolean launching;
    private ExecutorService worker;

    PlayApps(Context context, Predicate<Intent> launch) {
        super(context);
        this.launch = launch;
        catalog = new PocketApps(context);
        setOrientation(VERTICAL);
        setClickable(true);
        setPadding(dp(8), dp(6), dp(8), dp(8));
        notice = new TextView(context);
        notice.setGravity(Gravity.CENTER);
        notice.setTypeface(NativeType.round(context));
        notice.setMaxLines(1);
        notice.setAutoSizeTextTypeUniformWithConfiguration(10, 15, 1, android.util.TypedValue.COMPLEX_UNIT_SP);
        addView(notice, -1, dp(36));
        GridView grid = new GridView(context);
        grid.setNumColumns(3);
        grid.setVerticalSpacing(dp(6));
        grid.setHorizontalSpacing(dp(6));
        grid.setAdapter(tiles);
        grid.setOnItemClickListener((parent, view, position, id) -> {
            if (view.getTag() instanceof PocketApps.Entry) open((PocketApps.Entry)view.getTag());
        });
        addView(grid, new LayoutParams(-1, 0, 1f));
    }

    private int dp(int value) { return Math.round(value * getResources().getDisplayMetrics().density); }

    void style(int text, int tile) {
        ink = text;
        face = tile;
        notice.setTextColor(text);
        tiles.notifyDataSetInvalidated();
    }

    private boolean active(int token) {
        return epoch == token && isShown() && getWindowVisibility() == VISIBLE;
    }

    void close() {
        epoch++;
        launching = false;
        if (worker != null) worker.shutdownNow();
        worker = null;
        entries = Collections.emptyList();
        tiles.notifyDataSetInvalidated();
        setVisibility(GONE);
    }

    void showApps() {
        setVisibility(VISIBLE);
        worker = Executors.newSingleThreadExecutor();
        notice.setText("Finding apps…");
        int token = ++epoch;
        worker.execute(() -> {
            List<PocketApps.Entry> result;
            try { result = catalog.list(); }
            catch (RuntimeException denied) { result = Collections.emptyList(); }
            final List<PocketApps.Entry> found = result;
            post(() -> {
                if (!active(token)) return;
                entries = found;
                tiles.notifyDataSetChanged();
                notice.setText(entries.isEmpty() ? "No apps available" : "Open below  ·  Android may pause your game");
            });
        });
    }

    private void open(PocketApps.Entry entry) {
        if (launching || !active(epoch) || !entries.contains(entry)) return;
        launching = true;
        int token = epoch;
        worker.execute(() -> {
            Intent target;
            try { target = catalog.resolve(entry); }
            catch (RuntimeException denied) { target = null; }
            final Intent verified = target;
            post(() -> {
                if (!active(token)) return;
                launching = false;
                if (verified == null || !launch.test(verified))
                    notice.setText("App unavailable on the lower display");
            });
        });
    }

    private final BaseAdapter tiles = new BaseAdapter() {
        public int getCount() { return entries.size(); }
        public PocketApps.Entry getItem(int index) { return entries.get(index); }
        public long getItemId(int index) { return index; }

        public View getView(int index, View recycled, ViewGroup parent) {
            PocketApps.Entry entry = getItem(index);
            TextView cell = recycled instanceof TextView ? (TextView)recycled : new TextView(getContext());
            if (cell.getTag() == entry) return cell;
            cell.setLayoutParams(new GridView.LayoutParams(-1, dp(78)));
            cell.setGravity(Gravity.CENTER);
            cell.setTypeface(NativeType.round(getContext()));
            cell.setSingleLine();
            cell.setEllipsize(TextUtils.TruncateAt.END);
            cell.setTextSize(13);
            cell.setTextColor(ink);
            cell.setPadding(dp(5), dp(7), dp(5), dp(7));
            cell.setCompoundDrawablePadding(dp(3));
            GradientDrawable plate = new GradientDrawable();
            plate.setColor(face);
            plate.setCornerRadius(dp(14));
            cell.setBackground(plate);
            cell.setTag(entry);
            cell.setText(entry.title);
            cell.setCompoundDrawables(null, null, null, null);
            int token = epoch, side = dp(36);
            if (worker == null) return cell;
            worker.execute(() -> {
                if (epoch != token) return;
                Bitmap icon = catalog.icon(entry, side);
                if (icon == null || token != epoch) return;
                post(() -> {
                    if (!active(token) || cell.getTag() != entry) return;
                    BitmapDrawable image = new BitmapDrawable(getResources(), icon);
                    image.setBounds(0, 0, side, side);
                    cell.setCompoundDrawables(null, image, null, null);
                });
            });
            return cell;
        }
    };
}
