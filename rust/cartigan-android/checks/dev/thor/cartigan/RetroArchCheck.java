package dev.thor.cartigan;

/** Tries the links that RetroArch.java writes for the version from the Play Store. Run it like ClocksCheck. */
final class RetroArchCheck {
    private static final String PROVIDER = "content://com.android.externalstorage.documents/tree/", START = "saf://content:%2F%2Fcom.android.externalstorage.documents%2Ftree%2F";

    public static void main(String[] none) {
        is(RetroArch.link(PROVIDER + "primary%3AROMs", "primary:ROMs", "primary:ROMs/snes/Tide Runner (Europe).sfc"),
                START + "primary%253AROMs/snes/Tide Runner (Europe).sfc", "a folder inside");
        is(RetroArch.link(PROVIDER + "12AB-34CD%3A", "12AB-34CD:", "12AB-34CD:psx/Tide.cue"), START + "12AB-34CD%253A/psx/Tide.cue", "a whole card");
        is(RetroArch.link(PROVIDER + "primary%3AMy%20ROMs%2FGB", "primary:My ROMs/GB", "primary:My ROMs/GB/100%.gb"),
                START + "primary%253AMy%2520ROMs%252FGB/100%.gb", "signs that mean something in a link");
        is(RetroArch.link(PROVIDER + "primary%3AROMs", "primary:ROMs", "primary:ROMs2/a.gb"), null, "a folder that starts the same");
        is(RetroArch.link(PROVIDER + "primary%3AROMs", "primary:ROMs", "primary:ROMs"), null, "the folder itself");
        System.out.println("ok");
    }

    private static void is(String is, String wanted, String what) {
        if (!java.util.Objects.equals(is, wanted)) throw new AssertionError(what + ": " + is);
    }
}
