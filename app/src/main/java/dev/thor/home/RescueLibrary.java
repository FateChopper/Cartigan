package dev.thor.home;

import android.os.Build;
import android.app.Activity;
import android.app.Dialog;
import android.content.Context;
import android.content.SharedPreferences;
import android.database.Cursor;
import android.graphics.Bitmap;
import android.graphics.Typeface;
import android.net.Uri;
import android.os.Bundle;
import android.os.CancellationSignal;
import android.provider.DocumentsContract;
import android.provider.DocumentsContract.Document;
import android.text.Editable;
import android.text.TextUtils;
import android.text.TextWatcher;
import android.util.LruCache;
import android.view.*;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputMethodManager;
import android.widget.*;
import org.json.*;
import java.nio.charset.StandardCharsets;
import java.util.*;
import java.util.concurrent.*;

/** Single-use, read-only shelf for the recovery panel. Never receives external launch data. */
final class RescueLibrary extends Dialog {
    private final Activity owner;
    private final Storage storage;
    private final SharedPreferences prefs;
    private final String profileTree;
    private Object folder;
    private final ExecutorService worker = Executors.newSingleThreadExecutor();
    private final ExecutorService artwork = Executors.newSingleThreadExecutor();
    private final CancellationSignal querySignal = new CancellationSignal();
    private final LruCache<String,Bitmap> covers = new LruCache<>(16);
    private final ArrayList<String> tabs = new ArrayList<>(Arrays.asList("All games","Recent","Favorites"));
    private List<Game> games = Collections.emptyList(), shown = games;
    private final Rows rows = new Rows();
    private final Set<Integer> pressed = new HashSet<>();
    private int tab, skipped, revision;
    private Confirmation confirmation;

    // Android may rebind the list between DOWN and UP. A row number alone is not stable.
    private static final class Confirmation {
        final int key, device, revision;
        final long downTime;
        final Object target;

        Confirmation(KeyEvent event, int revision, Object target) {
            key = event.getKeyCode();
            device = event.getDeviceId();
            downTime = event.getDownTime();
            this.revision = revision;
            this.target = target;
        }

        boolean matches(KeyEvent event, int version, Object current) {
            return !event.isCanceled() && key == event.getKeyCode() && device == event.getDeviceId()
                    && downTime == event.getDownTime() && revision == version && target == current;
        }
    }
    private String profile = "{}", note = "";
    private volatile boolean closed;
    private boolean opening, ready;
    private ShelfMetrics metrics;
    private TextView section, status;
    private EditText search;
    private PocketSearch editor;
    private ListView list;
    private ConsoleDialog question;

    RescueLibrary(Activity owner) {
        super(owner, android.R.style.Theme_Material_Light_NoActionBar_Fullscreen);
        setOwnerActivity(owner);
        this.owner = owner;
        storage = new Storage(owner, this::receive);
        prefs = owner.getSharedPreferences("thor.storage",Context.MODE_PRIVATE);
        profileTree = prefs.getString("profile",null);
    }
    private int dp(int value) { return Math.round(value * getContext().getResources().getDisplayMetrics().density); }
    private TextView label(String text,int sp,int color) {
        TextView v = new TextView(getContext());
        v.setText(text);
        v.setTextSize(sp);
        v.setTextColor(color);
        v.setGravity(Gravity.CENTER_VERTICAL);
        v.setSingleLine();
        v.setEllipsize(TextUtils.TruncateAt.END);
        return v;
    }
    private Button key(String name,String hint,Runnable action) {
        Button v = new Button(getContext(),null,0);
        v.setText(name);
        v.setSingleLine();
        v.setAllCaps(false);
        v.setMinHeight(dp(48));
        v.setTextSize(16);
        v.setTextColor(PocketStyle.INK);
        v.setContentDescription(hint);
        v.setGravity(Gravity.CENTER);
        v.setTypeface(Typeface.DEFAULT_BOLD);
        v.setBackground(PocketStyle.button(getContext()));
        v.setFocusable(true);
        v.setOnClickListener(view -> action.run());
        return v;
    }

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        setTitle("Game library");
        ShelfRocker.install(owner, this);
        getWindow().setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_HIDDEN
                | WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE);
        LinearLayout root = new LinearLayout(getContext());
        root.setOrientation(LinearLayout.VERTICAL);
        root.setBackground(PocketStyle.background());
        android.content.res.Configuration screen=getContext().getResources().getConfiguration();
        metrics=new ShelfMetrics(screen.screenWidthDp,screen.screenHeightDp,screen.fontScale);
        int outer=dp(metrics.margin), edge=dp(metrics.shortScreen?2:8);
        root.setPadding(outer,edge,outer,edge);
        LinearLayout header = new LinearLayout(getContext());
        header.addView(key(metrics.narrow?"L":"‹ L","Previous collection",()->cycle(-1)),dp(metrics.headerKey),-2);
        header.setGravity(Gravity.CENTER_VERTICAL);
        section = key("", "Choose collection", this::collections);
        section.setEllipsize(TextUtils.TruncateAt.END);
        section.setTextSize(metrics.narrow ? 15 : 18);
        section.setEnabled(false);
        title();
        section.setAccessibilityHeading(true);
        section.setGravity(Gravity.CENTER);
        section.setTypeface(Typeface.DEFAULT_BOLD);
        header.addView(section,new LinearLayout.LayoutParams(0,-2,1));
        header.addView(key(metrics.narrow?"R":"R ›","Next collection",()->cycle(1)),dp(metrics.headerKey),-2);
        header.addView(key(metrics.narrow?"B":"B  Back","Back",this::onBackPressed),dp(metrics.backKey),-2);
        root.addView(header,-1,-2);
        search = new EditText(getContext());
        search.setSaveEnabled(false);
        search.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO);
        if (Build.VERSION.SDK_INT >= 30) search.setImportantForContentCapture(View.IMPORTANT_FOR_CONTENT_CAPTURE_NO);
        search.setSingleLine();
        search.setShowSoftInputOnFocus(false);
        search.setOnClickListener(v -> openSearch());
        search.setId(View.generateViewId());
        search.setHint(metrics.narrow?"X  Search":"X  Search title, filename or system");
        search.setBackground(PocketStyle.tile(getContext()));
        search.setGravity(Gravity.CENTER_VERTICAL|Gravity.START);
        search.setMinHeight(dp(48));
        search.setPadding(dp(14),dp(5),dp(14),dp(5));
        search.setTextColor(PocketStyle.INK);
        search.setHintTextColor(PocketStyle.MUTED);
        search.setTextSize(16);
        search.setImeOptions(EditorInfo.IME_ACTION_SEARCH | EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING);
        search.setOnEditorActionListener((v,id,event)->{ focusGames(); return true; });
        search.addTextChangedListener(new TextWatcher() {
            public void beforeTextChanged(CharSequence s,int start,int count,int after) {}
            public void onTextChanged(CharSequence s,int start,int before,int count) {}
            public void afterTextChanged(Editable text) { filter(); }
        });
        LinearLayout.LayoutParams field=new LinearLayout.LayoutParams(-1,-2);
        field.topMargin=dp(metrics.shortScreen?2:7);
        root.addView(search,field);
        status = label("Reading your library…",14,PocketStyle.MUTED);
        status.setSingleLine(false);
        status.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);
        status.setPadding(dp(8),dp(3),dp(8),dp(4));
        root.addView(status,-1,-2);
        list = new ListView(getContext());
        list.setId(View.generateViewId());
        search.setNextFocusDownId(list.getId());
        list.setNextFocusUpId(search.getId());
        list.setDivider(null);
        list.setDividerHeight(dp(5));
        list.setSelector(android.R.color.transparent);
        list.setAdapter(rows);
        list.setOnItemClickListener((parent,view,pos,id)->{
            if (pos >= 0 && pos < shown.size() && ((Row)view).bound==shown.get(pos)) choose(shown.get(pos));
        });
        list.setOnItemLongClickListener((parent,view,pos,id) -> {
            if (pos >= 0 && pos < shown.size() && ((Row)view).bound == shown.get(pos))
                choosePlayer(shown.get(pos));
            return true;
        });
        root.addView(list,new LinearLayout.LayoutParams(-1,0,1));
        PocketInsets.protect(getWindow(), root);
        setContentView(root);
    }

    // Dialog.show may build the view and then fail to attach its window.
    // Start no storage workers until Android has accepted the window.
    private boolean attachedOnce;
    @Override public void onAttachedToWindow() {
        super.onAttachedToWindow();
        if (!closed && !attachedOnce) {
            attachedOnce=true;
            storage.loadShelf();
        }
    }

    private void receive(String key,String value) {
        if (closed) return;
        if ("profile".equals(key)) profile = value;
        if ("storageWarning".equals(key) && !value.isEmpty()) {
            note = value + "  ";
            if (ready) updateStatus();
        }
        if ("status".equals(key)) {
            // Once a usable index was handed to the parser, recovery notes
            // must not race its callback and discard an otherwise valid list.
            if (folder == null) { fail(value); return; }
            if (note.isEmpty()) note = value.startsWith("SD profile unavailable")
                ? "Local fallback • " : "Recovered backup • ";
            if (ready) updateStatus();
        }
        if (!"roms".equals(key)) return;
        folder = storage.profileIdentity();
        String saved = profile;
        profile = null;
        worker.execute(() -> {
            try {
                JSONObject settings = new JSONObject(saved);
                JSONArray index = new JSONArray(value);
                Map<String,Integer> recent = ranks(settings.optJSONArray("recent"));
                Map<String,Integer> favorites = ranks(settings.optJSONArray("favorites"));
                Set<String> ids = new HashSet<>(), systems = new TreeSet<>();
                List<Game> library = new ArrayList<>();
                for (int i=0; i<index.length(); i++) {
                    if (closed) return;
                    Game game = new Game(index.getJSONObject(i),settings,recent,favorites);
                    if (!game.valid(storage) || !ids.add(game.id)) continue;
                    library.add(game);
                    systems.add(game.system);
                }
                int skippedFiles = index.length() - library.size();
                addPeanutLinks(settings, library, systems);
                library.sort(Comparator.comparing(g -> g.title,String.CASE_INSENSITIVE_ORDER));
                owner.runOnUiThread(()->{
                    if (closed) return;
                    skipped = skippedFiles;
                    games = library;
                    tabs.addAll(systems);
                    ready = true;
                    section.setEnabled(true);
                    filter();
                    if (editor != null) editor.recount();
                    else if (!search.hasFocus()) focusGames();
                });
            } catch (JSONException | RuntimeException invalid) {
                owner.runOnUiThread(()->fail("Could not read the game index. Rescan your ROM folder in Home."));
            }
        });
    }
    private void fail(String message) {
        if (closed) return;
        ready = false;
        shown = Collections.emptyList();
        rows.notifyDataSetChanged();
        status.setMaxLines(Integer.MAX_VALUE);
        status.setText(message);
    }
    private static Map<String,Integer> ranks(JSONArray values) {
        Map<String,Integer> result = new HashMap<>();
        if (values != null) for (int i=0; i<values.length(); i++) result.putIfAbsent(values.optString(i),i);
        return result;
    }
    private static JSONObject child(JSONObject settings,String group,String key) {
        JSONObject entries = settings.optJSONObject(group);
        return entries == null ? null : entries.optJSONObject(key);
    }
    private static final class Game {
        final String id, uri, path, filename, system, title, terms, pkg, core;
        final String link;
        final boolean favorite, art;
        final int recent;
        Game(JSONObject row,JSONObject settings,Map<String,Integer> order,Map<String,Integer> stars) {
            link = null;
            id = row.optString("id");
            uri = row.optString("uri");
            path = row.optString("path");
            filename = path.substring(path.lastIndexOf('/')+1);
            system = row.optString("system");
            JSONObject meta = child(settings,"metadata",id);
            String name = meta == null ? "" : meta.optString("title").trim();
            title = name.isEmpty() ? row.optString("title").trim() : name;
            terms = PocketQuery.fold(title+" "+filename+" "+system);
            favorite = stars.containsKey(id);
            recent = order.getOrDefault(id,-1);
            art = row.optBoolean("hasArt");
            JSONObject choice = child(settings,"titlePlayers",id);
            if (choice == null) choice = child(settings,"players",system);
            pkg = choice == null ? "" : choice.optString("pkg").trim();
            core = choice == null ? "" : choice.optString("core").trim();
        }
        // A Home link is never a file. Give it a separate identity and collection.
        Game(String titleId, String name, String preferred) {
            id = "peanut-" + titleId;
            link = titleId;
            title = name;
            system = "Peanuts links";
            filename = titleId;
            terms = PocketQuery.fold(name + " " + titleId + " Peanuts Native links");
            pkg = preferred;
            core = path = uri = "";
            art = favorite = false;
            recent = -1;
        }

        boolean valid(Storage storage) {
            if ("Android".equals(system) || system.isEmpty() || title.isEmpty() || filename.isEmpty()
                    || id.length()!=40 || system.length()>64 || path.length()>8192 || uri.length()>32768
                    || !storage.allows(uri) || !system.equals(Emulators.system(system+"/"+path))) return false;
            Uri doc = Uri.parse(uri);
            String key = doc.getAuthority()+"/"+DocumentsContract.getDocumentId(doc);
            return id.equals("rom-"+UUID.nameUUIDFromBytes(key.getBytes(StandardCharsets.UTF_8)));
        }
    }

    private static void addPeanutLinks(JSONObject settings, List<Game> rows, Set<String> systems) {
        JSONObject links = settings.optJSONObject("peanutLinks");
        if (links == null || !settings.optBoolean("peanutHome", true)) return;
        JSONObject player = child(settings, "players", "Peanuts Native");
        String fallback = player == null ? "" : player.optString("pkg").trim();
        Set<String> seen = new HashSet<>();
        for (Iterator<String> keys = links.keys(); keys.hasNext();) {
            String key = keys.next();
            String rawId = key.trim();
            if (!rawId.matches("[A-Fa-f0-9]{16}")) continue;
            String id = rawId.toUpperCase(Locale.ROOT);
            JSONObject item = links.optJSONObject(key);
            if (item == null || !(item.opt("name") instanceof String raw)) continue;
            String name = raw.trim();
            if (name.isEmpty() || name.length() > 80 || name.matches("(?s).*[\\p{Cntrl}].*")
                    || !seen.add(id)) continue;
            String preferred = item.optString("pkg").trim();
            Game game = new Game(id, name, preferred.isEmpty() ? fallback : preferred);
            rows.add(game);
            systems.add(game.system);
        }
    }

    private void cycle(int direction) {
        selectTab((tab + direction + tabs.size()) % tabs.size());
    }

    private void title() {
        String label = tabs.get(tab);
        section.setText("Y  " + label + "  ▾");
        section.setContentDescription(label + ". Choose collection");
    }

    private void selectTab(int index) {
        if (!ready || closed || opening || index < 0 || index >= tabs.size()) return;
        if (tab != index) {
            tab = index;
            title();
            filter();
        }
        focusGames();
    }

    private String[] collectionLabels(String raw) {
        PocketQuery query = new PocketQuery(raw);
        Map<String,Integer> bySystem = new HashMap<>();
        int[] totals = new int[tabs.size()];
        for (Game g : games) {
            if (!query.matches(g.terms)) continue;
            totals[0]++;
            if (g.recent >= 0) totals[1]++;
            if (g.favorite) totals[2]++;
            bySystem.merge(g.system, 1, Integer::sum);
        }
        String[] labels = new String[totals.length];
        for (int i = 0; i < labels.length; i++) {
            if (i >= 3) totals[i] = bySystem.getOrDefault(tabs.get(i), 0);
            labels[i] = (i == tab ? "✓  " : "") + tabs.get(i) + "    ·    " + totals[i];
        }
        return labels;
    }

    private void collections() {
        if (!ready || closed || opening || editor != null ||
                (question != null && question.isShowing())) return;
        navigator.reset();
        confirmation = null;
        pressed.clear();
        final int version = revision;
        String text = search.getText().toString();
        question = new ConsoleDialog.Builder(getContext())
                .setTitle(text.trim().isEmpty() ? "Collections" : "Collections matching your search")
                .setItems(collectionLabels(text), (d, which) -> {
                    if (question == d && version == revision) selectTab(which);
                })
                .setNegativeButton("Back", null).create();
        ShelfRocker.prepareChild(owner, this, question);
        question.show();
    }
    // The shelf lives for one session. Keep a separate place per collection
    // and discard filtered positions whenever the query changes.
    private final Map<Integer,String> places = new HashMap<>();
    private final Map<Integer,String> filteredPlaces = new HashMap<>();
    private int displayedTab = -1;
    private String activeQuery = "";

    private String restoreTarget(String query, int selected) {
        String next = PocketQuery.fold(query).trim();
        if (displayedTab >= 0 && selected >= 0 && selected < shown.size()) {
            Map<Integer,String> prior = activeQuery.isEmpty() ? places : filteredPlaces;
            prior.put(displayedTab, shown.get(selected).id);
        }
        if (!next.equals(activeQuery)) filteredPlaces.clear();
        activeQuery = next;
        displayedTab = tab;
        return next.isEmpty() ? places.get(tab) : filteredPlaces.get(tab);
    }

    private int positionFor(String id) {
        if (id != null) {
            for (int i = 0; i < shown.size(); i++) if (id.equals(shown.get(i).id)) return i;
        }
        return 0;
    }

    private void filter() {
        if (closed || !ready) return;
        navigator.reset();
        confirmation = null;
        revision++;
        String query = search.getText().toString();
        int selected = list.getSelectedItemPosition();
        String target = restoreTarget(query, selected < 0 ? list.getFirstVisiblePosition() : selected);
        List<Game> matches = matching(query);
        if (tab==1) matches.sort(Comparator.comparingInt(g -> g.recent));
        shown = matches;
        rows.notifyDataSetChanged();
        if (!shown.isEmpty()) list.setSelection(positionFor(target));
        updateStatus();
    }
    private List<Game> matching(String raw) {
        List<Game> matches = new ArrayList<>();
        scanMatches(raw, matches);
        return matches;
    }
    // During editing only the counter is visible. Allocate rows on submission.
    private int scanMatches(String raw, List<Game> results) {
        PocketQuery query = new PocketQuery(raw);
        if (results == null && query.empty() && tab == 0) return games.size();
        int count = 0;
        for (Game g : games) {
            if (tab==1 && g.recent<0 || tab==2 && !g.favorite || tab>=3 && !g.system.equals(tabs.get(tab))) continue;
            if (!query.matches(g.terms)) continue;
            if (results != null) results.add(g);
            count++;
        }
        return count;
    }
    private void updateStatus() {
        String summary = shown.size() + (shown.size()==1 ? " game" : " games") + "   A  Play   X  Search   Start  Player";
        if (shown.isEmpty()) summary = games.isEmpty() ? "No games available. Check your ROM folder and rescan in Home."
                : "No matches. Try another collection or clear search.";
        status.setMaxLines(shown.isEmpty()?Integer.MAX_VALUE:metrics.shortScreen?1:2);
        status.setText(note+summary+(skipped>0 ? "    "+skipped+" skipped" : ""));
    }
    private void openSearch() {
        if (editor != null || closed || opening) return;
        navigator.reset();
        SharedPreferences keys = owner.getSharedPreferences("cartigan_keyboard",Context.MODE_PRIVATE);
        editor = new PocketSearch(owner,"Title, filename or system",search.getText().toString(),
            value -> ready ? scanMatches(value, null) : -1,
            value -> { if (!closed) { search.setText(value); focusGames(); } });
        editor.options(keys.getInt("accent",PocketStyle.ACCENT),keys.getBoolean("dark",false),
                keys.getInt("keycaps",0),CartiganIme::registerSearch);
        editor.setOnDismissListener(dialog -> { if (editor == dialog) editor = null; });
        ShelfRocker.prepareChild(owner, this, editor);
        editor.show();
    }
    private void focusGames() {
        getContext().getSystemService(InputMethodManager.class).hideSoftInputFromWindow(search.getWindowToken(),0);
        if (!shown.isEmpty()) {
            list.requestFocusFromTouch();
            if (list.getSelectedItemPosition() < 0) list.setSelection(0);
        }
    }
    @Override public void onBackPressed() {
        if (search.length()>0) { search.setText(""); focusGames(); }
        else dismiss();
    }
    private long focusedAt = -1;
    private boolean touching;
    private final PocketNavigator navigator = new PocketNavigator(this::navigating, this::move);

    private boolean navigating() {
        return focusedAt >= 0 && !closed && !opening && !touching && editor == null
                && (question == null || !question.isShowing()) && list != null && list.hasWindowFocus();
    }

    private void inputFocus(boolean focus) {
        focusedAt = focus ? android.os.SystemClock.uptimeMillis() : -1;
        if (!focus) {
            navigator.reset();
            touching = false;
        }
    }

    @Override public boolean dispatchGenericMotionEvent(MotionEvent event) {
        return navigator.motion(event, focusedAt) || super.dispatchGenericMotionEvent(event);
    }

    @Override public boolean dispatchTouchEvent(MotionEvent event) {
        int action = event.getActionMasked();
        if (action == MotionEvent.ACTION_DOWN) {
            navigator.reset();
            touching = true;
            confirmation = null;
            pressed.clear();
        }
        boolean handled = super.dispatchTouchEvent(event);
        if (!handled || action == MotionEvent.ACTION_UP || action == MotionEvent.ACTION_CANCEL) touching = false;
        return handled;
    }

    private boolean directionKey(KeyEvent event) {
        int code = event.getKeyCode();
        // Keep horizontal cursor movement in the native text field.
        if ((code == KeyEvent.KEYCODE_DPAD_LEFT || code == KeyEvent.KEYCODE_DPAD_RIGHT)
                && search != null && search.hasFocus()) return false;
        return navigator.key(event, focusedAt);
    }

    private void move(int code) {
        // Even moving away and back invalidates a held Play press.
        confirmation = null;
        boolean up = code == KeyEvent.KEYCODE_DPAD_UP;
        boolean down = code == KeyEvent.KEYCODE_DPAD_DOWN;
        boolean left = code == KeyEvent.KEYCODE_DPAD_LEFT;
        View focused = getCurrentFocus();
        if (focused == search) {
            if (down) focusGames();
            if (up) focusHeader(search, View.FOCUS_UP);
        } else if (focused instanceof Button) {
            if (down) search.requestFocusFromTouch();
            else if (!up) focusHeader(focused, left ? View.FOCUS_LEFT : View.FOCUS_RIGHT);
        } else if (shown.isEmpty()) {
            search.requestFocusFromTouch();
        } else {
            int pos = list.getSelectedItemPosition();
            if (!list.hasFocus() || list.isInTouchMode() || pos < 0 || pos >= shown.size()) {
                focusGames();
            } else if (up && pos == 0) {
                search.requestFocusFromTouch();
            } else {
                // Leave one visible row as an anchor when paging horizontally.
                int page = Math.max(1, list.getLastVisiblePosition() - list.getFirstVisiblePosition());
                boolean backwards = left != (list.getLayoutDirection() == View.LAYOUT_DIRECTION_RTL);
                int delta = up ? -1 : down ? 1 : backwards ? -page : page;
                int next = Math.max(0, Math.min(shown.size() - 1, pos + delta));
                if (pos != next) selectRow(pos, next);
            }
        }
    }

    private void selectRow(int pos, int next) {
        // ListView.setSelection() always asks to put the chosen row at the top.
        // Keep visible rows in place and reveal clipped rows at the nearest edge.
        View row = list.getChildAt(next - list.getFirstVisiblePosition());
        View sample = row != null ? row : list.getSelectedView();
        int space = list.getHeight() - list.getPaddingTop() - list.getPaddingBottom();
        int end = sample == null ? 0 : Math.max(0, space - sample.getHeight());
        int offset = row == null ? (next > pos ? end : 0)
                : Math.max(0, Math.min(end, row.getTop() - list.getPaddingTop()));
        list.setSelectionFromTop(next, offset);
    }

    private void focusHeader(View from, int direction) {
        View next = from.focusSearch(direction);
        if (next instanceof Button) next.requestFocusFromTouch();
    }

    @Override public void onWindowFocusChanged(boolean focus) {
        super.onWindowFocusChanged(focus);
        inputFocus(focus);
        if (!focus) {
            pressed.clear();
            confirmation = null;
        }
    }
    @Override public boolean dispatchKeyEvent(KeyEvent event) {
        if (directionKey(event)) return true;
        int code = event.getKeyCode();
        if (code==KeyEvent.KEYCODE_F && event.isCtrlPressed()) {
            if (event.getAction()==KeyEvent.ACTION_DOWN && event.getRepeatCount()==0) {
                confirmation=null;
                openSearch();
            }
            return true;
        }
        boolean enter = code==KeyEvent.KEYCODE_DPAD_CENTER || code==KeyEvent.KEYCODE_ENTER
                || code==KeyEvent.KEYCODE_NUMPAD_ENTER;
        boolean player = code == KeyEvent.KEYCODE_BUTTON_START;
        if (player || code==KeyEvent.KEYCODE_BUTTON_A || (enter && (list.hasFocus() || confirmation!=null))) {
            Object target = list.hasFocus() ? list.getSelectedItem() : getCurrentFocus();
            if (event.getAction()==KeyEvent.ACTION_DOWN && event.getRepeatCount()==0) {
                confirmation = new Confirmation(event, revision, target);
            } else if (event.getAction()==KeyEvent.ACTION_UP) {
                Confirmation held = confirmation;
                confirmation = null;
                if (held==null || !held.matches(event,revision,target)) return true;
                if (target instanceof Game) {
                    View row = list.getSelectedView();
                    if (row instanceof Row && ((Row)row).bound==target) {
                        if (player) choosePlayer((Game)target);
                        else choose((Game)target);
                    }
                } else if (player) focusGames();
                else if (search.hasFocus()) openSearch();
                else if (target instanceof Button) ((Button)target).performClick();
                else focusGames();
            }
            return true;
        }
        if (code!=KeyEvent.KEYCODE_BUTTON_L1 && code!=KeyEvent.KEYCODE_BUTTON_R1 &&
                code!=KeyEvent.KEYCODE_BUTTON_B && code!=KeyEvent.KEYCODE_BUTTON_X &&
                code!=KeyEvent.KEYCODE_BUTTON_Y)
            return super.dispatchKeyEvent(event);
        if (event.getAction()==KeyEvent.ACTION_DOWN && event.getRepeatCount()==0) pressed.add(code);
        if (event.getAction()!=KeyEvent.ACTION_UP || !pressed.remove(code) || event.isCanceled()) return true;
        if (code==KeyEvent.KEYCODE_BUTTON_B) onBackPressed();
        else if (code==KeyEvent.KEYCODE_BUTTON_Y) collections();
        else if (code==KeyEvent.KEYCODE_BUTTON_L1) cycle(-1);
        else if (code==KeyEvent.KEYCODE_BUTTON_R1) cycle(1);
        else openSearch();
        return true;
    }

    private void choose(Game game) {
        if (game.link != null) { choosePeanut(game); return; }
        if (closed || opening || !ready || !game.valid(storage)) return;
        navigator.reset();
        if (game.pkg.isEmpty()) { open(game,""); return; }
        // SD profiles can name a custom destination. Expose it before granting a file.
        if (game.pkg.length()>255 || !game.pkg.matches("[A-Za-z][a-zA-Z0-9_]*(?:\\.[A-Za-z][a-zA-Z0-9_]*)+(?:/\\.?[A-Za-z_$][a-zA-Z0-9_$]*(?:\\.[A-Za-z_$][a-zA-Z0-9_$]*)*)?")) {
            status.setText("Invalid saved player. Check emulator settings in Home.");
            return;
        }
        question = new ConsoleDialog.Builder(getContext()).setTitle("Open with saved player?")
                .setMessage(game.pkg+"\n\nAllow this player to read "+game.filename+"?")
                .setPositiveButton("Open",(d,w)->open(game,game.pkg))
                .setNeutralButton("Automatic",(d,w)->open(game,""))
                .setNegativeButton("Cancel",null).create();
        ShelfRocker.prepareChild(owner, this, question);
        question.show();
        question.focusCancel();
    }
    private boolean currentChoice(Game game, int version) {
        return !closed && ready && isShowing() && !owner.isFinishing() && !owner.isDestroyed()
                && version == revision && folder != null && storage.profileIdentity() == folder
                && Objects.equals(profileTree, prefs.getString("profile", null))
                && shown.contains(game) && game.valid(storage) && storage.sameRoot();
    }

    // Package IDs carry the decision. App names are only a display hint.
    private String playerLabel(String pkg) {
        android.content.pm.PackageManager pm = owner.getPackageManager();
        try {
            CharSequence label = pm.getApplicationLabel(pm.getApplicationInfo(pkg, 0));
            String name = label.toString().replaceAll("[\\p{Cntrl}\\p{Cf}]", " ").trim();
            if (!name.isEmpty() && !name.equals(pkg) && name.length() <= 80) return name + "\n" + pkg;
        } catch (android.content.pm.PackageManager.NameNotFoundException | RuntimeException unavailable) {
            // The installed app may have changed during discovery.
        }
        return pkg;
    }

    private void choosePlayer(Game game) {
        if (game.link != null) { choosePeanut(game); return; }
        int version = revision;
        if (opening || !currentChoice(game, version) || (question != null && question.isShowing())) return;
        opening = true;
        navigator.reset();
        confirmation = null;
        pressed.clear();
        status.setText("Finding installed players…");
        worker.execute(() -> {
            List<String> packages = new ArrayList<>();
            List<String> labels = new ArrayList<>();
            try {
                // Avoid proposing RetroArch without a configured default core.
                for (String pkg : new Emulators(owner).choices(game.system, false)) {
                    labels.add(playerLabel(pkg));
                    packages.add(pkg);
                }
            } catch (RuntimeException unavailable) {
                labels.clear();
                packages.clear();
            }
            owner.runOnUiThread(() -> {
                opening = false;
                if (!currentChoice(game, version)) {
                    if (!closed && isShowing() && revision == version)
                        status.setText("Library changed. Reopen Browse games.");
                    return;
                }
                updateStatus();
                String hint = packages.isEmpty() ? "No matching players found. Check Boot emulator in Home."
                        : "Allow one player to read this file for this launch? Your default stays the same.";
                question = new ConsoleDialog.Builder(getContext()).setTitle(game.system + "   ·   Play once")
                        .setMessage(game.filename + "\n\n" + hint)
                        .setItems(labels.toArray(new String[0]), (d, which) -> {
                            if (d != question || opening || which < 0 || which >= packages.size()
                                    || !currentChoice(game, version)) return;
                            question = null;
                            open(game, packages.get(which));
                        })
                        .setNegativeButton("Back", null).create();
                ShelfRocker.prepareChild(owner, this, question);
                question.show();
                question.focusCancel();
            });
        });
    }

    private void open(Game game,String player) {
        if (closed || opening || !ready) return;
        opening = true;
        int requested = revision;
        status.setText("Checking game file…");
        worker.execute(()->{
            boolean found = readable(game);
            owner.runOnUiThread(()->{
                if (closed || !isShowing() || owner.isFinishing() || owner.isDestroyed()) return;
                opening = false;
                if (requested!=revision) return;
                if (!found || folder==null || storage.profileIdentity()!=folder || !game.valid(storage)
                        || !storage.sameRoot()
                        || !Objects.equals(profileTree,prefs.getString("profile",null))) {
                    status.setText("File or folder unavailable. Check the SD card and rescan in Home.");
                    return;
                }
                String core = player.equals(game.pkg) ? game.core : "";
                String error = new Emulators(owner).launch(game.uri,game.system,player,core);
                if (error.isEmpty()) dismiss();
                else status.setText(error);
            });
        });
    }
    private boolean readable(Game game) {
        if (!storage.allows(game.uri)) return false;
        String[] fields = {Document.COLUMN_DISPLAY_NAME,Document.COLUMN_MIME_TYPE};
        try (Cursor c=owner.getContentResolver().query(Uri.parse(game.uri),fields,null,null,null,querySignal)) {
            return c!=null && c.moveToFirst() && game.filename.equals(c.getString(0))
                    && !Document.MIME_TYPE_DIR.equals(c.getString(1));
        } catch (RuntimeException unavailable) { return false; }
    }

    private boolean currentLink(Game game, int version) {
        // No ROM tree is required. An entry belongs to this open profile only.
        return !closed && ready && isShowing() && !owner.isFinishing() && !owner.isDestroyed()
                && version == revision && folder != null && storage.profileIdentity() == folder
                && Objects.equals(profileTree, prefs.getString("profile", null))
                && game.link != null && shown.contains(game);
    }

    private void choosePeanut(Game game) {
        int version = revision;
        if (opening || !currentLink(game, version) || (question != null && question.isShowing())) return;
        opening = true;
        navigator.reset();
        confirmation = null;
        pressed.clear();
        status.setText("Checking Peanuts Native…");
        worker.execute(() -> {
            List<String> builds = new ArrayList<>();
            try {
                builds.addAll(new Emulators(owner).choices("Peanuts Native", false));
            } catch (RuntimeException unavailable) {
                // The picker must never fall back to a package from the profile.
            }
            owner.runOnUiThread(() -> {
                opening = false;
                if (!currentLink(game, version)) {
                    if (!closed && isShowing() && revision == version)
                        status.setText("Selection changed. Reopen Browse games.");
                    return;
                }
                updateStatus();
                showPeanutBuilds(game, version, builds);
            });
        });
    }

    private void showPeanutBuilds(Game game, int version, List<String> builds) {
        String hint = "Choose the build with this game on Home.";
        if (builds.isEmpty()) hint = "No compatible Peanuts Native build found. Check your installation.";
        else if (!builds.contains(game.pkg) && !game.pkg.isEmpty())
            hint = "Saved build missing. Choose one with this game on Home.";
        builds.sort(Comparator.comparing(pkg -> !pkg.equals(game.pkg)));
        String[] labels = new String[builds.size()];
        for (int i = 0; i < labels.length; i++) {
            String pkg = builds.get(i);
            labels[i] = (pkg.equals(game.pkg) ? "Preferred   ·   " : "") + pkg;
        }
        question = new ConsoleDialog.Builder(getContext()).setTitle("Peanuts Native")
                .setMessage(game.title + "\n" + game.link + "\n\n" + hint)
                .setItems(labels, (d, which) -> {
                    if (d != question || opening || which < 0 || which >= builds.size()
                            || !currentLink(game, version)) return;
                    question = null;
                    String error = new Emulators(owner).launchPeanut(builds.get(which), game.link);
                    if (error.isEmpty()) dismiss();
                    else status.setText(error);
                })
                .setNegativeButton("Back", null).create();
        ShelfRocker.prepareChild(owner, this, question);
        question.show();
        question.focusCancel();
    }

    private final class Rows extends BaseAdapter {
        @Override public int getCount() { return shown.size(); }
        @Override public Game getItem(int position) { return shown.get(position); }
        @Override public long getItemId(int position) { return position; }
        @Override public View getView(int position,View recycled,ViewGroup parent) {
            Row row = recycled==null ? new Row() : (Row)recycled;
            row.bind(getItem(position));
            return row;
        }
    }
    private final class Row extends LinearLayout {
        final ImageView cover = new ImageView(getContext());
        final TextView name = label("",17,PocketStyle.INK);
        final TextView info = label("",14,PocketStyle.MUTED);
        final DeskGlyph placeholder = new DeskGlyph(DeskGlyph.Shape.DEVICE,dp(24));
        final TextView prompt = label("",15,PocketStyle.ACCENT);
        Game bound;
        Future<?> task;
        Row() {
            super(RescueLibrary.this.getContext());
            setBackground(PocketStyle.tile(getContext()));
            setGravity(Gravity.CENTER_VERTICAL);
            setScreenReaderFocusable(true);
            setMinimumHeight(dp(56));
            int vertical=dp(metrics.shortScreen?5:8);
            setPadding(dp(metrics.inset),vertical,dp(metrics.inset),vertical);
            if (metrics.cover>0) {
                int size=dp(metrics.cover);
                cover.setScaleType(ImageView.ScaleType.FIT_CENTER);
                cover.setBackground(new CartridgePlate());
                cover.setPadding(size/6,size/8,size/6,size/4);
                cover.setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO);
                addView(cover,size,size);
            }
            LinearLayout labels = new LinearLayout(getContext());
            labels.setOrientation(VERTICAL);
            labels.setPaddingRelative(metrics.cover>0?dp(10):0,0,dp(4),0);
            labels.setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS);
            name.setTypeface(Typeface.DEFAULT_BOLD);
            name.setSingleLine(false);
            name.setMaxLines(metrics.titleLines);
            name.setEllipsize(TextUtils.TruncateAt.END);
            info.setEllipsize(TextUtils.TruncateAt.MIDDLE);
            labels.addView(name,-1,-2);
            labels.addView(info,-1,-2);
            addView(labels,new LinearLayout.LayoutParams(0,-2,1));
            if (metrics.prompt) {
                prompt.setTypeface(Typeface.DEFAULT_BOLD);
                prompt.setText("A  Play");
                prompt.setGravity(Gravity.CENTER);
                prompt.setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO);
                addView(prompt,-2,-2);
                updatePrompt(false);
            }
        }
        private void updatePrompt(boolean active) {
            // Keep its width reserved so a focus change cannot reflow a long title.
            prompt.setVisibility(active?VISIBLE:INVISIBLE);
        }
        @Override public void setSelected(boolean active) {
            super.setSelected(active);
            if (metrics.prompt) updatePrompt(active);
        }
        void bind(Game g) {
            bound = g;
            name.setText((g.favorite ? "★  " : "")+g.title);
            info.setText(g.system+"   •   "+g.filename);
            setContentDescription((g.favorite?"Favorite. ":"")+g.title+", "+g.system+", "+g.filename);
            if (metrics.cover==0) return;
            if (task!=null) task.cancel(false);
            Bitmap cached = covers.get(g.id);
            cover.setImageBitmap(cached);
            if (cached!=null) return;
            cover.setImageDrawable(placeholder);
            if (!g.art || closed) return;
            task = artwork.submit(()->{
                if (closed) return;
                Bitmap full = storage.art(g.id);
                if (full==null || closed) return;
                float scale = Math.min(1f,144f/Math.max(full.getWidth(),full.getHeight()));
                Bitmap thumb = Bitmap.createScaledBitmap(full,Math.max(1,Math.round(full.getWidth()*scale)),
                        Math.max(1,Math.round(full.getHeight()*scale)),true);
                if (thumb!=full) full.recycle();
                owner.runOnUiThread(()->{
                    if (closed) return;
                    covers.put(g.id,thumb);
                    if (bound==g) cover.setImageBitmap(thumb);
                });
            });
        }
    }
    @Override protected void onStop() {
        closed = true;
        navigator.reset();
        if (editor != null) editor.dismiss();
        if (question!=null) question.dismiss();
        querySignal.cancel();
        storage.close();
        worker.shutdownNow();
        artwork.shutdownNow();
        covers.evictAll();
        super.onStop();
    }
}
