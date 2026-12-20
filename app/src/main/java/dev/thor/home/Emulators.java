package dev.thor.home;

import android.app.Activity;
import android.content.*;
import android.content.pm.*;
import android.net.Uri;
import org.json.*;
import java.util.*;

/** Read-only game handoff. No package installation, file copying or shell commands. */
final class Emulators {
    private final Activity activity;
    private final PackageManager pm;
    private static final Map<String,String> folders = new HashMap<>();
    private static final Map<String,String> formats = new HashMap<>();
    private static final Map<String,String> cores = new HashMap<>();
    private static final Map<String,List<String>> preferred = new HashMap<>();
    private static final List<String> retro = Arrays.asList("com.retroarch.aarch64","com.retroarch","com.retroarch.ra32");


    private static void add(String name, String aliases, String extensions, String core, String... packages) {
        folders.put(key(name),name);
        for (String a : aliases.split(" ")) if (!a.isEmpty()) folders.put(a,name);
        for (String ext : extensions.split(" ")) if (!ext.isEmpty()) formats.put(ext,name);
        if (core != null) cores.put(name,core);
        preferred.put(name,Arrays.asList(packages));
    }
    static {
        add("3DS","n3ds nintendo3ds new3ds nintendo2ds 2ds newnintendo3ds","3ds cci cxi 3dsx",null,"org.azahar_emu.azahar","io.github.rfandango.azahar","io.github.lime3ds.android","io.github.azaharplus.android","org.citra.citra_emu");
        add("NDS","ds nintendods dsi nintendodsi ndsroms","nds dsi","melondsds","me.magnum.melondualds","me.magnum.melondualds.playstore","me.magnum.melonds","com.dsemu.drastic");
        // External entries exported by Peanuts Native, independent of Switch ROMs.
        add("Peanuts Native","peanuts","nup nutshell",null,"dev.nxnative.android.peanuts","dev.nxnative.android","dev.nxnative.android.play","dev.nxnative.android.peanuts.plus");
        add("Switch","nsw nintendoswitch nx nintendoswitchgames","xci nsp nro",null,"dev.eden.eden_emulator","org.yuzu.yuzu_emu","org.yuzu.yuzu_emu.ea");
        add("GameCube","gc ngc nintendogamecube","gcm","dolphin","org.dolphinemu.dolphinemu","org.dolphinemu.handheld","org.dolphinemu.mmjr","org.dolphinemu.mmjr3");
        add("Wii","nintendowii","wbfs","dolphin","org.dolphinemu.dolphinemu","org.dolphinemu.handheld","org.dolphinemu.mmjr","org.dolphinemu.mmjr3");
        add("Wii U","nintendowiiu","wua wud wux rpx","cemu","info.cemu.cemu");
        add("PS1","psx psone playstation sonyplaystation ps playstation1 sonyplaystation1 sonypsx sonyps1","", "pcsx_rearmed","com.nanodata.armsx","com.nanodata.armsx1","com.github.stenzek.duckstation");
        add("PS2","playstation2 sonyplaystation2 sonyps2","", "armsx2","come.nanodata.armsx2","come.nanodata.armsx2.debug","xyz.aethersx2.android");
        add("PS3","playstation3 sonyplaystation3 sonyps3","",null,"com.armsx3","com.armsx3.play");
        add("PSP","playstationportable sonyplaystationportable sonypsp pspminis","zso","ppsspp","org.ppsspp.ppsspp","org.ppsspp.ppssppgold");
        add("Dreamcast","dc segadreamcast","cdi gdi","flycast","com.flycast.emulator","io.recompiled.redream");
        add("NAOMI","naomi2 atomiswave seganaomi seganaomi2 sammyatomiswave","", "flycast","com.flycast.emulator");
        add("NES","famicom fc nintendoentertainmentsystem","nes fds","fceumm");
        add("SNES","sfc superfamicom supernintendo supernintendoentertainmentsystem nintendosnes snesmsu1","sfc smc fig","snes9x");
        add("N64","nintendo64","v64 z64 n64","mupen64plus_next","org.mupen64plusae.v3.fzurita","org.mupen64plusae.v3.fzurita.pro");
        add("GB","gameboy nintendogameboy","gb","gambatte");
        add("GBC","gameboycolor nintendogameboycolor","gbc","gambatte");
        add("GBA","gameboyadvance nintendogameboyadvance","gba","mgba");
        add("Genesis","md megadrive segagenesis segamegadrive","gen smd","genesis_plus_gx");
        add("Master System","sms segamastersystem","sms","genesis_plus_gx");
        add("Game Gear","gg segagamegear","gg","genesis_plus_gx");
        add("Sega CD","megacd segamegacd mcd","", "genesis_plus_gx");
        add("Saturn","segasaturn","", "mednafen_saturn","org.devmiyax.yabasanshioro2.pro","org.devmiyax.yabasanshioro2");
        add("Arcade","mame fbneo cps1 cps2 cps3 neogeo mame2003plus mame2003 fba finalburnneo finalburnalpha capcomplaysystem","", "fbneo");
        add("PC Engine","pce turbografx16 tg16 necpcengine","pce","mednafen_pce_fast");
        add("Atari 2600","a2600","a26","stella");
        add("Atari 7800","a7800","a78","prosystem");
        add("Lynx","atarilynx","lnx","handy");
        add("WonderSwan","ws wsc wonderswancolor","ws wsc","mednafen_wswan");
        add("Virtual Boy","vb nintendovirtualboy","vb","mednafen_vb");
        add("Neo Geo Pocket","ngp ngpc snkneogeopocket neogeopocketcolor","ngp ngc","mednafen_ngp");
        add("Sega 32X","32x megadrive32x genesis32x","32x","picodrive");
        add("SG-1000","segasg1000 sg1k","sg","gearsystem");
        add("PC Engine CD","pcecd tg16cd tgcd turbografxcd necpcenginecd","", "mednafen_pce_fast");
        add("SuperGrafx","sgx pcsupergrafx necsupergrafx","sgx","mednafen_supergrafx");
        add("PC-FX","necpcfx","", "mednafen_pcfx");
        add("3DO","panasonic3do 3dointeractivemultiplayer","", "opera");
        add("CD-i","philipscdi philipscdinteractive","", "same_cdi");
        add("Atari 5200","a5200","a52","a5200");
        add("Atari Jaguar","jag jaguar","j64 jag","virtualjaguar");
        add("Atari ST","atariste","stx","hatari");
        add("Atari 800","atari8bit a800 atarixe atarixl","atr atx xex","atari800");
        add("Amiga","commodoreamiga amiga500 amiga1200 amigacd32 cd32 amigacdtv","adf adz ipf","puae");
        add("C64","commodore64 c64dtv","d64 d71 d81 g64 t64","vice_x64");
        add("MSX","msx1 msx2 msx2plus msxturbor","mx1 mx2","bluemsx");
        add("ZX Spectrum","spectrum zxs sinclairzxspectrum","z80 tzx","fuse");
        add("Amstrad CPC","cpc cpc464 cpc6128","cdt","cap32");
        add("ColecoVision","coleco","col","gearcoleco");
        add("Intellivision","intv mattelintellivision","int","freeintv");
        add("Vectrex","gcevectrex","vec","vecx");
        add("Odyssey 2","odyssey odyssey2 videopac magnavoxodyssey2","", "o2em");
        add("Pokémon Mini","pokemini pokemonmini nintendopokemonmini","min","pokemini");
        add("Game & Watch","gw gameandwatch nintendogamewatch","mgw","gw");
        add("DOS","msdos dosbox dosboxpure","dosz","dosbox_pure");
        add("ScummVM","scumm","scummvm","scummvm");
        add("Doom","prboom doom2","", "prboom");
        add("Sharp X68000","x68000 x68k","dim","px68k");
        add("PC-88","pc8801 necpc88","", "quasi88");
    }
    // File types shared with non-game data are only valid inside specific platform folders.
    private static final Map<String,Set<String>> scoped = new HashMap<>();
    private static void allow(String system,String extensions) {
        scoped.put(system,new HashSet<>(Arrays.asList(extensions.split(" "))));
    }
    static {
        allow("Genesis","md");
        allow("Wii","wad");
        allow("Doom","wad");
        allow("Atari ST","st msa");
        allow("Atari 800","car cas rom");
        allow("Amiga","lha hdf");
        allow("C64","prg tap crt");
        allow("MSX","rom dsk cas");
        allow("ZX Spectrum","sna tap dsk");
        allow("Amstrad CPC","sna dsk");
        allow("ColecoVision","rom");
        allow("Intellivision","rom");
        allow("Sharp X68000","d88 hdf xdf");
        allow("PC-88","d88");
    }
    private static String key(String name) {
        return name.toLowerCase(Locale.ROOT).replaceAll("[^a-z0-9]","");
    }
    private static final Set<String> shared = new HashSet<>(Arrays.asList(
        "iso chd m3u cue pbp bin cso zip 7z rvz gcz tgc wia img nrg mdf".split(" ")));
    static String system(String relativePath) {
        String[] parts = relativePath.split("/");
        if (parts.length==0) return null;
        String file = parts[parts.length-1];
        int dot = file.lastIndexOf('.');
        if (dot <= 0 || file.startsWith(".")) return null;
        String ext = file.substring(dot+1).toLowerCase(Locale.ROOT);
        String specific = formats.get(ext);
        if (specific != null) return specific;
        if (ext.equals("md") && Arrays.asList("readme","license","changelog","notes").contains(file.substring(0,dot).toLowerCase(Locale.ROOT))) return null;
        boolean generic = shared.contains(ext);
        for (int i = parts.length-2; i >= 0; i--) {
            String folder = folders.get(key(parts[i]));
            // Native shortcuts have their own extensions, already matched above.
            if ("Peanuts Native".equals(folder)) return null;
            if (folder != null) return generic || scoped.getOrDefault(folder,Collections.emptySet()).contains(ext) ? folder : null;
        }
        return null; // Don't treat arbitrary ZIP archives as games.
    }

    // Manual routing must find the actual installed RetroArch variant even
    // when the platform has no built-in core. Auto routing must skip it then.
    private static List<String> choosePackages(String system, Set<String> installed, boolean manual) {
        Set<String> matches = new LinkedHashSet<>();
        for (String p : preferred.getOrDefault(system,Collections.emptyList()))
            if (installed.contains(p)) matches.add(p);
        if ((manual && !"Peanuts Native".equals(system)) || cores.containsKey(system))
            for (String p : retro) if (installed.contains(p)) matches.add(p);
        return new ArrayList<>(matches);
    }
    private static String coreFilename(String system, String supplied) {
        String name = supplied == null ? "" : supplied.trim();
        if (name.isEmpty()) name = cores.getOrDefault(system,"");
        name = name.replaceFirst("(?i)_libretro(?:_android)?(?:[.]so)?$", "");
        if (!name.matches("[a-zA-Z0-9_]+")) return null;
        return name + "_libretro_android.so";
    }

    Emulators(Activity activity) {
        this.activity = activity;
        pm = activity.getPackageManager();
    }
    private List<ResolveInfo> launchers() {
        try {
            Intent query = new Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER);
            List<ResolveInfo> visible = new ArrayList<>();
            for (ResolveInfo row : pm.queryIntentActivities(query,0)) {
                if (row!=null && PocketApps.available(activity,row.activityInfo)) visible.add(row);
            }
            return visible;
        } catch (SecurityException unavailable) {
            return Collections.emptyList();
        }
    }
    private JSONObject app(String pkg, String label) throws JSONException {
        JSONObject item = new JSONObject().put("id",pkg).put("uri",pkg).put("package",pkg)
            .put("hasArt",true).put("title",label).put("system","Android").put("path","");
        if (Peanuts.family(pkg)) {
            boolean verified = Peanuts.frontend(pm,pkg) != null;
            item.put("peanuts",verified);
            if (verified) {
                List<String> recent = PeanutRecents.read(activity,pkg);
                if (!recent.isEmpty()) item.put("peanutRecent",new JSONArray(recent));
            }
        }
        return item;
    }
    private ActivityInfo appTarget(String pkg, Intent intent) {
        ComponentName target = intent == null ? null : intent.getComponent();
        if (target == null || !pkg.equals(target.getPackageName())) return null;
        try {
            ActivityInfo info = pm.getActivityInfo(target,0);
            return PocketApps.available(activity,info) ? info : null;
        } catch (PackageManager.NameNotFoundException | SecurityException unavailable) {
            return null;
        }
    }

    // The Web library stores one tile per package. If two launcher entries
    // disagree, show the activity Android will open, not the first label sorted.
    private List<ResolveInfo> appRows() {
        Map<String,ResolveInfo> rows = new LinkedHashMap<>();
        Set<String> resolved = new HashSet<>();
        for (ResolveInfo entry : launchers()) {
            String pkg = entry.activityInfo.packageName;
            if (resolved.contains(pkg)) continue;
            ResolveInfo first = rows.putIfAbsent(pkg,entry);
            if (first==null || first.activityInfo.name.equals(entry.activityInfo.name)) continue;

            resolved.add(pkg);
            rows.remove(pkg);
            try {
                ActivityInfo target = appTarget(pkg,pm.getLaunchIntentForPackage(pkg));
                if (target==null) continue;
                ResolveInfo chosen = new ResolveInfo();
                chosen.activityInfo = target;
                rows.put(pkg,chosen);
            } catch (RuntimeException unavailable) {
                // This package changed during discovery. Continue with the others.
            }
        }
        List<ResolveInfo> result = new ArrayList<>(rows.values());
        result.sort(new ResolveInfo.DisplayNameComparator(pm));
        return result;
    }

    String apps() {
        JSONArray result = new JSONArray();
        Set<String> seen = new HashSet<>();
        for (ResolveInfo r : appRows()) {
            String p = r.activityInfo.packageName;
            try {
                result.put(app(p,r.loadLabel(pm).toString()));
                seen.add(p);
            } catch (JSONException | RuntimeException ignored) { }
        }
        // Explicit package visibility also covers builds without a launcher icon.
        for (String p : preferred.get("Peanuts Native")) {
            if (seen.contains(p)) continue;
            try {
                JSONObject found = app(p,"Peanuts Native");
                if (!found.optBoolean("peanuts")) continue;
                boolean shortcutOnly = appTarget(p,pm.getLaunchIntentForPackage(p))==null;
                result.put(found.put("shortcutOnly",shortcutOnly));
            } catch (JSONException | RuntimeException ignored) { }
        }
        return result.toString();
    }
    private Set<String> enabledLaunchers() {
        Set<String> installed = new HashSet<>();
        for (ResolveInfo r : launchers()) installed.add(r.activityInfo.packageName);
        return installed;
    }

    List<String> choices(String system, boolean manual) {
        Set<String> visible = enabledLaunchers();
        if ("Peanuts Native".equals(system))
            return Peanuts.installed(pm,preferred.get(system),visible);
        return choosePackages(system,visible,manual);
    }

    // Query once on the worker. Match the same package order used at launch.
    String readiness(String token) {
        JSONObject result = new JSONObject();
        try {
            result.put("token",token);
            Set<String> installed = enabledLaunchers();
            List<String> peanuts = Peanuts.installed(pm,preferred.get("Peanuts Native"),installed);
            installed.removeIf(Peanuts::family);
            installed.addAll(peanuts);
            JSONObject automatic = new JSONObject();
            for (String system : preferred.keySet()) {
                List<String> options = "Peanuts Native".equals(system) ? peanuts : choosePackages(system,installed,false);
                if (!options.isEmpty()) automatic.put(system,options.get(0));
            }
            result.put("automatic",automatic).put("installed",new JSONArray(installed));
        } catch (JSONException | RuntimeException unavailable) {
            // A token without the list tells the UI to show saved choices only.
            result.remove("installed");
        }
        return result.toString();
    }
    String candidates(String system, String token) {
        JSONObject result = new JSONObject();
        try {
            result.put("system",system).put("token",token);
            result.put("packages",new JSONArray(choices(system,true)));
        } catch (JSONException | RuntimeException unavailable) {
            // A tagged reply without packages lets this chooser offer a retry.
            result.remove("packages");
        }
        return result.toString();
    }

    private void target(Intent i, String p, String... names) {
        for (String name : names) {
            ComponentName component = new ComponentName(p,name);
            try {
                ActivityInfo info = pm.getActivityInfo(component,0);
                if (info.enabled && info.exported) {
                    i.setComponent(component);
                    return;
                }
            } catch (PackageManager.NameNotFoundException ignored) { }
        }
    }
    // FRONTENDS.md accepts a title_id for a game already on Peanuts Home.
    // Never send a path, a document grant, or a caller-supplied activity name.
    String launchPeanut(String pkg, Object titleId) {
        if (!(titleId instanceof String id) || !id.matches("[A-Fa-f0-9]{16}"))
            return "Check the 16-digit Peanuts title ID.";
        try {
            ComponentName target = Peanuts.frontend(pm,pkg);
            if (target == null || (!preferred.get("Peanuts Native").contains(pkg) && !enabledLaunchers().contains(pkg)))
                return "Peanuts build unavailable. Refresh apps and choose an installed build.";
            activity.startActivity(new Intent().setComponent(target)
                .putExtra("title_id",id.toUpperCase(Locale.ROOT)));
            return "";
        } catch (RuntimeException unavailable) {
            return "Could not open Peanuts Native. Check the installed build.";
        }
    }

    String launch(String uri, String system, String packageOverride, String core) {
        try {
            if ("Android".equals(system)) {
                if (activity.getPackageName().equals(uri)) return "Already on Home";
                Intent app = pm.getLaunchIntentForPackage(uri);
                if (appTarget(uri,app)==null) return "App unavailable. Refresh Android apps.";
                activity.startActivity(app);
                return "";
            }
            Uri game = Uri.parse(uri);
            if (!"content".equals(game.getScheme())) return "Rescan your ROM folder.";
            String chosen = packageOverride == null ? "" : packageOverride.trim();
            if (!chosen.isEmpty()) return launchCandidate(game,system,chosen,core);
            List<String> options = choices(system,false);
            if (options.isEmpty()) return "Choose an installed emulator for "+system+".";
            for (String candidate : options) {
                try {
                    return launchCandidate(game,system,candidate,core);
                } catch (ActivityNotFoundException unavailable) {
                    // Only auto-selection may try another app. Never retry a denied URI grant.
                }
            }
            return "No compatible activity found. Check emulator settings for "+system+".";
        } catch (ActivityNotFoundException e) {
            return "No compatible activity. Check the emulator package and file type.";
        } catch (SecurityException e) {
            return "Access denied. Reselect the folder and configure the emulator.";
        } catch (RuntimeException e) {
            return "Could not launch. Check your emulator settings.";
        }
    }

    private String launchCandidate(Uri game, String system, String chosen, String core) {
        String uri = game.toString();
        String p = chosen.split("/",-1)[0];
        if (p.isEmpty() || p.equals(activity.getPackageName())) return "Invalid emulator package.";
        Intent i = new Intent(Intent.ACTION_VIEW,game).setPackage(p)
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
        i.setClipData(ClipData.newRawUri("Game",game));
        if (Peanuts.family(p)) {
            // https://github.com/igawa6/peanuts-native/blob/main/peanuts-docs/development/android/FRONTENDS.md
            if (!"Peanuts Native".equals(system)) return "Choose a .nup or .nutshell entry for Peanuts Native.";
            ComponentName frontend = Peanuts.frontend(pm,p);
            if (frontend==null) throw new ActivityNotFoundException(p);
            i.setComponent(frontend);
        } else if (retro.contains(p)) {
            String library = coreFilename(system, core);
            if (library == null) return "Choose an installed RetroArch core for "+system+".";
            // Use Android's actual package data directory for this user/profile.
            String dataDir;
            try {
                dataDir = pm.getApplicationInfo(p,0).dataDir;
            } catch (PackageManager.NameNotFoundException missing) {
                throw new ActivityNotFoundException(p);
            }
            if (dataDir == null || dataDir.isEmpty()) throw new ActivityNotFoundException(p);
            i.setClassName(p,"com.retroarch.browser.retroactivity.RetroActivityFuture");
            i.putExtra("ROM",uri).putExtra("LIBRETRO",dataDir+"/cores/"+library);
        } else if (p.equals("xyz.aethersx2.android") || p.equals("com.github.stenzek.duckstation")) {
            i.setAction(Intent.ACTION_MAIN).setClassName(p,p+".EmulationActivity")
             .putExtra("bootPath",uri).putExtra("resumeState",false);
        } else if ("3DS".equals(system)) {
            target(i,p,"org.citra.citra_emu.activities.EmulationActivity",p+".activities.EmulationActivity");
        } else if ("Switch".equals(system)) {
            target(i,p,"org.yuzu.yuzu_emu.activities.EmulationActivity",p+".activities.EmulationActivity");
            if (i.getComponent()!=null) i.setAction("android.nfc.action.TECH_DISCOVERED");
        } else if (p.startsWith("org.dolphinemu.")) {
            target(i,p,"org.dolphinemu.dolphinemu.ui.main.MainActivity");
            if (i.getComponent()!=null) i.setAction(Intent.ACTION_MAIN).putExtra("AutoStartFile",uri);
        } else if (p.equals("info.cemu.cemu")) {
            target(i,p,p+".emulation.EmulationActivity");
        } else if (p.equals("me.magnum.melonds") || p.startsWith("me.magnum.melondualds")) {
            target(i,p,"me.magnum.melonds.ui.emulator.EmulatorActivity");
            if (p.startsWith("me.magnum.melondualds")) i.setAction(p+".LAUNCH_ROM");
        } else if (p.startsWith("org.mupen64plusae.v3.")) {
            target(i,p,"paulscode.android.mupen64plusae.SplashActivity");
        } else if (p.startsWith("org.devmiyax.yabasanshioro2")) {
            target(i,p,"org.uoyabause.android.Yabause");
            if (i.getComponent()!=null) i.setAction(Intent.ACTION_MAIN).putExtra("org.uoyabause.android.FileNameUri",uri);
        } else if (p.equals("com.flycast.emulator")) {
            target(i,p,p+".MainActivity",p+".NativeGLActivity","com.reicast.emulator.MainActivity");
        } else if (p.startsWith("org.ppsspp.")) {
            target(i,p,"org.ppsspp.ppsspp.PpssppActivity");
        } else if (p.equals("com.armsx3") || p.equals("com.armsx3.play")) {
            target(i,p,"com.armsx2.MainActivity","com.armsx3.MainActivity");
        } else if (p.startsWith("come.nanodata.armsx2")) {
            target(i,p,"kr.co.iefriends.pcsx2.MainActivity","kr.co.iefriends.pcsx2.activities.MainActivity");
        } else if (p.startsWith("com.nanodata.armsx")) {
            i.putExtra("bootPath",uri);
        }
        if (chosen.contains("/") && !Peanuts.family(p)) {
            ComponentName explicit = ComponentName.unflattenFromString(chosen);
            if (explicit == null) return "Use package/.Activity.";
            i.setComponent(explicit);
        }
        activity.startActivity(i);
        return "";
    }
}
