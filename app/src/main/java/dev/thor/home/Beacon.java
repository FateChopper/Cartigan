package dev.thor.home;

import android.graphics.Canvas;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.Shader;

/** Original fallback for Spotlight. The scene uses a 424 by 300 design grid. */
final class Beacon {
    private static Path shape(int... points) {
        Path path = new Path();
        path.moveTo(points[0], points[1]);
        for (int i = 2; i < points.length; i += 2) path.lineTo(points[i], points[i + 1]);
        path.close();
        return path;
    }

    private static final Path FAR_PEAKS = shape(0, 120, 56, 96, 99, 124, 138, 136, 156, 132, 179, 138, 221, 109,
            244, 120, 271, 106, 333, 134, 424, 114, 495, 75, 600, 120, 1064, 120,
            1064, 152, -640, 152, -640, 99, -38, 74);
    private static final Path SHADOWS = shape(0, 102, 18, 106, 76, 131, 101, 133, 127, 145, 205, 145, 246, 128,
            257, 130, 287, 110, 302, 115, 424, 76, 538, 109, 678, 83, 1064, 85,
            1064, 151, -640, 151, -640, 120, -65, 75);
    private static final Path DISTANT_SHORE = shape(0, 122, 51, 137, 80, 139, 127, 152, -640, 152, -640, 80, -100, 74);
    private static final Path CAPE = shape(220, 169, 252, 156, 269, 134, 299, 125, 336, 121, 365, 106, 380, 103,
            424, 83, 457, 98, 628, 61, 1064, 92, 1064, 300, 255, 300, 269, 205);
    private static final Path TURF = shape(244, 160, 269, 134, 306, 121, 336, 121, 365, 106, 380, 103, 424, 83,
            457, 98, 628, 61, 1064, 92, 1064, 127, 468, 134, 424, 109, 385, 116,
            363, 125, 324, 129, 307, 137, 276, 141, 266, 154);
    private static final Path CLIFF = shape(0, 139, 39, 151, 68, 169, 103, 178, 127, 199, 163, 208, 232, 204,
            283, 181, 337, 165, 405, 120, 424, 119, 503, 154, 567, 109, 665, 85,
            1064, 38, 1064, 300, -640, 300, -640, 56, -163, 136, -48, 113);
    private static final Path LIGHT = shape(304, 74, 188, 74, 185, 98, 304, 80);
    private static final Path TOWER = shape(301, 81, 317, 81, 325, 126, 293, 130);
    private static final Path FACADE = shape(310, 81, 317, 81, 325, 126, 313, 128);
    private static final Path BAND = shape(298, 98, 320, 96, 322, 107, 296, 109);
    private static final Path ROOF = shape(296, 70, 309, 61, 322, 70);
    private static final Path CABIN = shape(324, 113, 330, 105, 345, 105, 353, 113);
    private static final Path PINE_0 = shape(363, 88, 369, 105, 366, 105, 372, 113, 354, 113, 360, 105, 357, 105);
    private static final Path PINE_1 = shape(382, 69, 392, 97, 387, 97, 395, 110, 369, 110, 377, 97, 372, 97);
    private static final Path PINE_2 = shape(398, 79, 404, 95, 401, 95, 407, 103, 389, 103, 395, 95, 392, 95);
    private static final Path PINE_3 = shape(21, 108, 32, 140, 26, 140, 35, 155, 7, 155, 16, 140, 10, 140);
    private static final Path PINE_4 = shape(43, 129, 51, 151, 47, 151, 54, 162, 32, 162, 39, 151, 35, 151);
    private static final Path PINE_5 = shape(65, 147, 70, 163, 67, 163, 73, 170, 57, 170, 63, 163, 60, 163);
    private static final Path PINE_6 = shape(405, 117, 419, 156, 412, 156, 422, 175, 388, 175, 398, 156, 391, 156);
    private static final Path PINE_7 = shape(370, 147, 377, 166, 373, 166, 380, 175, 360, 175, 367, 166, 363, 166);

    static void draw(Canvas c, Paint paint, float width, float room, int accent, boolean night) {
        c.save();
        float unit = Math.min(width / 424f, room / 300f);
        c.translate((width - 424 * unit) / 2, (room - 300 * unit) / 2);
        c.scale(unit, unit);
        final int zenith = night ? 0xff0e143f : 0xff315ca6;
        final int horizon = night ? 0xff695aba : 0xffffc593;
        final int sun = night ? 0xffd8fcff : 0xfffff1bd;
        final int ridge = night ? 0xff514781 : 0xffa16989;
        final int island = night ? 0xff2b365e : 0xff58587f;
        final int lake = night ? 0xff8699ec : 0xffffe0ab;
        final int depth = night ? 0xff214677 : 0xff347396;
        final int roof = night ? 0xfff57361 : 0xffc43f41;
        final int wall = night ? 0xffd7e4fb : 0xfffff1d5;

        // Twilight sky, halo and drift clouds
        paint.setColor(zenith); c.drawRoundRect(-640, -600, 1064, 0, 0, 0, paint);
        paint.setShader(new LinearGradient(0, 0, 0, 145, zenith, horizon, Shader.TileMode.CLAMP));
        c.drawRect(-640, 0, 1064, 145, paint);
        paint.setShader(null);
        paint.setColor(0x21fff9da); c.drawCircle(156, 114, 62f, paint);
        paint.setColor(0x21fff9da); c.drawCircle(156, 114, 47f, paint);
        paint.setColor(0x21fff9da); c.drawCircle(156, 114, 36f, paint);
        paint.setColor(sun); c.drawCircle(156, 114, 28f, paint);
        paint.setColor(0xcfffffff); c.drawCircle(55, 69, 1f, paint);
        paint.setColor(0xcfffffff); c.drawCircle(82, 47, 0.8f, paint);
        paint.setColor(0xcfffffff); c.drawCircle(144, 56, 1.1f, paint);
        paint.setColor(0xcfffffff); c.drawCircle(202, 40, 0.9f, paint);
        paint.setColor(0xcfffffff); c.drawCircle(239, 79, 0.9f, paint);
        paint.setColor(0xcfffffff); c.drawCircle(271, 49, 1.2f, paint);
        paint.setColor(0xcfffffff); c.drawCircle(373, 70, 0.9f, paint);
        paint.setColor(0xcfffffff); c.drawCircle(404, 54, 0.8f, paint);
        paint.setColor(0xcfffffff); c.drawCircle(214, 63, 1.3f, paint);
        paint.setColor(0x50ffffff); c.drawRoundRect(3, 90, 74, 93, 2, 2, paint);
        paint.setColor(0x50ffffff); c.drawRoundRect(40, 86, 62, 89, 2, 2, paint);
        paint.setColor(0x50ffffff); c.drawRoundRect(68, 96, 95, 99, 2, 2, paint);
        paint.setColor(0x50ffffff); c.drawRoundRect(215, 94, 259, 97, 2, 2, paint);
        paint.setColor(0x50ffffff); c.drawRoundRect(244, 91, 267, 94, 2, 2, paint);
        paint.setColor(0x50ffffff); c.drawRoundRect(367, 86, 429, 89, 2, 2, paint);
        paint.setColor(ridge); c.drawPath(FAR_PEAKS, paint);
        paint.setColor(island); c.drawPath(SHADOWS, paint);

        // Water and broken reflections
        paint.setShader(new LinearGradient(0, 145, 0, 236, lake, depth, Shader.TileMode.CLAMP));
        c.drawRect(-640, 145, 1064, 236, paint);
        paint.setShader(null);
        paint.setColor((accent & 0x00ffffff) | 0x22000000); c.drawRoundRect(-640, 163, 1064, 236, 0, 0, paint);
        paint.setColor(0xbffff4d7); c.drawRoundRect(125, 146, 184, 148, 1, 1, paint);
        paint.setColor(0xbffff4d7); c.drawRoundRect(147, 151, 190, 153, 1, 1, paint);
        paint.setColor(0xbffff4d7); c.drawRoundRect(120, 155, 173, 157, 1, 1, paint);
        paint.setColor(0xbffff4d7); c.drawRoundRect(138, 160, 168, 162, 1, 1, paint);
        paint.setColor(0xbffff4d7); c.drawRoundRect(147, 166, 179, 168, 1, 1, paint);
        paint.setColor(0xbffff4d7); c.drawRoundRect(130, 171, 154, 173, 1, 1, paint);
        paint.setColor(0xbffff4d7); c.drawRoundRect(154, 177, 172, 179, 1, 1, paint);
        paint.setColor(0xbffff4d7); c.drawRoundRect(142, 184, 164, 186, 1, 1, paint);
        paint.setColor(0xbffff4d7); c.drawRoundRect(151, 191, 159, 193, 1, 1, paint);
        paint.setColor(0xff263955); c.drawPath(DISTANT_SHORE, paint);
        paint.setColor(0xff1b3647); c.drawPath(CAPE, paint);
        paint.setColor(accent); c.drawPath(TURF, paint);
        paint.setColor(0x61113248); c.drawPath(TURF, paint);
        paint.setColor(0xff0e253a); c.drawPath(CLIFF, paint);

        // A lantern and its beam above the point
        paint.setColor(0x43fff3c5); c.drawPath(LIGHT, paint);
        paint.setColor(wall); c.drawPath(TOWER, paint);
        paint.setColor(0xff7491af); c.drawPath(FACADE, paint);
        paint.setColor(roof); c.drawPath(BAND, paint);
        paint.setColor(0xff142939); c.drawRoundRect(296, 81, 322, 85, 1, 1, paint);
        paint.setColor(0xff172840); c.drawRoundRect(300, 70, 318, 82, 0, 0, paint);
        paint.setColor(0xfffff1ae); c.drawRoundRect(302, 71, 316, 81, 0, 0, paint);
        paint.setColor(0xffffffff); c.drawRoundRect(304, 73, 309, 79, 0, 0, paint);
        paint.setColor(0xff172840); c.drawRoundRect(308, 57, 310, 66, 0, 0, paint);
        paint.setColor(roof); c.drawPath(ROOF, paint);
        paint.setColor(0xff16283e); c.drawRoundRect(302, 115, 307, 128, 2, 2, paint);
        paint.setColor(0xff172840); c.drawRoundRect(305, 90, 308, 95, 0, 0, paint);
        paint.setColor(0x33ffef9d); c.drawCircle(308, 76, 16f, paint);

        // Trees, cabin and foreground
        paint.setColor(0xffedd6b4); c.drawRoundRect(327, 112, 350, 124, 0, 0, paint);
        paint.setColor(roof); c.drawPath(CABIN, paint);
        paint.setColor(0xff1f3547); c.drawRoundRect(329, 116, 334, 124, 0, 0, paint);
        paint.setColor(0xffffefb6); c.drawRoundRect(339, 116, 346, 120, 0, 0, paint);
        paint.setColor(0xff10283c); c.drawPath(PINE_0, paint);
        paint.setColor(0xff10283c); c.drawPath(PINE_1, paint);
        paint.setColor(0xff10283c); c.drawPath(PINE_2, paint);
        paint.setColor(0xff10283c); c.drawPath(PINE_3, paint);
        paint.setColor(0xff10283c); c.drawPath(PINE_4, paint);
        paint.setColor(0xff10283c); c.drawPath(PINE_5, paint);
        paint.setColor(0xff10283c); c.drawPath(PINE_6, paint);
        paint.setColor(0xff10283c); c.drawPath(PINE_7, paint);
        c.restore();
    }
}
