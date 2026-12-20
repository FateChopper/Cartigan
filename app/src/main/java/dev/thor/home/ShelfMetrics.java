package dev.thor.home;

/** Keep the title readable before allocating space for decorative art. */
final class ShelfMetrics {
    final boolean narrow, shortScreen, prompt;
    final int cover, titleLines, margin, inset, headerKey, backKey;

    ShelfMetrics(int width, int height, float fontScale) {
        float scale = Math.max(1f,fontScale);
        narrow = width/scale < 420;
        shortScreen = height/scale < 290;
        prompt = !narrow && width >= 420;
        margin = narrow || shortScreen ? 6 : Math.max(12,(width-1080)/2);
        inset = narrow ? 9 : 12;
        cover = width/scale < 240 ? 0 : narrow || shortScreen ? 40 : height >= 440 ? 58 : 48;
        titleLines = shortScreen ? 1 : 2;
        headerKey = narrow ? 48 : 56;
        backKey = narrow ? 48 : Math.round(88*scale);
    }
}

