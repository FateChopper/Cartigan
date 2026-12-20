package dev.thor.home;

import android.app.Activity;
import android.content.*;
import android.database.CharArrayBuffer;
import android.database.Cursor;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.ImageDecoder;
import android.net.Uri;
import android.provider.DocumentsContract;
import android.provider.DocumentsContract.Document;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.*;
import java.util.concurrent.*;
import android.os.CancellationSignal;
import java.util.concurrent.atomic.AtomicReference;
import java.util.function.BiConsumer;
import static android.provider.DocumentsContract.*;

/** Scoped access only. One serial writer, one cancellable directory walk. No polling. */
final class Storage {
    private static final int ROMS = 6131, PROFILE = 6132, WALLPAPER = 6133;
    private static final int LIMIT = 12 * 1024 * 1024;
    private static final String NAME = "ThorHomeV2";
    private static final String[] COLUMNS = {Document.COLUMN_DOCUMENT_ID,
        Document.COLUMN_DISPLAY_NAME, Document.COLUMN_MIME_TYPE};
    private final Activity activity;
    private final ContentResolver resolver;
    private final BiConsumer<String,String> events;
    private final ExecutorService writer = Executors.newSingleThreadExecutor();
    private final ExecutorService scanner = Executors.newSingleThreadExecutor();
    private final AtomicReference<CancellationSignal> activeScan = new AtomicReference<>();
    private int indexedTitles;
    private Set<String> indexedIds=Collections.emptySet();

    String notebookKey(String system, String id) {
        Folder owner = presented;
        if (closed || owner == null || owner != current || id.isEmpty()) return null;
        return owner.rootKey + "-" + hash(system + "\n" + id);
    }

    // Keep one immutable entry per system for titles without a fingerprint URI.
    private static final class IndexedRom {
        final String system, rawUri;
        IndexedRom(String system, String rawUri) {
            this.system = system;
            this.rawUri = rawUri;
        }
    }

    private IndexedRom indexedRom(String id) {
        Folder owner=presented;
        return closed || owner==null || owner!=current ? null : owner.romFiles.get(id);
    }

    String romUri(String id) {
        IndexedRom game = indexedRom(id);
        return game == null ? null : game.rawUri;
    }

    Object manualIndex() {
        Folder owner = presented;
        return closed || owner == null || owner != current ? null : owner.romFiles;
    }

    private String documentKey(String source) {
        if (!allows(source)) return null;
        Uri doc = Uri.parse(source);
        return "rom-" + hash(doc.getAuthority() + "/" + getDocumentId(doc));
    }

    boolean manualRom(String id, String system, String source) {
        IndexedRom game = indexedRom(id);
        return game != null && game.system.equals(system) && id.equals(documentKey(source));
    }

    // A Switch title can run through a Peanuts shortcut or a separate .nup file.
    // Keep the selected cartridge as owner of both the notebook and the manual.
    String launchOrigin(String system, String id, String uri, boolean titleLink) {
        if (id.isEmpty() || (!titleLink && !"Peanuts Native".equals(system))) return system;
        IndexedRom game = indexedRom(id);
        if (game == null) return null;
        boolean fromSwitch = "Switch".equals(game.system);
        if (titleLink) return fromSwitch && sameRoot() ? game.system : null;
        String target = documentKey(uri);
        if (target == null) return null;
        if (!fromSwitch) return id.equals(target) && system.equals(game.system) ? system : null;
        IndexedRom link = indexedRom(target);
        return link != null && system.equals(link.system) ? game.system : null;
    }

    private volatile boolean closed;
    private volatile Folder current, presented;
    private volatile Uri romTree;
    private volatile Map<String,String> adjacent = Collections.emptyMap();
    // Profile files can be edited on another device. Never grant arbitrary URIs from them.
    boolean allows(String uri) { return allows(romTree,uri); }
    private boolean allows(Uri root,String uri) {
        if (root == null || uri == null) return false;
        try {
            Uri proposed = Uri.parse(uri);
            if (!ContentResolver.SCHEME_CONTENT.equals(proposed.getScheme())) return false;
            String id = getDocumentId(proposed);
            if (id == null || id.isEmpty() || id.equals(getTreeDocumentId(root))) return false;
            // The provider enforces isChildDocument on the resulting tree-scoped URI.
            return proposed.equals(buildDocumentUriUsingTree(root,id));
        } catch (RuntimeException invalid) { return false; }
    }
    // Existing and hand-picked images have higher priority than automatic downloads.
    // Legacy images are conservatively protected because R8 C3 did not store provenance.
    Object profileIdentity() { return presented==current ? presented : null; }
    boolean protectedArt(String id) {
        Folder f=current;
        return adjacent.containsKey(id) || (f!=null && f.has("art-"+hash(id)+".bin"));
    }
    boolean hasArt(String id) {
        return id != null && (adjacent.containsKey(id) || hasStoredArt(current, id));
    }
    private boolean hasStoredArt(Folder folder, String id) {
        if (folder == null) return false;
        String key = hash(id);
        return folder.has("art-"+key+".bin") || folder.has("auto-"+key+".bin");
    }
    private SharedPreferences prefs;
    boolean sameRoot() {
        Folder folder = presented;
        Uri root = romTree;
        if (folder == null || folder != current || root == null) return false;
        if (shelfOnly && !Objects.equals(activeLocation,prefs.getString("profile",null))) return false;
        String source=prefs.getString(folder.rootKey,null);
        // If Home migrated the pointer meanwhile, use the saved per-profile
        // location. Never follow an unrelated replacement global grant.
        if (shelfOnly && source==null && legacyShelfRoot!=null &&
                legacyShelfRoot.equals(prefs.getString("roms",null)))
            source=legacyShelfRoot;
        return root.toString().equals(source) && hasReadGrant(root);
    }
    private boolean hasReadGrant(Uri root) {
        try {
            for (UriPermission grant : resolver.getPersistedUriPermissions())
                if (grant.isReadPermission() && root.equals(grant.getUri())) return true;
        } catch (RuntimeException denied) {
            // Access can change while a profile or launch dialog is open.
        }
        return false;
    }

    Storage(Activity activity, BiConsumer<String,String> events) {
        this.activity = activity;
        this.events = events;
        resolver = activity.getContentResolver();
    }
    private void emit(String key,String value) {
        if (!closed) activity.runOnUiThread(() -> { if (!closed) events.accept(key,value); });
    }
    private interface Job { void run() throws Exception; }
    private void queue(ExecutorService worker,String task,Job job) {
        if (closed) return;
        try {
            worker.execute(() -> {
                android.os.Process.setThreadPriority(android.os.Process.THREAD_PRIORITY_BACKGROUND);
                try { job.run(); }
                catch (Exception e) { emit("status",task + " failed. Check free space and folder access."); }
            });
        } catch (RejectedExecutionException ignored) { /* Activity closed */ }
    }
    // Only the UI thread owns the open picker. A recreated activity has no
    // matching request and must not import a result into its new profile.
    private int pickerCode;
    private Folder pickerOwner;

    private void openPicker(Intent intent, int code) {
        if (closed || pickerCode != 0) return;
        Folder owner = presented;
        if (!ownsRequest(owner)) {
            emit("status","Wait for your profile to finish opening.");
            return;
        }
        pickerCode = code;
        pickerOwner = owner;
        try {
            activity.startActivityForResult(intent,code);
        } catch (ActivityNotFoundException | SecurityException unavailable) {
            pickerCode = 0;
            pickerOwner = null;
            emit("status","Enable the Android file picker.");
        }
    }

    // Prepare a small snapshot on the serial writer. Never expose picker URIs,
    // folder names or identifiers in the on-screen profile report.
    private void publishInfo() {
        Folder owner=current;
        if(owner==null || closed)return;
        boolean fallback=owner.local!=null && prefs.getString("profile",null)!=null;
        String location=owner.local==null?"external":fallback?"fallback":"local";
        previousChoice = previousFolder(owner);
        String offer = previousChoice == null ? "" : "|"+(++previousTicket);
        String info=location+"|"+(owner.blocked.contains("profile")?"1":"0")
                +"|"+(owner.blocked.contains("index")?"1":"0")
                +"|"+(romTree!=null?"1":"0")+offer;
        activity.runOnUiThread(()->{
            if(ownsRequest(owner))emit("profileInfo",info);
        });
    }

    // Only the serial writer holds a folder choice. The menu receives an
    // opaque ticket and can never supply a content URI or request a new grant.
    private long previousTicket;
    private Uri previousChoice;

    private Uri previousFolder(Folder owner) {
        if (shelfOnly || owner.blocked.contains("index")) return null;
        String active = prefs.getString(owner.rootKey,null);
        String prior = prefs.getString(owner.rootKey+"-previous",null);
        if (active==null || prior==null || active.equals(prior)) return null;
        Uri tree = Uri.parse(prior);
        return hasReadGrant(tree) ? tree : null;
    }

    void scanPrevious(String ticket) {
        Folder owner = presented;
        if (!ownsRequest(owner) || pickerCode!=0) return;
        queue(writer,"Previous ROM folder",() -> {
            if (!ownsRequest(owner) || previousChoice==null ||
                    !Long.toString(previousTicket).equals(ticket)) return;
            if (!previousChoice.equals(previousFolder(owner))) {
                publishInfo();
                emit("status","Folder access changed. Choose the ROM folder again.");
                return;
            }
            // Reuse cancellation, missing-title review and commit guards.
            startScan(previousChoice);
        });
    }

    private void pick(int code) {
        int flags = Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION |
            Intent.FLAG_GRANT_PREFIX_URI_PERMISSION;
        if (code == PROFILE) flags |= Intent.FLAG_GRANT_WRITE_URI_PERMISSION;
        openPicker(new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).addFlags(flags),code);
    }
    void pickRoms() { pick(ROMS); }
    void pickProfile() { pick(PROFILE); }
    void pickWallpaper() {
        Intent choose = new Intent(Intent.ACTION_OPEN_DOCUMENT)
            .addCategory(Intent.CATEGORY_OPENABLE)
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            .setType("image/*");
        openPicker(choose,WALLPAPER);
    }
    private void importWallpaper(Folder owner, Uri uri) {
        queue(writer,"Wallpaper import",() -> {
            if (!ownsRequest(owner)) return;
            if (!ContentResolver.SCHEME_CONTENT.equals(uri.getScheme())) throw new IOException();
            // Only a normalized image goes into the active profile. No permanent source grant.
            byte[] image;
            try (InputStream in = resolver.openInputStream(uri)) {
                image = readLimited(in);
            } catch (IOException invalid) {
                emit("status","Choose a readable image up to 12 MiB.");
                return;
            }
            Bitmap scaled;
            try {
                scaled = ImageDecoder.decodeBitmap(ImageDecoder.createSource(java.nio.ByteBuffer.wrap(image)),
                    (decoder,info,source) -> {
                        int width = info.getSize().getWidth(), height = info.getSize().getHeight();
                        float scale = Math.min(1f,1920f / Math.max(width,height));
                        decoder.setAllocator(ImageDecoder.ALLOCATOR_SOFTWARE);
                        decoder.setTargetSize(Math.max(1,Math.round(width*scale)),Math.max(1,Math.round(height*scale)));
                    });
            } catch (IOException | IllegalArgumentException bad) {
                emit("status","Choose a supported photo such as JPEG or PNG.");
                return;
            }
            ByteArrayOutputStream out = new ByteArrayOutputStream();
            if (!scaled.compress(Bitmap.CompressFormat.JPEG,92,out)) throw new IOException();
            if (!ownsRequest(owner)) return;
            owner.put("art-"+hash("wallpaper")+".bin",out.toByteArray());
            emit("wallpaper",Long.toString(System.currentTimeMillis()));
        });
    }
    boolean result(int request,int result,Intent data) {
        if (request != ROMS && request != PROFILE && request != WALLPAPER) return false;
        if (request != pickerCode) return true;
        Folder owner = pickerOwner;
        pickerCode = 0;
        pickerOwner = null;
        if (result != Activity.RESULT_OK || data == null || data.getData() == null) return true;
        if (!ownsRequest(owner)) {
            emit("status","Profile changed. Please choose again.");
            return true;
        }
        if (request == WALLPAPER) {
            importWallpaper(owner,data.getData());
            return true;
        }
        Uri tree = data.getData();
        queue(writer,"Folder selection",() -> {
            // A slow SD transfer may have completed while this task waited.
            if (!ownsRequest(owner)) return;
            int grant = Intent.FLAG_GRANT_READ_URI_PERMISSION;
            if (request == PROFILE) grant |= Intent.FLAG_GRANT_WRITE_URI_PERMISSION;
            resolver.takePersistableUriPermission(tree,grant);
            if (request == ROMS) {
                startScan(tree);
            } else {
                selectProfile(tree);
            }
        });
        return true;
    }
    private static boolean artworkFile(String name) {
        return name.matches("(?:art|auto)-[a-f0-9-]{36}\\.bin");
    }

    // With no profile snapshot, this may be a previous interrupted transfer.
    // Compare every occupied slot before creating any new files. A missing
    // source index must never make another library appear in the new profile.
    private boolean compatibleCopy(Folder old, Folder next, String index) throws IOException {
        if (next.pendingSlot("index0.bin") || next.pendingSlot("index1.bin")) return false;
        String prior = next.read("index");
        if (!next.blocked.isEmpty() || next.recovered || (prior!=null && !prior.equals(index)))
            return false;
        for (String name : next.names()) {
            if (!artworkFile(name)) continue;
            if (old==null || !old.has(name) || !Arrays.equals(old.get(name),next.get(name)))
                return false;
        }
        return true;
    }

    private void selectProfile(Uri tree) throws Exception {
        // A scan started for the previous profile must not overwrite this index.
        cancelScan();
        Folder next = new Folder(tree,true);
        boolean copiedIndex = false;
        if (next.read("profile") == null) {
            Folder old = current;
            String json = old==null ? null : old.read("profile");
            String index = old==null ? null : old.read("index");
            // A readable backup may be older than an inaccessible snapshot.
            if (old!=null && !old.blocked.isEmpty()) {
                emit("status","Source is read-only. Reconnect it before copying.");
                return;
            }
            if (!compatibleCopy(old,next,index)) {
                emit("status","Unfinished or different profile. Choose an empty folder.");
                return;
            }
            if (old!=null) {
                for (String name : old.names()) {
                    if (!artworkFile(name) || next.has(name)) continue;
                    if (!next.copyArtwork(name,old.get(name))) throw new IOException("Cover changed");
                }
            }
            if (index!=null) {
                if (!next.has("index0.bin") && !next.has("index1.bin")) next.write("index",index);
                copiedIndex = true;
            }
            // The profile is the final marker that makes this copy reopenable.
            next.write("profile",json==null ? "{}" : json);
        }
        next.confirmSelection(tree);
        publish(next,tree,copiedIndex);
        if (!next.recovered) emit("status","Using " + NAME + " in the selected folder.");
    }


    void load() {
        queue(writer,"Profile load",() -> {
            cancelScan();
            prefs = activity.getSharedPreferences("thor.storage",Context.MODE_PRIVATE);
            String location = prefs.getString("profile",null);
            try {
                publish(new Folder(location == null ? null : Uri.parse(location),false));
            } catch(Exception missing){
                if(location==null) throw missing;
                publish(new Folder(null,false));
                emit("status","SD profile unavailable. Using local data for this session.");
            }
        });
    }
    // RescueLibrary owns a dedicated Storage instance. Reading it must not
    // migrate the global legacy grant or create a new on-device profile.
    private boolean shelfOnly;
    private String legacyShelfRoot;
    void loadShelf() {
        shelfOnly=true;
        load();
    }

    // The writer records the remembered location even during temporary local fallback.
    private String activeLocation;

    void useLocalProfile() {
        Folder owner = presented;
        if (!ownsRequest(owner)) return;
        queue(writer,"On-device profile",() -> {
            if (!ownsRequest(owner) || activeLocation == null) return;
            publish(new Folder(null,false),null,false,owner);
            emit("status","Using the on-device profile.");
        });
    }

    private void publish(Folder folder) throws Exception { publish(folder,null,false); }
    private void publish(Folder folder,Uri remember,boolean copiedIndex) throws Exception {
        publish(folder,remember,copiedIndex,null);
    }
    private void publish(Folder folder,Uri remember,boolean copiedIndex,Folder returnFrom) throws Exception {
        // Validate both snapshots before changing either the profile pointer or the UI.
        String json=readForOpen(folder,"profile"), index=readForOpen(folder,"index");
        if(json!=null)new JSONObject(json);
        JSONArray games=index==null?new JSONArray():new JSONArray(index);
        String previous = prefs.getString("profile",null);
        String previousRoot = prefs.getString(folder.rootKey,null);
        String legacy = prefs.getString("roms",null);
        // A temporary local fallback cannot claim the missing SD card's root.
        boolean migrate = legacy != null && folder.rootKey.equals(profileRootKey(previous))
            && !folder.blocked.contains("index");
        String source = previousRoot;
        if (migrate && source == null && games.length() > 0) source = legacy;
        Uri root = source == null ? null : Uri.parse(source);
        if (copiedIndex) root = romTree;
        for (int i=0;i<games.length();i++) {
            JSONObject game = games.getJSONObject(i);
            game.getString("id");
            // A portable index may be stale. Never infer a grant from an entry.
            if (root != null && !allows(root,game.optString("uri"))) root = null;
        }
        if (copiedIndex || (migrate && previousRoot == null))
            source = root == null ? null : root.toString();
        if (returnFrom != null) {
            if (folder.local == null || !folder.blocked.isEmpty() || !ownsRequest(returnFrom)
                    || previous == null || !previous.equals(activeLocation)
                    || !previous.equals(prefs.getString("profile",null))) {
                throw new IOException("Profile changed or device storage unavailable");
            }
            // Preserve a legacy SD-only root before removing the global pointer.
            // A later local startup must never adopt the SD card's library.
            String sdKey = profileRootKey(previous);
            String sdRoot = prefs.getString(sdKey,null);
            if (!prefs.edit().remove("profile").remove("roms")
                    .putString(sdKey,sdRoot == null ? legacy : sdRoot).commit()) {
                prefs.edit().putString("profile",previous).putString("roms",legacy)
                    .putString(sdKey,sdRoot).commit();
                throw new IOException("Could not remember device profile");
            }
            cancelScan();
        } else if (remember != null) {
            String historyKey = folder.rootKey+"-previous";
            String history = prefs.getString(historyKey,null);
            // Never import an older folder choice into a freshly copied index.
            if (!prefs.edit().putString("profile",remember.toString())
                    .putString(historyKey,copiedIndex || index==null ? null : history)
                    .putString(folder.rootKey,source).remove("roms").commit()) {
                // commit() also mutates the in-memory map on a failed disk write.
                prefs.edit().putString("profile",previous).putString(folder.rootKey,previousRoot)
                    .putString(historyKey,history).putString("roms",legacy).commit();
                throw new IOException("Could not remember profile");
            }
        }
        legacyShelfRoot=shelfOnly && migrate && previousRoot==null ? source : null;
        if (!shelfOnly && migrate && remember == null)
            prefs.edit().putString(folder.rootKey,source).remove("roms").apply();
        romTree = root != null && hasReadGrant(root) ? root : null;
        activeLocation = returnFrom != null ? null : remember != null ? remember.toString() : previous;
        current=folder;
        activity.runOnUiThread(()->{
            if(closed || current!=folder)return;
            presented=folder;
            emit("profile",json==null?"{}":json);
        });
        publishRoms(games);
        publishInfo();
        String warning = romTree == null && games.length() > 0
            ? "Choose this profile’s ROM folder before playing." : "";
        if (!folder.blocked.isEmpty()) {
            String store = folder.blocked.size() == 2 ? "Profile and ROM index" :
                folder.blocked.contains("profile") ? "Profile" : "ROM index";
            warning = store + " read-only · Reconnect storage or open a valid saved profile.";
        }
        emit("storageWarning",warning);
        if (folder.recovered && warning.isEmpty())
            emit("status","Recovered the last valid backup. The other copy was damaged.");
    }

    private String readForOpen(Folder folder,String key) throws IOException {
        try {
            return folder.read(key);
        } catch (IOException unavailable) {
            // Never adopt a damaged SD selection. Local storage is the last
            // fallback, so deliver the healthy half and quarantine only the
            // failed store for this session. No reset or repair is implicit.
            if (folder.local == null) throw unavailable;
            folder.blocked.add(key);
            folder.versions.put(key,0L);
            folder.recovered = true;
            return null;
        }
    }
    private void publishRoms(JSONArray games) throws Exception {
        Map<String,String> found = new HashMap<>();
        Map<String,IndexedRom> files = new HashMap<>();
        Map<String,IndexedRom> systems = new HashMap<>();
        for (int i=0; i<games.length(); i++) {
            JSONObject g = games.getJSONObject(i);
            String id = g.getString("id"), cover = g.optString("adjacent");
            String path=g.optString("path");
            String name=path.substring(path.lastIndexOf('/')+1);
            String system = g.optString("system"), source = g.optString("uri");
            // A linked Switch launch carries only an ID, so validate that ID now.
            if ("Switch".equals(system) && !id.equals(documentKey(source))) system = "";
            IndexedRom entry = RomFingerprint.supported(system,name)
                    ? new IndexedRom(system, source)
                    : systems.computeIfAbsent(system, key -> new IndexedRom(key, null));
            files.put(id,entry);
            if (!cover.isEmpty() && allows(cover) && allows(g.optString("uri"))) found.put(id,cover);
            g.remove("adjacent"); // Keep cover handles on the native side only.
            if (found.containsKey(id) || hasStoredArt(current, id))
                g.put("hasArt",true);
            else g.remove("hasArt");
        }
        indexedTitles = games.length();
        current.romFiles = Collections.unmodifiableMap(files);
        indexedIds = current.romFiles.keySet();
        adjacent = found;
        Folder owner=current;
        String snapshot=games.toString();
        activity.runOnUiThread(()->{
            if(!closed && owner!=null && owner==profileIdentity())emit("roms",snapshot);
        });
    }
    void save(String json) {
        Folder target = presented;
        queue(writer,"Profile save",() -> {
            new JSONObject(json);
            if (target != null && target == current && !target.blocked.contains("profile"))
                target.write("profile",json);
        });
    }
    private static String hash(String key) {
        return UUID.nameUUIDFromBytes(key.getBytes(StandardCharsets.UTF_8)).toString();
    }
    private static String profileRootKey(String profile) {
        return "roms-in-" + hash(profile == null ? "local" : profile);
    }
    void saveArt(String id,byte[] bytes) {
        saveArt(id,bytes,presented,true);
    }
    // A picker batch fills gaps. A deliberate single-image choice may replace.
    void saveArt(String id,byte[] bytes,Object profile,boolean replace) {
        Folder target = presented;
        if (target==null || target!=profile) return;
        queue(writer,"Cover save",() -> {
            if (bytes == null || bytes.length == 0 || bytes.length > LIMIT) throw new IOException();
            if (target!=current || (!replace && hasArt(id))) return;
            target.put("art-"+hash(id)+".bin",bytes);
            emit("artSaved",id);
        });
    }
    void saveAutomatic(Object profile,String id,byte[] image,boolean refresh) {
        Folder target=current;
        if (target==null || profile!=target || image==null) return;
        queue(writer,"Downloaded artwork",()->{
            // Re-check in write order. A manual replacement queued during lookup always wins.
            if (target!=current || protectedArt(id) || (!refresh && hasArt(id))) return;
            target.put("auto-"+hash(id)+".bin",image);
            emit("artSaved",id);
        });
    }
    // Call from an I/O worker only. Limit decoded memory even for large source artwork.
    Bitmap art(String id) {
        Folder folder = current;
        String key = hash(id);
        Bitmap manual = storedCover(folder,"art-"+key+".bin","wallpaper".equals(id) ? 1920 : 960);
        if (manual != null) return manual;
        // A neighboring file can disappear, lose its grant or become unreadable
        // between scans. A valid cached download is still useful in those cases.
        Bitmap nearby = adjacentCover(adjacent.get(id));
        return nearby != null ? nearby : storedCover(folder,"auto-"+key+".bin",960);
    }

    private Bitmap storedCover(Folder folder, String name, int size) {
        try { return folder!=null && folder.has(name) ? decode(folder.get(name),size) : null; }
        catch (Exception unavailable) { return null; }
    }

    private Bitmap adjacentCover(String source) {
        if (source == null) return null;
        try {
            if (!allows(source)) return null;
            Uri uri = Uri.parse(source);
            // Some providers return opaque document IDs.
            if (!Covers.valid(getDocumentId(uri)) &&
                !Arrays.asList("image/png","image/jpeg","image/webp").contains(resolver.getType(uri)))
                return null;
            try (InputStream in = resolver.openInputStream(uri)) {
                return decode(readLimited(in),960);
            }
        } catch (Exception unavailable) { return null; }
    }

    private static Bitmap decode(byte[] bytes,int maxEdge) {
        try {
            BitmapFactory.Options options = new BitmapFactory.Options();
            options.inJustDecodeBounds = true;
            BitmapFactory.decodeByteArray(bytes,0,bytes.length,options);
            if (options.outWidth <= 0 || options.outHeight <= 0) return null;
            options.inJustDecodeBounds = false;
            options.inSampleSize = 1;
            while (Math.max(options.outWidth,options.outHeight) / options.inSampleSize > maxEdge)
                options.inSampleSize *= 2;
            return BitmapFactory.decodeByteArray(bytes,0,bytes.length,options);
        } catch (Exception ignored) { return null; }
    }
    void scan() {
        Folder owner = presented;
        if (!ownsRequest(owner)) return;
        queue(writer,"Scan setup",() -> {
            if (!ownsRequest(owner)) return;
            if (!sameRoot()) {
                activity.runOnUiThread(() -> { if (ownsRequest(owner)) pickRoms(); });
                return;
            }
            startScan(romTree);
        });
    }

    private boolean ownsRequest(Folder owner) {
        return !closed && owner != null && owner == current && owner == presented;
    }

    private void cancelScan() {
        CancellationSignal old = activeScan.getAndSet(null);
        if (old == null) return;
        old.cancel();
        activity.runOnUiThread(() -> {
            if (old==reviewToken) hideScanReview();
        });
    }

    // The serial writer changes the active profile and starts every new walk.
    // Cancellation also reaches a provider blocked inside ContentResolver.query.
    private void startScan(Uri root) {
        cancelScan();
        if (current == null || current.blocked.contains("index")) {
            emit("status","ROM index unavailable. Open a valid saved profile before scanning.");
            return;
        }
        CancellationSignal token = new CancellationSignal();
        activeScan.set(token);
        queue(scanner,"Scan",() -> {
            try {
                walk(root,token);
            } catch (Exception unavailable) {
                if (!token.isCanceled() && !closed)
                    emit("status","Scan interrupted. Check the ROM folder or reconnect the card. Library unchanged.");
            }
        });
    }

    private Cursor query(Uri uri) throws IOException {
        return query(uri,null);
    }
    private Cursor query(Uri uri,CancellationSignal token) throws IOException {
        Cursor c = resolver.query(uri,COLUMNS,null,null,null,token);
        if (c == null) throw new IOException();
        try {
            checkProvider(c);
            return c;
        } catch (IOException | RuntimeException failure) {
            c.close();
            throw failure;
        }
    }
    private static void checkProvider(Cursor c) throws IOException {
        if (c.getExtras().getBoolean(DocumentsContract.EXTRA_LOADING,false) ||
                c.getExtras().getString(DocumentsContract.EXTRA_ERROR) != null)
            throw new IOException("Incomplete folder listing");
    }
    private void walk(Uri root,CancellationSignal token) throws Exception {
        if (closed || token.isCanceled()) return;
        emit("status","Scanning ROM folders…");
        String first = getTreeDocumentId(root);
        String rootName = scanRootName(root,token);
        ArrayDeque<String[]> pending = new ArrayDeque<>();
        pending.add(new String[]{first,""});
        Set<String> seen = new HashSet<>();
        JSONArray games = new JSONArray();
        int size = 2;
        while (!pending.isEmpty()) {
            if (closed || token.isCanceled()) return;
            String[] dir = pending.removeLast();
            if (!seen.add(dir[0])) continue;
            Covers covers = new Covers();
            int start = games.length();
            try (Cursor c = query(buildChildDocumentsUriUsingTree(root,dir[0]),token)) {
                int rows = 0;
                while (c.moveToNext()) {
                    if (closed || token.isCanceled()) return;
                    String doc = c.getString(0), name = c.getString(1);
                    rows++;
                    if (name == null || doc == null || doc.isEmpty()) throw new IOException();
                    if (name.startsWith(".")) continue;
                    String path = dir[1] + name;
                    if (Document.MIME_TYPE_DIR.equals(c.getString(2))) {
                        if (!NAME.equals(name)) pending.add(new String[]{doc,path+"/"});
                        continue;
                    }
                    if (Covers.valid(name)) {
                        covers.add(name,buildDocumentUriUsingTree(root,doc).toString());
                        continue;
                    }
                    String system = Emulators.system(rootName+"/"+path);
                    if (system == null || !seen.add(doc)) continue;
                    int ext = name.lastIndexOf('.');
                    JSONObject game = new JSONObject().put("id","rom-"+hash(root.getAuthority()+"/"+doc))
                        .put("title",ext > 0 ? name.substring(0,ext) : name).put("system",system)
                        .put("uri",buildDocumentUriUsingTree(root,doc).toString()).put("path",path);
                    size += game.toString().getBytes(StandardCharsets.UTF_8).length + 1;
                    if (size > LIMIT - 128) {
                        emit("status","Index exceeds 12 MiB. Select a smaller ROM folder.");
                        return;
                    }
                    games.put(game);
                }
                if (rows != c.getCount()) throw new IOException("Interrupted folder listing");
                checkProvider(c);
            }
            for (int i=start; i<games.length(); i++) {
                if (closed || token.isCanceled()) return;
                JSONObject game = games.getJSONObject(i);
                String path = game.getString("path");
                String cover = covers.find(path.substring(path.lastIndexOf('/')+1));
                if (cover == null) continue;
                game.put("adjacent",cover);
                size += JSONObject.quote(cover).getBytes(StandardCharsets.UTF_8).length + 12;
                if (size > LIMIT - 128) {
                    emit("status","Index exceeds 12 MiB. Select a smaller ROM folder.");
                    return;
                }
            }
        }
        String index = games.toString();
        queue(writer,"ROM cache",() -> stageScan(root,rootName,token,games,index));
    }

    private String scanRootName(Uri root,CancellationSignal token) throws IOException {
        String id = getTreeDocumentId(root);
        try (Cursor c = query(buildDocumentUriUsingTree(root,id),token)) {
            if (!c.moveToFirst() || c.getCount()!=1 || !id.equals(c.getString(0)) ||
                    !Document.MIME_TYPE_DIR.equals(c.getString(2))) throw new IOException();
            String name = c.getString(1);
            if (name == null) throw new IOException();
            checkProvider(c);
            return name;
        }
    }

    // The scanner has already removed duplicate document IDs. Compare each
    // identity, since new titles can hide missing entries even at equal size.
    private void stageScan(Uri root,String rootName,CancellationSignal token,JSONArray games,String index) throws Exception {
        Folder owner=current;
        if (!scanIsCurrent(owner,token)) return;
        int count=games.length();
        if (count == 0 && indexedTitles > 0) {
            emit("status","No games found. Existing library kept. Check the selected ROM folder.");
            return;
        }
        int kept=0;
        for (int i=0; i<count; i++)
            if (indexedIds.contains(games.getJSONObject(i).getString("id"))) kept++;
        int old=indexedTitles, missing=old-kept, added=count-kept;
        if (missing>0) {
            String examples;
            try {
                Set<String> removed=new HashSet<>(indexedIds);
                for(int i=0;i<count;i++) removed.remove(games.getJSONObject(i).getString("id"));
                if (removed.size()!=missing) throw new IOException("Index changed");
                examples=ScanPreview.describe(owner.reviewIndex(),removed,token);
            } catch (IOException | RuntimeException unavailable) {
                if(scanIsCurrent(owner,token))
                    emit("status","Could not check missing games. Library kept. Reconnect storage and rescan.");
                return;
            }
            if(scanIsCurrent(owner,token))
                activity.runOnUiThread(() -> reviewScan(owner,root,rootName,token,index,old,count,missing,added,examples));
            return;
        }
        checkScanRoot(owner,root,rootName,token,games,index);
    }

    // A persisted grant can outlive the mounted card. Reopen only the selected
    // directory, whose name also affects platform detection. Keep the writer
    // free to cancel this provider call when another scan or profile takes over.
    private void checkScanRoot(Folder owner,Uri root,String rootName,CancellationSignal token,
                               JSONArray games,String index) {
        queue(scanner,"ROM folder",() -> {
            if (!scanIsCurrent(owner,token)) return;
            try {
                if (!rootName.equals(scanRootName(root,token))) throw new IOException();
            } catch (IOException | RuntimeException unavailable) {
                if (scanIsCurrent(owner,token))
                    emit("status","ROM folder unavailable or changed. Library kept. Reconnect and rescan.");
                return;
            }
            if (scanIsCurrent(owner,token)) queue(writer,"ROM cache",() -> {
                if (scanIsCurrent(owner,token))
                    commitScan(owner,root,token,games == null ? new JSONArray(index) : games,index);
            });
        });
    }

    private boolean scanIsCurrent(Folder owner,CancellationSignal token) {
        return ownsRequest(owner) && activeScan.get()==token && !token.isCanceled();
    }

    // All writes and grant checks run on the serial writer, including the
    // deferred acceptance path. A second scan invalidates an earlier answer.
    private void commitScan(Folder owner,Uri root,CancellationSignal token,JSONArray games,String index) throws Exception {
        if (!scanIsCurrent(owner,token)) return;
        if (!hasReadGrant(root)) {
            emit("status","ROM folder access changed. Existing library kept. Choose the folder again.");
            return;
        }
        current.commitIndex(root,index,token);
        if (!scanIsCurrent(owner,token)) return;
        publishRoms(games);
        publishInfo();
        if (current.blocked.isEmpty()) emit("storageWarning","");
        emit("status","Found " + games.length() + " games.");
    }

    // UI thread only. Cancel, Back, pause and a lost window all keep the old list.
    private ConsoleDialog review;
    private CancellationSignal reviewToken;

    void hideScanReview() {
        ConsoleDialog previous=review;
        review=null;
        reviewToken=null;
        if (previous!=null) previous.dismiss();
    }

    private void reviewScan(Folder owner,Uri root,String rootName,CancellationSignal token,String index,
                            int old,int count,int missing,int added,String examples) {
        if (!scanIsCurrent(owner,token)) return;
        if (activity.isFinishing() || activity.isDestroyed() || !activity.hasWindowFocus()) {
            emit("status","Scan changed the game list. Library kept. Rescan to review.");
            return;
        }
        String summary="Current "+old+"   ·   Scanned "+count+"\nMissing "+missing+"   ·   New "+added
                +"\n"+examples+"\n\nCheck the card before replacing. Missing games leave this list. No files are deleted.";
        ConsoleDialog prompt=new ConsoleDialog.Builder(activity)
            .setTitle("Review ROM scan")
            .setMessage(summary)
            .setNegativeButton("Keep library",null)
            .setNeutralButton("Replace list",(dialog,which) -> {
                if (dialog!=review || !scanIsCurrent(owner,token)) return;
                review=null;
                reviewToken=null;
                // Rebuild the array only after the asynchronous folder check.
                checkScanRoot(owner,root,rootName,token,null,index);
            }).create();
        prompt.setOnDismissListener(dialog -> {
            if (dialog!=review) return;
            review=null;
            reviewToken=null;
            if (scanIsCurrent(owner,token)) emit("status","Existing library kept.");
        });
        review=prompt;
        reviewToken=token;
        try {
            prompt.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
            prompt.show();
            prompt.focusCancel();
        } catch (android.view.WindowManager.BadTokenException lost) {
            hideScanReview();
            emit("status","Library kept. Rescan to review.");
        }
    }

    private static byte[] readLimited(InputStream in) throws IOException {
        if (in == null) throw new IOException();
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        byte[] chunk = new byte[32768];
        int n;
        while ((n = in.read(chunk)) != -1) {
            if (out.size()+n > LIMIT) throw new IOException();
            out.write(chunk,0,n);
        }
        return out.toByteArray();
    }
    void close() {
        closed = true;
        cancelScan();
        scanner.shutdownNow();
        writer.shutdown(); // Flush already queued saves.
    }

    /** Cache document handles, never assume a provider document ID is a filesystem path. */
    private final class Folder {
        final File local;
        final Uri directory;
        final String rootKey;
        final Map<String,Uri> files = new ConcurrentHashMap<>();
        volatile Map<String,IndexedRom> romFiles = Collections.emptyMap();
        // Owned by the serial writer. Reserve IDs even for unrelated entries.
        final Set<String> identities = new HashSet<>();
        final Set<String> localNames = ConcurrentHashMap.newKeySet();
        Folder(Uri tree,boolean create) throws Exception {
            rootKey = profileRootKey(tree == null ? null : tree.toString());
            if (tree == null) {
                local = new File(activity.getFilesDir(),NAME);
                if (shelfOnly && !local.exists()) {
                    directory=null;
                    return;
                }
                if (!local.isDirectory() && !local.mkdirs()) throw new IOException();
                String[] list = local.list();
                if (list == null) throw new IOException();
                Collections.addAll(localNames,list);
                directory = null;
                return;
            }
            local = null;
            Uri parent = buildDocumentUriUsingTree(tree,getTreeDocumentId(tree));
            Uri found = null;
            // A loading or truncated listing must never be interpreted as a blank
            // card. Finish both cursors before allowing any snapshot initialization.
            try (Cursor c = query(buildChildDocumentsUriUsingTree(tree,getTreeDocumentId(tree)))) {
                int rows = 0;
                while (c.moveToNext()) {
                    rows++;
                    String name = c.getString(1);
                    if (name == null || name.isEmpty()) throw new IOException("Unnamed profile candidate");
                    if (!NAME.equals(name)) continue;
                    String id = c.getString(0);
                    if (found != null || id == null || id.isEmpty() || id.equals(getTreeDocumentId(tree))
                            || !Document.MIME_TYPE_DIR.equals(c.getString(2)))
                        throw new IOException("Ambiguous profile directory");
                    found = buildDocumentUriUsingTree(tree,id);
                }
                if (rows != c.getCount()) throw new IOException("Incomplete profile directory listing");
                checkProvider(c);
            }
            if (found == null && create) found = createDocument(resolver,parent,Document.MIME_TYPE_DIR,NAME);
            if (found == null || found.equals(parent)) throw new IOException("Missing profile directory");
            directory = found;
            if (create) confirmLocation(parent,directory,NAME,true);
            identities.add(getTreeDocumentId(tree));
            identities.add(getDocumentId(directory));
            try (Cursor c = query(buildChildDocumentsUriUsingTree(tree,getDocumentId(directory)))) {
                int rows = 0;
                while (c.moveToNext()) {
                    rows++;
                    String name = c.getString(1), id = c.getString(0), mime = c.getString(2);
                    if (name == null || name.isEmpty() || id == null || id.isEmpty()
                            || mime == null || mime.isEmpty() || !identities.add(id))
                        throw new IOException("Ambiguous profile entry");
                    // Two slots pointing to the same file would destroy both
                    // copies on a single failed write. Never guess between them.
                    if (!name.endsWith(".bin")) continue;
                    if (Document.MIME_TYPE_DIR.equals(mime)) throw new IOException("Profile file is a directory");
                    Uri item = buildDocumentUriUsingTree(tree,id);
                    if (files.putIfAbsent(name,item) != null)
                        throw new IOException("Ambiguous profile file");
                }
                if (rows != c.getCount()) throw new IOException("Incomplete profile file listing");
                checkProvider(c);
            }
        }
        // Both checks must reach the last row, even after an exact match.
        // Reuse a cursor buffer so a wide profile need not allocate a pair of
        // Java strings for every unrelated sibling on each cover save.
        private static boolean matches(Cursor c,int column,String expected,CharArrayBuffer buffer) {
            buffer.sizeCopied=0;
            c.copyStringToBuffer(column,buffer);
            if (buffer.sizeCopied!=expected.length()) return false;
            for (int i=0;i<buffer.sizeCopied;i++)
                if (buffer.data[i]!=expected.charAt(i)) return false;
            return true;
        }
        // A provider can silently suffix a requested name or return a detached
        // document. Reading the returned URI back cannot detect either condition.
        private void confirmLocation(Uri parent,Uri child,String expected,boolean folder) throws IOException {
            String id = getDocumentId(child);
            if (id == null || id.isEmpty() || !child.equals(buildDocumentUriUsingTree(parent,id)))
                throw new IOException("Unexpected profile tree");
            try (Cursor c=query(buildChildDocumentsUriUsingTree(parent,getDocumentId(parent)))) {
                int rows=0;
                boolean found=false;
                CharArrayBuffer buffer=new CharArrayBuffer(128);
                while (c.moveToNext()) {
                    rows++;
                    boolean sameName=matches(c,1,expected,buffer);
                    boolean sameId=matches(c,0,id,buffer);
                    if (!sameName && !sameId) continue;
                    String mime=c.getString(2);
                    if (found || !sameName || !sameId || mime==null || mime.isEmpty()
                            || folder!=Document.MIME_TYPE_DIR.equals(mime))
                        throw new IOException("Profile entry changed");
                    found=true;
                }
                checkProvider(c);
                if (!found || rows!=c.getCount()) throw new IOException("Profile entry missing");
            }
        }
        void confirmSelection(Uri tree) throws Exception {
            // Reopen through the same path cold startup will use, before
            // committing a new profile pointer after a potentially long copy.
            Folder reopened = new Folder(tree,false);
            if (!directory.equals(reopened.directory) || !files.equals(reopened.files))
                throw new IOException("Profile changed during selection");
        }
        Collection<String> names() throws IOException {
            if (local == null) return files.keySet();
            String[] list = local.list();
            if (list == null) throw new IOException();
            return Arrays.asList(list);
        }
        boolean has(String name) {
            return local == null ? files.containsKey(name) : localNames.contains(name);
        }
        byte[] get(String name) throws IOException {
            try (InputStream in = local == null ? resolver.openInputStream(Objects.requireNonNull(files.get(name))) :
                    new FileInputStream(new File(local,name))) {
                return readLimited(in);
            }
        }
        void put(String name,byte[] data) throws IOException {
            if (data.length > LIMIT) throw new IOException();
            Uri dest = files.get(name);
            if (local == null && dest == null) {
                dest = createDocument(resolver,directory,"application/octet-stream",name);
                String id = dest == null ? null : getDocumentId(dest);
                if (id == null || id.isEmpty() || !identities.add(id))
                    throw new IOException("Provider returned an existing profile document");
            }
            if (local == null) {
                Uri parent=buildDocumentUriUsingTree(directory,getTreeDocumentId(directory));
                confirmLocation(parent,directory,NAME,true);
                confirmLocation(directory,dest,name,false);
                files.put(name,dest);
            }
            try (OutputStream out = local == null ? resolver.openOutputStream(dest,"wt") :
                    new FileOutputStream(new File(local,name))) {
                if (out == null) throw new IOException();
                out.write(data);
                if (local != null) ((FileOutputStream) out).getFD().sync();
            }
            if (local != null) localNames.add(name);
            else if (name.startsWith("profile") || name.startsWith("index"))
                confirmLocation(directory,dest,name,false);
        }

        // The slot and the Android tree pointer live on different devices.
        // Ignore an uncommitted slot after power loss or a failed root switch.
        private String scanGuard() {
            return "pending-index-"+hash(directory == null ? "local" : directory.toString());
        }
        private boolean pendingSlot(String name) {
            return name.equals(prefs.getString(scanGuard(),null));
        }
        void commitIndex(Uri root,String index,CancellationSignal token) throws IOException {
            long previous = versions.get("index");
            if (blocked.contains("index") || previous == Long.MAX_VALUE) throw new IOException("Reopen profile");
            String slot = "index"+((previous+1)&1)+".bin";
            String guard = scanGuard();
            if (!prefs.edit().putString(guard,slot).commit()) throw new IOException("Scan setup failed");
            write("index",index);
            if (closed || token.isCanceled()) {
                versions.put("index",previous);
                return;
            }
            String previousRoot = prefs.getString(rootKey,null);
            String historyKey = rootKey+"-previous";
            String history = prefs.getString(historyKey,null);
            // Rotate only when the selected folder actually changes. Keep
            // the history and the active pointer in the same transaction.
            String nextHistory = root.toString().equals(previousRoot) ? history : previousRoot;
            if (!prefs.edit().putString(rootKey,root.toString()).putString(historyKey,nextHistory)
                    .remove(guard).commit()) {
                // SharedPreferences changes its in-memory map even when the disk write fails.
                versions.put("index",previous);
                prefs.edit().putString(rootKey,previousRoot).putString(historyKey,history)
                    .putString(guard,slot).commit();
                throw new IOException("Could not remember ROM folder");
            }
            romTree = root;
        }

        // Read just the already selected slot without changing the recovery,
        // version or blocked state. An unreadable slot must not be replaced.
        String reviewIndex() throws IOException {
            long expected=versions.getOrDefault("index",0L);
            String name="index"+(expected&1)+".bin";
            if(expected<=0 || blocked.contains("index") || pendingSlot(name) || !has(name))
                throw new IOException("Index unavailable");
            String[] parts=new String(get(name),StandardCharsets.UTF_8).split("\n",3);
            if(parts.length!=3 || !Long.toString(expected).equals(parts[0]) || !hash(parts[2]).equals(parts[1]))
                throw new IOException("Index changed");
            return parts[2];
        }

        // A previous interrupted copy may have left a partial file.
        // Accept matching bytes but never replace unknown existing artwork.
        boolean copyArtwork(String name,byte[] data) throws IOException {
            if (has(name)) return Arrays.equals(get(name),data);
            putVerified(name,data);
            return true;
        }

        // A document provider can return success after accepting a partial write.
        // Never rotate over the good copy until the newly written bytes match.
        void putVerified(String name,byte[] data) throws IOException {
            put(name,data);
            if (!Arrays.equals(data,get(name))) throw new IOException("Incomplete storage write");
        }

        final Map<String,Long> versions = new HashMap<>();
        final Set<String> blocked = new HashSet<>();
        boolean recovered;

        private boolean validPayload(String key,String value) {
            try {
                if ("profile".equals(key)) new JSONObject(value);
                else {
                    JSONArray games = new JSONArray(value);
                    for (int i=0; i<games.length(); i++) games.getJSONObject(i).getString("id");
                }
                return true;
            } catch (org.json.JSONException bad) { return false; }
        }

        String read(String key) throws IOException {
            long latest = 0;
            String payload = null;
            int present = 0, valid = 0;
            for (int slot=0; slot<2; slot++) {
                String name = key+slot+".bin";
                if (!has(name) || ("index".equals(key) && pendingSlot(name))) continue;
                present++;
                byte[] bytes;
                try {
                    bytes = get(name);
                } catch (IOException | RuntimeException unavailable) {
                    // The inaccessible file might be newer. Do not overwrite it
                    // from the fallback version, even when autosave runs.
                    blocked.add(key);
                    continue;
                }
                String[] parts = new String(bytes,StandardCharsets.UTF_8).split("\n",3);
                if (parts.length != 3 || !hash(parts[2]).equals(parts[1])) continue;
                long version;
                try { version = Long.parseLong(parts[0]); }
                catch (NumberFormatException bad) { continue; }
                if (version <= 0 || (version & 1) != slot || !validPayload(key,parts[2])) continue;
                valid++;
                if (version > latest) {
                    latest = version;
                    payload = parts[2];
                }
            }
            if (present > 0 && payload == null) throw new IOException("No valid snapshot");
            if (present > valid) recovered = true;
            versions.put(key,latest);
            return payload;
        }

        void write(String key,String value) throws IOException {
            if (!versions.containsKey(key)) read(key);
            long last = versions.get(key);
            if (blocked.contains(key) || last == Long.MAX_VALUE) throw new IOException("Reopen profile");
            long next = last + 1;
            byte[] data = (next+"\n"+hash(value)+"\n"+value).getBytes(StandardCharsets.UTF_8);
            putVerified(key+(next&1)+".bin",data);
            versions.put(key,next);
        }
    }
}
