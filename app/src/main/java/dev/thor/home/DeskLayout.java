package dev.thor.home;

/** Minimum sizes in dp. Text can expand the scrollable rows at larger scales. */
final class DeskLayout {
    final boolean paired, roomy, markers, hints;
    final int gutter, gap, icon, title, tileHeight, itemHeight;

    DeskLayout(int width, int height, float scale) {
        float readable = width / Math.max(1f, scale);
        paired = readable >= 568;
        roomy = readable >= 660 && height >= 400;
        gutter = roomy ? Math.max(16, (width-1080)/2) : 8;
        gap = height >= 440 ? 5 : 3;
        int available = (width-2*gutter)/(paired ? 2 : 1) - 2*gap;
        markers = available >= 240;
        hints = available >= 285 && readable >= 380;
        icon = roomy ? 48 : 36;
        title = roomy ? 19 : 16;
        // Allow three bands on Home and five choices on the keyboard and EQ pages.
        int body = height-84;
        itemHeight = Math.max(56, Math.min(88, body/5-2*gap));
        tileHeight = paired ? Math.max(72, Math.min(150, (body-itemHeight-6*gap)/2))
                            : itemHeight;
    }
}
