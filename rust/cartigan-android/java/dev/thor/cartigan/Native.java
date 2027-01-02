package dev.thor.cartigan;

/** Everything the Rust library offers. Any thread may call these unless noted. */
final class Native {
    static final int UP = 0, DOWN = 1, LEFT = 2, RIGHT = 3, A = 4, B = 5, X = 6, Y = 7,
            L1 = 8, R1 = 9, L2 = 10, R2 = 11, START = 12, SELECT = 13, R3 = 14, L3 = 15;

    static { System.loadLibrary("cartigan_android"); }

    private Native() {}

    /** Seconds on a clock that runs until the device restarts, also while it sleeps. */
    static double now() { return android.os.SystemClock.elapsedRealtimeNanos() / 1e9; }

    /** `secrets` is a folder that Android never copies to another device. */
    static native void start(String root, String secrets, int boot, long day, int minute, double now);

    /**
     * These three belong to the drawing thread of one view: 0 is the upper half of Cartigan, 1 the
     * lower one, and 2 has both, on a device with one screen. `view` counts up
     * with every new one, so an old one that still draws does no harm.
     */
    static native String surfaceCreated(int screen, int view);
    static native void surfaceChanged(int screen, int view, int width, int height, float hertz);
    static native void density(float density);
    static native void hinge(boolean present, boolean vertical, boolean halfOpened, boolean separating, boolean occluding, int x, int y, int width, int height);
    static native double draw(int screen, int view, double now);

    /** Whether any screen ever got a picture. */
    static native boolean drawn();
    static native long revision();
    static native void button(int button, boolean down, double now);
    static native void touch(int screen, int phase, float x, float y, double now);
    static native void stick(float x, float y, double now);
    static native void type(int character, double now);
    static native void front(boolean pressed, boolean rebuilt, double now);
    static native void behind();
    static native void sleep(boolean asleep, double now);
    static native boolean wanted(int launch);
    static native void started(int launch, boolean covers);
    static native void letGo();
    static native void checked(int launch, String problem, double now);
    static native void launchFailed(int launch, String reason, double now);
    static native void say(String message, double now);
    static native void picker(boolean open, double now);
    /** The edge that a charger is at, as the player holds the device. */
    static final int PORT_BOTTOM = 0, PORT_RIGHT = 1, PORT_TOP = 2, PORT_LEFT = 3, PORT_BEHIND = 4;

    static native void status(String clock, String date, int battery, boolean charging, long day, int minute, int port, double now);
    /** Android's volumes for media, notifications and the alarm. */
    static native void levels(byte[] levels, byte[] min, byte[] max, String output, double now);
    /** What Device.facts says. */
    static native void device(String facts, double now);
    /** What Reports.facts says. */
    static native void issueFacts(String facts, double now);
    /** Brightness or the time until the screens turn off didn't change. */
    static native void refused(double now);
    static native void toned(boolean worked, double now);
    /** Whether Discord took the game. */
    static native void presenceTold(boolean worked);
    /** These belong to the one thread in DiscordKit.java. `start` is in milliseconds since 1970. */
    static native boolean presence(String game, String system, long start);
    static native void presenceOver();
    /** Returns 1 if the Discord app took the game since the last call, 2 if it refused, or 0. */
    static native int presenceTick();
    static native void presenceClosed();
    /**
     * Asks the game that is followed once. Belongs to the thread in Follow.java. Returns the seconds
     * until the next time, or -1 when there is nothing to follow any more.
     */
    static native double followOnce(double now);
    /** The volume buttons: 1, -1, 0 to mute, or one of the numbers in Levels.java. */
    static native void rocker(int step, double now);
    static final int AYN_OFF = 0, AYN_ON = 1, AYN_PRESSED = 2, AYN_BACK = 3;
    static native void ayn(int state, double now);
    /** An empty text instead of a list means that Android isn't ready yet. */
    static native void notices(boolean allowed, String list, double now);
    /** What another app plays, or an empty text. */
    static native void guest(String row, double now);
    static native void setApps(String[] rows, double now);
    static native void setCores(String app, String[] files);
    /** Packages of emulators that should still hold a waiting game, one `package kept` line each. */
    static native String waiting();
    /** Emulators that Android could see are gone. */
    static native void emulatorsGone(String[] packages, double now);
    static native void manualOpened(int pages, double now);
    static native boolean swapped();
    /** What the player wants on a TV. */
    static final int TV_AUTOMATIC = 0, TV_WHOLE = 1, TV_BOTH = 2;
    static native int tv();
    /** Whether everything is in one picture because of a TV. */
    static native void docked(boolean docked, double now);
    static native String effects();
    static native boolean save();
    static native String backup();
    static native void restore(String backup, double now);
    static native String look();
    /** The unfinished word at the end of a text and then what it could be, one in each line. */
    static native String words(String before);
    static native void openLook(String look, String upper, String lower, double now);
    static native void paper(int screen, String file, double now);
    static native void goBack(boolean undo, double now);
    static native void folders(String[] roms, String[] esDe);
    /** What Folders.cards says. */
    static native void cards(String[] cards, double now);
    /** Both channels in turn, or nothing for a number that no sound has. */
    static native float[] sound(int number);
    /** Fills both channels in turn. Returns whether anything still sounds. */
    static native boolean music(float[] out);
    /** The songs in the chosen folder as a list in JSON, each with the names that songs.rs has. Without a folder, its name is null. */
    static native void songs(String folder, String rows, double now);
    /** Covers that were found since, as an object in JSON with the address of each song. */
    static native void songCovers(String covers, double now);
    /** Whether a game runs. Anything that only takes time waits for its end. */
    static native boolean plays();
    /** How many songs were found so far, or -1 when the search is over without news. */
    static native void songsLooked(int count, double now);
    /** Pictures of the screen as a list in JSON, each with the names that gallery.rs has. `reach` is 1 for no access, 2 for some and 3 for all of them. */
    static native void shots(int reach, String rows, double now);
    /** The file plays, and is `at` seconds into it. */
    static native void songAt(String uri, double at, double seconds, double now);
    /** The file waits at this second of it, because another app needs quiet. */
    static native void songWaits(String uri, double at);
    static native void songEnded(String uri, double now);
    static native void songFailed(String uri, double now);
    /** The address that looks for an album at MusicBrainz, or null if its name or artist is missing. */
    static native String albumQuestion(String artist, String album);
    /** Where the cover can be, one address in each line. Empty if no answer is surely this album. */
    static native String albumCovers(String answer, String artist, String album);
    /** Another app has the speakers for good. */
    static native void musicLost(double now);
    /** Something else still sounds, so the music gives up. `alone` if surely no app plays music or a video. */
    static native void musicHeld(boolean alone, double now);
    /** That is silent now. */
    static native void musicFree(double now);
    /** A button on the headphones, by its number in Remote.java. */
    static native void musicKey(int key, double now);
    /** What plays or rests, as JSON, or null while a game has the speakers. */
    static native String heard(double now);
    static native boolean saveAccount();
    static native void widgetsGone();
    /** A newer build and its size in megabytes. Without a version there is none. */
    static native void updateFound(String version, int size, double now);
    static native void updateLoads(int part, double now);
    static native void updateFailed(String reason, double now);
    /** Where the website on the upper screen is, how much of it is there, and which ways lead on. */
    static native void web(String url, String title, int progress, boolean past, boolean ahead, double now);
    /** The player pressed on a field of it. */
    static native void webField(String kind, String value, double now);
    static native void webEnded(String reason, double now);
    /** It can't be on both screens. */
    static native void webFlat(double now);
    /** A finger is on its close-up, or pressed there. */
    static native void webTouch(boolean pressed, double now);
    /** The names of the widgets on the page. */
    static native void widgets(String[] names, double now);
    /** Key, name, app and package of each widget that can be added. */
    static native void widgetOffers(String[] rows, double now);
    static native void fit(String file, String text, double now);
    static native void answered(int round, int part, int status, String body, double now);
    /** The next piece of a long answer. Returns whether more is wanted. */
    static native boolean leaf(int id, byte[] piece, int size);
    /** An answer for the search for covers and facts. `reading` says how to understand it. */
    static native void fetched(int id, int reading, int status, String body, double now);
    static native boolean saveFinds();
    static native boolean saveKeys();
    static native void paste(String text, double now);
    static native String path(String document);
    static native String nextPicture();
    static native void putPicture(String key, int width, int height, byte[] pixels);
    static final int KEPT = 0, REPLACED = 1;
    /** Tells whether the library was replaced. Any other answer means that a newer scan took over. */
    static native int scan(Folders folders, String[] trees, double now, long date);
}
