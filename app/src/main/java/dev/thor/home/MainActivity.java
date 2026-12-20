package dev.thor.home;

import android.app.Activity;
import android.app.KeyguardManager;
import android.widget.FrameLayout;
import android.content.*;
import android.graphics.Bitmap;
import android.net.Uri;
import android.util.LruCache;
import android.os.*;
import android.provider.Settings;
import android.view.*;
import android.webkit.*;
import org.json.*;
import java.io.*;
import java.util.concurrent.*;

public final class MainActivity extends Activity {
    private static final String BASE="https://appassets.androidplatform.net/";
    private final ExecutorService worker=Executors.newSingleThreadExecutor();
    // Entries in these caches can outlive a requesting WebView or presentation.
    // Never recycle a bitmap still referenced by the native lower display.
    private final LruCache<String,Bitmap> images=new LruCache<String,Bitmap>(8*1024*1024){
        @Override protected int sizeOf(String id,Bitmap b){return b.getAllocationByteCount();}
    };
    private final LruCache<String,byte[]> encoded=new LruCache<String,byte[]>(8*1024*1024){
        @Override protected int sizeOf(String id,byte[] b){return b.length;}
    };
    private final Semaphore renderSlots=new Semaphore(2);
    private volatile int cacheVersion;
    private volatile boolean visible;
    private final DisplayHealth displayHealth = new DisplayHealth();

    private ConsoleDialog healthDialog;

    void showDisplayReport(){
        if(!running || !hasWindowFocus() || isFinishing() || isDestroyed() || healthDialog!=null)return;
        try{
            StartupRecord settings=startup;
            boolean lightweight=settings!=null && settings.nativeHome();
            String description=displayReport()+"\n\nPanel refresh"+hardware.refreshReport();
            ConsoleDialog.Builder builder=new ConsoleDialog.Builder(this)
                .setTitle("Display report")
                .setNegativeButton("Close",null);
            if(settings!=null){
                description=settings.nextStart(lightweight)
                    +"\nNative Home opens apps, saved games and controls without loading WebView."
                    +(lightweight && settings.needsRetry()
                        ?"\nFull library starts in recovery. Choose Retry Cartigan to try again."
                        :"\nChoose “Open full library once” to keep your startup choice.")
                    +"\n\n"+description;
                builder.setNeutralButton(lightweight?"Start with full library":"Start with Native Home",
                    (dialog,which)->{
                        if(!running||isFinishing()||isDestroyed()||startup!=settings)return;
                        if(settings.nativeHome()==lightweight)settings.nativeHome(!lightweight);
                        android.widget.Toast.makeText(this,settings.nextStart(settings.nativeHome()),
                            android.widget.Toast.LENGTH_SHORT).show();
                    });
            }
            ConsoleDialog report=builder.setMessage(description).create();
            report.setOnDismissListener(dialog->{if(healthDialog==dialog)healthDialog=null;});
            report.show();
            report.focusCancel();
            healthDialog=report;
        }catch(RuntimeException unavailable){
            if(pad!=null)pad.notice("Display information unavailable.");
        }
    }

    String displayReport() {
        if(nativeStartup)return "Native Home · WebView skipped";
        String status=displayHealth.report(interrupted);
        return virtualRenderer()?status+"\nVirtual display · Reduced motion, 90 s Home timeout":status;
    }

    private AlphaUpdates updates;
    private WebView web, stage;
    private String quickTicket="";
    private long quickRevision;
    private boolean quickDraining, quickMoving;
    private Runnable quickWatch;
    private int quickMisses;
    private boolean stageUnavailable;
    private volatile boolean rendererLost;
    private boolean retryRequested;
    private FrameLayout recoveryView;
    private FrameLayout primary, secondary;
    private boolean stageReady, swapped, running, paired;
    private boolean quickOpen, counting;
    private void syncCount(){
        boolean allow = running && quickOpen && !dispatching && !docked && !hardware.externalDisplay && !"tv".equals(display);
        if(counting==allow)return;
        counting=allow;
        if(allow)Inbox.watchCount(this,worker,n->{if(counting)emit("alertCount",Integer.toString(n));});
        else{
            Inbox.stopCount(this);
            emit("alertCount","-1");
        }
    }
    private long tileRequest;
    private void refreshQuickTiles(){
        if(!quickOpen || !running || dispatching)return;
        String ticket=quickTicket;
        long request=++tileRequest;
        // Wi-Fi and interruption-filter queries cross into system services.
        // Let the panel render before their results are available.
        worker.execute(()->{
            String states=SystemPanel.states(this);
            uiThread.post(()->{
                if(request==tileRequest && quickOpen && ticket.equals(quickTicket) &&
                        running && !dispatching && !rendererLost && !isDestroyed())
                    emit("tileStates",states);
            });
        });
    }
    private String scene;
    private boolean sceneSent;
    private static final long HANDOFF_MS=10_000L;
    private long gameHandoff;
    private boolean companionPending;
    private boolean dispatching;
    private String launchToken="",launchId="";
    private int launchSession=-1;
    private void failLaunch(String token,String message){
        emit("launchFailed",new JSONArray().put(token).put(message).toString());
    }
    // Android pauses even a foreground singleTask activity before delivering a new intent.
    private boolean pendingHome, leavingForLaunch;
    @Override protected void onNewIntent(Intent intent){
        super.onNewIntent(intent);
        setIntent(intent);
        pendingHome=ready && !dispatching && !leavingForLaunch && !homeChooserOpen
            && !media.active() && Intent.ACTION_MAIN.equals(intent.getAction())
            && intent.hasCategory(Intent.CATEGORY_HOME);
    }
    private void deliverHome(){
        boolean requested=pendingHome;
        pendingHome=false;
        leavingForLaunch=false;
        if(requested && ready && running && !dispatching && !media.active())
            emit("homePressed","");
    }
    private String seatedToken="";
    private final class StageBridge {
        private boolean interactive(){
            return pad==null && running && paired && stageReady && !dispatching && !isDestroyed()
                && stage!=null && stage.isShown() && scene!=null;
        }
        @JavascriptInterface public void hub(String key){
            runOnUiThread(()->{
                if(!interactive()||key==null||key.isEmpty())return;
                try{
                    JSONObject state=new JSONObject(scene);
                    if(state.optBoolean("folder",false)&&key.equals(state.optString("hubKey"))
                            &&state.optString("insertion").isEmpty())emit("stageHub",key);
                }catch(JSONException ignored){}
            });
        }
        @JavascriptInterface public void turn(String token){
            runOnUiThread(()->{
                if(!interactive()||token==null||token.isEmpty())return;
                try{
                    JSONObject state=new JSONObject(scene);
                    if(token.equals(state.optString("inspectKey"))&&!state.optBoolean("folder",true)
                            &&state.optString("id").equals(state.optString("inspectId"))
                            &&state.optString("insertion").isEmpty())emit("stageTurn",token);
                }catch(JSONException ignored){}
            });
        }
        @JavascriptInterface public void activate(String id){
            runOnUiThread(()->{
                if(!interactive()||id==null||id.isEmpty())return;
                try{
                    JSONObject state=new JSONObject(scene);
                    if(!state.optBoolean("folder",true)&&id.equals(state.optString("id"))
                            &&state.optString("insertion").isEmpty())emit("stageTap",id);
                }catch(JSONException ignored){}
            });
        }
        @JavascriptInterface public void slot(String token, int width, long started){
            runOnUiThread(()->{
                if(!interactive() || token==null || token.isEmpty() || token.equals(seatedToken)
                        || width<1 || width>8192) return;
                try{
                    if(token.equals(new JSONObject(scene).optString("insertion")))
                        emit("stageSlot",new JSONArray().put(token).put(width).put(started).toString());
                }catch(JSONException ignored){}
            });
        }
        @JavascriptInterface public void seated(String token){
            runOnUiThread(()->{
                if(!interactive()||token==null||token.isEmpty()||token.equals(seatedToken))return;
                try{
                    if(token.equals(new JSONObject(scene).optString("insertion"))){
                        seatedToken=token;
                        emit("stageSeated",token);
                    }
                }catch(JSONException ignored){}
            });
        }
        @JavascriptInterface public void skip(){
            runOnUiThread(()->{if(interactive())emit("stageSkip","");});
        }
    }

    private Hardware hardware;
    private PeanutFolder peanutFolder;
    private ManualPicker manuals;
    private Storage storage;
    private Emulators emulators;
    private Services services;
    private MediaHub media;
    private PlayClock clock;
    private LocalRoom rooms;
    private AchievementBook achievements;
    private ScreenPalette lights;
    private boolean ready,docked;
    private volatile int profileSession; // Written on UI, read by manual imports. Never persisted.
    private volatile int sequence;
    private String display="auto";
    private final LaunchGate entrance=new LaunchGate();
    private FrameLayout shell;
    private AynPanel aynPanel;
    private boolean aynNight, aynMotion;
    private VolumeMeter volumeMeter;
    private KeyboardSetup keyboardSetup;
    private SessionDsp audioDsp;
    private LaunchPanel pad;
    private RescueLibrary rescue;
    private RecoveryDesk desk;
    private boolean startedWeb, profileApplied, libraryDrawn;
    private WebView artDrawn, artPending;
    private long startupDeadline;
    private final Runnable offerApps=()->{
        if(running && !rendererLost && !isFinishing() && !isDestroyed() && entrance.reveal())
            presentActions(false);
    };
    private long startupBuild(){
        try {
            return getPackageManager().getPackageInfo(getPackageName(),0).getLongVersionCode();
        } catch (android.content.pm.PackageManager.NameNotFoundException | RuntimeException unavailable) {
            return 0;
        }
    }
    private StartupRecord startup;
    private boolean checkingStartup, checkedStartup, interrupted, nativeStartup;
    private boolean manualStartup;
    private void captureRetry(){
        // Android releases the retained object by the first resumed frame.
        manualStartup=Boolean.TRUE.equals(getLastNonConfigurationInstance());
    }
    // Only a deliberate Retry in this live activity can bypass the guard.
    // A saved bundle might be restored after process death, so do not use it.
    @Override public Object onRetainNonConfigurationInstance(){
        return retryRequested ? Boolean.TRUE : null;
    }
    private final Runnable beginWeb=this::prepareStartup;
    private void prepareStartup(){
        if(!running||startedWeb||checkingStartup||rendererLost||isDestroyed()||isFinishing())return;
        if(!shell.isLaidOut()){
            uiThread.removeCallbacks(beginWeb);
            uiThread.postDelayed(beginWeb,100);
            return;
        }
        if(nativeStartup){showNativeHome();return;}
        if(checkedStartup){startWeb();return;}
        checkingStartup=true;
        boolean retry=manualStartup;
        worker.execute(()->{
            StartupRecord record=null;
            boolean proceed=true, lightweight=false;
            try{
                record=new StartupRecord(getSharedPreferences("cartigan.startup",MODE_PRIVATE),startupBuild());
                // A manual full launch is a one-time choice. Native startup never
                // writes or clears the crash marker for a previous full launch.
                lightweight=!retry && record.nativeHome();
                proceed=lightweight || record.prepare(retry);
            }catch(RuntimeException unavailable){record=null;}
            final StartupRecord result=record;
            final boolean blocked=!proceed, useNative=lightweight;
            uiThread.post(()->{
                if(isDestroyed()||isFinishing())return;
                startup=result;
                checkingStartup=false;
                checkedStartup=true;
                nativeStartup=useNative;
                if(nativeStartup){
                    showNativeHome();
                }else if(blocked){
                    interrupted=rendererLost=true;
                    if(running)recoverDisplay();
                }else startWeb();
            });
        });
    }
    private void startWeb(){
        if(startedWeb||!running||isDestroyed()||isFinishing())return;
        startedWeb=true;
        displayHealth.reached(DisplayHealth.Step.STARTING);
        try{
            web=new WebView(this);
            DisplayPace.bind(web);
            web.setOnTouchListener((v,e)->pad!=null);
            web.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS);
            primary.addView(web,-1,-1);
            displayHealth.reached(DisplayHealth.Step.LOADING);
            configureWeb();
            restoreDisplayMode();
            routeScreens();
            watchConnection();
        }catch(RuntimeException providerFailure){
            displayHealth.setupFailed();
            if(web!=null)rendererGone(web);
            else{
                rendererLost=true;
                recoverDisplay();
            }
        }
    }
    // Give the page and the initial storage read separate foreground budgets.
    // They run in sequence. A stale page callback cannot expire a profile read.
    // Later profile changes and the native-only launch have no startup deadline.
    private Runnable connectionWatch;
    private void cancelConnectionWatch(){
        if(connectionWatch!=null)uiThread.removeCallbacks(connectionWatch);
        connectionWatch=null;
    }
    private void watchConnection(){watchStartup(false);}
    private void watchProfileRead(){watchStartup(true);}
    private boolean awaitingStartup(boolean readingProfile){
        return running && web!=null && !nativeStartup && !rendererLost &&
                pad!=null && !isFinishing() && !isDestroyed() &&
                (readingProfile ? ready && profileSession==0 : !ready);
    }
    private void watchStartup(boolean readingProfile){
        if(connectionWatch!=null || !awaitingStartup(readingProfile))return;
        WebView owner=web;
        connectionWatch=new Runnable(){
            private int lastProgress=0;
            private int extensions=0;
            @Override public void run(){
                if(connectionWatch!=this)return;
                connectionWatch=null;
                if(owner!=web || !awaitingStartup(readingProfile))return;
                // Never switch away from an active native tool or handoff.
                if(desk!=null || rescue!=null || entrance.busy() || homeChooserOpen){
                    watchStartup(readingProfile);
                    return;
                }
                // A slow provider may still be decoding the local document. Give
                // it extra time only while advancing, with a firm 90 s ceiling.
                if(!readingProfile && extensions<2){
                    int progress=owner.getProgress();
                    if(progress>lastProgress && progress<100){
                        lastProgress=progress;
                        extensions++;
                        connectionWatch=this;
                        uiThread.postDelayed(this,30000L);
                        return;
                    }
                }
                if(readingProfile)displayHealth.profileReadTimedOut();
                else displayHealth.connectionTimedOut();
                rendererGone(owner);
            }
        };
        uiThread.postDelayed(connectionWatch,30000L);
    }
    // Separate deadlines cover profile acknowledgement and the first frame.
    private Runnable frameLimit;

    // Stock virtual displays may share a CPU between the guest, audio and GLES.
    // Give the first Home draw more time. Require the same profile reply and
    // visual state callback on every device, even in this reduced mode.
    private static boolean virtualRenderer(){
        return "ranchu".equals(Build.HARDWARE) || "goldfish".equals(Build.HARDWARE);
    }
    private static long homeBudget(){return virtualRenderer() ? 90000L : 30000L;}

    private boolean startupFailed;
    private ProfileRequest pendingProfile;
    // This owner keeps neither profile JSON nor a runnable that can replay it.
    // Resume renews only the acknowledgement deadline, never the JS submission.
    private final class ProfileRequest {
        final WebView source=web;
        Runnable limit;
        void arm(){
            if(limit!=null)uiThread.removeCallbacks(limit);
            if(!running)return;
            limit=new Runnable(){
                @Override public void run(){
                    if(running&&limit==this)complete(null);
                }
            };
            uiThread.postDelayed(limit,homeBudget());
        }
        void complete(String reply){
            if(pendingProfile!=this||source!=web||rendererLost||isDestroyed()||isFinishing())return;
            cancelProfile();
            if(!"true".equals(reply)){
                startupFailed=true;
                finishOpening();
                return;
            }
            profileApplied=true;
            displayHealth.reached(DisplayHealth.Step.PROFILE);
            showLibraryAfterDraw();
        }
    }
    private void cancelProfile(){
        if(pendingProfile!=null&&pendingProfile.limit!=null)
            uiThread.removeCallbacks(pendingProfile.limit);
        pendingProfile=null;
    }
    private void applyOpeningProfile(String js){
        if(web==null||isFinishing())return;
        cancelProfile();
        clearFrameLimit();
        startupFailed=profileApplied=libraryDrawn=false;
        artDrawn=null;
        ProfileRequest request=pendingProfile=new ProfileRequest();
        request.arm();
        // receive("profile", ...) returns true only after a completed rebuild.
        try{request.source.evaluateJavascript(js,request::complete);}
        catch(RuntimeException unavailable){request.complete(null);}
    }

    private WebView frameOwner;
    private void clearFrameLimit(){
        if(frameLimit!=null)uiThread.removeCallbacks(frameLimit);
        frameLimit=null;
        frameOwner=artPending=null;
    }
    private boolean awaiting(WebView view,Runnable ticket){
        return frameLimit==ticket&&view==frameOwner&&pad!=null&&running&&!rendererLost
                &&!isDestroyed()&&!isFinishing()&&!dispatching;
    }
    private Runnable watchFrame(WebView view){
        if(view==frameOwner)return frameLimit;
        clearFrameLimit();
        frameOwner=view;
        frameLimit=new Runnable(){
            @Override public void run(){
                if(frameLimit!=this)return;
                boolean current=awaiting(view,this);
                clearFrameLimit();
                if(!current)return;
                if(view==web){
                    // No automatic recreate loop. Let the native panel offer Retry.
                    startupFailed=true;
                    finishOpening();
                }else if(view==stage&&paired){
                    // Only artwork stalled. Keep the healthy Home instance,
                    // saved screen assignment and profile. Require a fresh
                    // single-screen frame before clearing the startup marker.
                    displayHealth.artworkUnavailable();
                    stageUnavailable=true;
                    stage=null;
                    stageReady=false;
                    artDrawn=null;
                    libraryDrawn=false;
                    releaseView(view);
                    routeScreens();
                    showLibraryAfterDraw();
                }
            }
        };
        uiThread.postDelayed(frameLimit,view==web?homeBudget():10000L);
        return frameLimit;
    }
    private void showLibraryAfterDraw(){
        final WebView active=web;
        if(active==null||startupFailed||rendererLost||pad==null||isDestroyed()||!running||!profileApplied)return;
        if(libraryDrawn){finishOpening();return;}
        if(frameOwner==active)return;
        final Runnable ticket=watchFrame(active);
        try{
            active.postVisualStateCallback(1L,new WebView.VisualStateCallback(){
                @Override public void onComplete(long id){
                    if(web!=active||!awaiting(active,ticket))return;
                    clearFrameLimit();
                    libraryDrawn=true;
                    displayHealth.reached(DisplayHealth.Step.FRAME);
                    finishOpening();
                }
            });
        }catch(RuntimeException unavailable){ticket.run();}
    }
    private void finishOpening(){
        // Neither an editor nor a native Browse games session may be torn
        // down by a late renderer callback. Dismissal retries the handoff.
        if(desk!=null||rescue!=null||entrance.busy()||homeChooserOpen)return;
        if(!running||pad==null||!ready||rendererLost||web==null||isDestroyed()||isFinishing())return;
        if(startupFailed){
            displayHealth.openingFailed(profileApplied);
            rendererGone(web);
            return;
        }
        if(!libraryDrawn)return;
        if(paired && stage!=null && artDrawn!=stage){
            final WebView artwork=stage;
            // Include a missing onPageFinished or scene in the same budget.
            final Runnable ticket=watchFrame(artwork);
            if(!stageReady||scene==null||artPending==stage)return;
            artPending=artwork;
            try{
                artwork.postVisualStateCallback(2L,new WebView.VisualStateCallback(){
                    @Override public void onComplete(long id){
                        if(stage!=artwork||!paired||!awaiting(artwork,ticket))return;
                        clearFrameLimit();
                        artDrawn=artwork;
                        finishOpening();
                    }
                });
            }catch(RuntimeException unavailable){ticket.run();}
            return;
        }
        clearFrameLimit();
        if(!entrance.finish())return;
        displayHealth.reached(DisplayHealth.Step.VISIBLE);
        closeRescue();
        if(startup!=null)startup.drawn();
        uiThread.removeCallbacks(offerApps);
        pad.clearPress();
        shell.removeView(pad);
        pad=null;
        primary.setDescendantFocusability(ViewGroup.FOCUS_AFTER_DESCENDANTS);
        web.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_AUTO);
        web.requestFocus();
    }
    private void openPocket(){
        if(!running||isFinishing()||isDestroyed()||homeChooserOpen||retryRequested||!entrance.routed())return;
        try{
            startActivity(new Intent(this,PocketActivity.class)
                    .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
        }catch(RuntimeException unavailable){
            entrance.returned();
            if(pad!=null)pad.notice("Could not open apps. Choose Android Home settings.");
        }
    }
    KeyboardSetup controlKeyboard(){return keyboardSetup;}
    SessionDsp controlDsp(){return audioDsp;}

    private void openDesk(){
        if(!running||desk!=null||pad==null||rescue!=null||retryRequested||!entrance.canOpen()
                ||isDestroyed()||isFinishing()||!hasWindowFocus())return;
        try{
            RecoveryDesk panel=new RecoveryDesk(this,this::closeDesk);
            shell.addView(panel,-1,-1);
            desk=panel;
            OutsideVolume.restoreMeter(this,volumeMeter);
            volumeMeter.bringToFront();
            pad.clearPress();
            pad.setVisibility(View.INVISIBLE);
            panel.activate();
        }catch(RuntimeException unavailable){
            closeDesk();
            if(pad!=null)pad.notice("Controls unavailable. You can still open Android apps.");
        }
    }
    private void closeDesk(){
        RecoveryDesk panel=desk;
        if(panel==null)return;
        desk=null;
        panel.disarm();
        shell.removeView(panel);
        if(pad!=null){
            pad.setVisibility(View.VISIBLE);
            pad.focusControls();
            if(nativeStartup){
                OutsideVolume.restoreMeter(this,volumeMeter);
                reportAyn();
            }
        }
        finishOpening();
    }
    private void openRescue(){
        if(!running||pad==null||isFinishing()||isDestroyed()||homeChooserOpen||retryRequested
                ||!entrance.canOpen()||rescue!=null)return;
        try{
            RescueLibrary shelf=new RescueLibrary(this);
            rescue=shelf;
            shelf.setOnDismissListener(dialog->{
                if(rescue!=shelf)return;
                rescue=null;
                if(running&&pad!=null){
                    finishOpening();
                    if(pad!=null)pad.focusLibrary();
                }
            });
            shelf.show();
        }catch(RuntimeException unavailable){
            closeRescue();
            if(pad!=null)pad.notice("Could not read your library. Check storage and retry.");
        }
    }
    private void closeRescue(){
        RescueLibrary active=rescue;
        rescue=null;
        if(active!=null)active.dismiss();
    }
    private void showNativeHome(){
        if(!running || !entrance.lost())return;
        // Use the existing, terminal native actions state without recording a failure.
        uiThread.removeCallbacks(offerApps);
        pad.nativeHome();
        OutsideVolume.restoreMeter(this,volumeMeter);
        presentActions(true);
        reportAyn();
    }

    private void presentActions(boolean lost){
        // Native Home and recovery have no paired content. A slow but
        // healthy launch may still be presenting its first artwork frame.
        if(lost)hardware.mode("off");
        if(pad==null){
            pad=new LaunchPanel(this,this::recoveryKey);
            shell.addView(pad,-1,-1);
        }
        pad.clearPress();
        pad.actions(lost,this::openPocket,this::openRescue,this::openDesk,this::retryLauncher,()->{
            if(!running||retryRequested||isFinishing()||isDestroyed()||!entrance.canOpen())return;
            openHomeSettings();
            if(!homeChooserOpen && pad!=null)pad.notice("Open Android Settings → Apps → Default apps → Home app.");
        });
    }

    @Override protected void onCreate(Bundle bundle){
        super.onCreate(bundle);
        setVolumeControlStream(android.media.AudioManager.STREAM_MUSIC);
        updates=new AlphaUpdates(this,this::emit);
        OutsideVolume.migrateAynChoice(this, false);
        captureRetry();
        shell=new FrameLayout(this);
        primary=new FrameLayout(this);
        shell.addView(primary,-1,-1);
        primary.setDescendantFocusability(ViewGroup.FOCUS_BLOCK_DESCENDANTS);
        pad=new LaunchPanel(this,this::recoveryKey);
        shell.addView(pad,-1,-1);
        volumeMeter=new VolumeMeter(shell);
        OutsideVolume.restoreMeter(this,volumeMeter);
        keyboardSetup=new KeyboardSetup(this,this::emit);
        audioDsp=new SessionDsp(this,this::emit);
        setContentView(shell);
        // Activity moves can leave dock and presentation flags unchanged. Check
        // the actual display before the first frame on a different host.
        primary.getViewTreeObserver().addOnPreDrawListener(this::guardQuickFrame);
        startupDeadline=SystemClock.uptimeMillis()+5000;
        shell.getViewTreeObserver().addOnPreDrawListener(()->{
            if(aynPanel!=null && !hasUpperWindow())closeAynPanel();
            return true;
        });
        hardware=new Hardware(this, this::controllerInput, state->{
            docked=state;
            if(state || hardware.externalDisplay)Inbox.close(MainActivity.this);
            routeScreens();
            emit("dock",Boolean.toString(docked||hardware.externalDisplay));
        },slot->{secondary=slot;routeScreens();});
        hardware.onPaceChanged=()->{
            DisplayPace.refresh(web);
            DisplayPace.refresh(stage);
            DisplayPace.refresh(volumeMeter);
        };
        storage=new Storage(this,this::emit);
        peanutFolder=new PeanutFolder(this,storage::profileIdentity,worker,this::emit);
        manuals=new ManualPicker(this,storage,worker,this::emit,()->rendererLost ? -1 : profileSession);
        services=new Services(this,storage,this::emit);
        emulators=new Emulators(this);
        media=new MediaHub(this);
        clock=new PlayClock(this);
        rooms=new LocalRoom(this);
        achievements=new AchievementBook(this);
        lights=new ScreenPalette(this,this::emit);
    }
    private void configureWeb(){
        WebSettings settings=web.getSettings();
        settings.setJavaScriptEnabled(true);
        settings.setAllowFileAccess(false);
        settings.setAllowContentAccess(false);
        settings.setMediaPlaybackRequiresUserGesture(false);
        web.addJavascriptInterface(new Bridge(),"Thor");
        web.setWebViewClient(localClient());
        web.loadUrl(BASE+"index.html");
    }
    // Android calls once per affected WebView, possibly in either order.
    private void rendererGone(WebView failed){
        if(failed==null)return;
        if(failed==web){
            web=null;
            rendererLost=true;
            ready=quickOpen=paired=pendingHome=dispatching=false;
            quickTicket=""; quickDraining=quickMoving=false; quickRevision++;
            if (quickWatch != null) uiThread.removeCallbacks(quickWatch);
            quickWatch=null;
            scene=null;
            gameHandoff=0;
            sequence++;
            uiThread.removeCallbacks(handoffTimeout);
            syncCount();
            hardware.focusLost();
        }else if(failed==stage){
            stage=null;
            artPending=artDrawn=null;
            stageReady=false;
            stageUnavailable=true;
        }else return;
        releaseView(failed);
        // Allow a shared renderer to report its other affected owner first.
        uiThread.removeCallbacks(afterLoss);
        if(!isDestroyed()&&!isFinishing())uiThread.post(afterLoss);
    }
    private static void releaseView(WebView view){
        if(view==null)return;
        attach(view,null);
        view.destroy();
    }
    private final Runnable afterLoss=this::recoverDisplay;
    private void recoverDisplay(){
        if(!running||isDestroyed()||isFinishing())return;
        if(web!=null){
            // The existing dual=false event cancels an unfinished cartridge insertion.
            routeScreens();
            return;
        }
        if(stage!=null&&stage.getParent()!=null){
            attach(stage,null);
            stage.onPause();
        }
        if(recoveryView==null)showRecovery();
    }
    private void retryLauncher(){
        if(!running||retryRequested||homeChooserOpen||isDestroyed()||isFinishing()||web!=null)return;
        retryRequested=true;
        recreate();
    }
    private void showRecovery(){
        cancelConnectionWatch();
        cancelProfile();
        clearFrameLimit();
        uiThread.removeCallbacks(offerApps);
        if(!entrance.lost())return;
        if(startup!=null&&!interrupted)startup.failed();
        primary.setDescendantFocusability(ViewGroup.FOCUS_BLOCK_DESCENDANTS);
        presentActions(true);
        if(interrupted)pad.notice("Last startup didn’t finish. Your games and apps are still available.");
        else if(displayHealth.missedProfileRead())
            pad.notice("Profile took too long. Check storage, then retry.");
        else if(displayHealth.missedConnection())
            pad.notice("Home didn't connect. Retry Cartigan or use the controls below.");
        recoveryView=pad;
    }
    // Button A is not a confirm key on every firmware. Use native press tracking
    // so orphaned releases or a held button cannot automatically trigger retry.
    private boolean recoveryKey(View view,int code,KeyEvent event){
        if(code!=KeyEvent.KEYCODE_BUTTON_A)return false;
        if(event.getAction()==KeyEvent.ACTION_DOWN&&event.getRepeatCount()==0)
            view.setPressed(true);
        if(event.getAction()==KeyEvent.ACTION_UP){
            boolean pressed=view.isPressed();
            view.setPressed(false);
            if(pressed&&!event.isCanceled()&&hasWindowFocus())view.performClick();
        }
        return true;
    }
    private WebViewClient localClient(){
        return new WebViewClient(){
            @Override public boolean onRenderProcessGone(WebView view,RenderProcessGoneDetail detail){
                if (view != null && (view == web || view == stage))
                    displayHealth.exited(view == web, detail);
                rendererGone(view);
                return true;
            }
            @Override public void onPageStarted(WebView view,String url,Bitmap icon){
                if(view==web)manuals.reset();
            }
            @Override public void onPageFinished(WebView view,String url){
                if (view == web && (BASE+"index.html").equals(url))
                    displayHealth.reached(DisplayHealth.Step.PAGE);
                if(view==stage && (BASE+"stage.html").equals(url)){
                    stageReady=true;
                    showScene();
                }
            }
            @Override public boolean shouldOverrideUrlLoading(WebView w,WebResourceRequest r){return true;}
            @Override public WebResourceResponse shouldInterceptRequest(WebView w,WebResourceRequest r){
                Uri u=r.getUrl();
                if(u.toString().startsWith(BASE)){
                    String path=u.getLastPathSegment();
                    try{
                        if("brand.webp".equals(path))return new WebResourceResponse("image/webp",null,getAssets().open(path));
                        if(u.getPath().startsWith("/cover/")){
                            byte[] image=render(path);
                            if(image!=null){
                                WebResourceResponse response=new WebResourceResponse(
                                    "wallpaper".equals(path)?"image/jpeg":"image/png",null,new ByteArrayInputStream(image));
                                response.setResponseHeaders(java.util.Collections.singletonMap("Cache-Control","no-store"));
                                return response;
                            }
                        } else if(path!=null && path.matches("[a-z]+[.](js|css|html)")){
                            String mime=path.endsWith(".js")?"application/javascript":path.endsWith(".css")?"text/css":"text/html";
                            return new WebResourceResponse(mime,"UTF-8",getAssets().open(path));
                        }
                    }catch(IOException ignored){}
                }
                return new WebResourceResponse("text/plain","UTF-8",null);
            }
        };
    }
    private static void attach(WebView view,FrameLayout target){
        if(view.getParent()==target)return;
        if(view.getParent() instanceof ViewGroup old)old.removeView(view);
        if(target!=null)target.addView(view,-1,-1);
    }
    private boolean quickHost(){
        Display d=primary.getDisplay();
        if(d==null||!d.isValid()||d.getState()!=Display.STATE_ON)return false;
        Display.Mode m=d.getMode();
        int w=Math.max(m.getPhysicalWidth(),m.getPhysicalHeight());
        int h=Math.min(m.getPhysicalWidth(),m.getPhysicalHeight());
        // A launcher task can itself be moved onto the Thor's lower display.
        // Never infer "upper" from the absence of a secondary Presentation.
        if(w==1240&&h==1080)return false;
        return d.getDisplayId()==Display.DEFAULT_DISPLAY ||
                ((d.getFlags()&Display.FLAG_PRIVATE)==0 &&
                 (d.getFlags()&Display.FLAG_PRESENTATION)!=0 && w>=1.33*h);
    }
    private boolean quickAttached(){
        return web!=null && web.getParent()==primary && web.isAttachedToWindow() &&
                quickHost() && web.getDisplay()!=null &&
                web.getDisplay().getDisplayId()==primary.getDisplay().getDisplayId();
    }
    private boolean guardQuickFrame(){
        if((quickOpen||quickDraining) && !quickAttached() && web!=null){
            web.setVisibility(View.INVISIBLE);
            if(quickOpen)closeQuick(true);
        }
        return true;
    }
    // A WebView moved between displays can draw its previous surface before the
    // new document state is ready. Keep it attached but invisible during the move.
    private void cancelQuickFrame() {
        quickRevision++;
        if (quickWatch != null) uiThread.removeCallbacks(quickWatch);
        quickWatch = null;
    }

    private boolean currentFrame(WebView owner, long revision) {
        return owner == web && revision == quickRevision && !rendererLost && !isDestroyed() && !isFinishing();
    }

    private void waitQuickFrame() {
        if (!running || dispatching || media.active() || web == null || quickWatch != null) return;
        WebView owner = web;
        long revision = ++quickRevision;
        quickWatch = () -> {
            if (!currentFrame(owner, revision)) return;
            cancelQuickFrame();
            if (quickOpen) closeQuick(true);
            else if (running && !dispatching && !media.active()) {
                // A missed fence can be retried. Never guess that a stale Quick frame
                // is safe to display below. Use the native recovery view if wedged.
                if (++quickMisses == 1) waitQuickFrame();
                else rendererGone(owner);
            }
        };
        uiThread.postDelayed(quickWatch, 1100);
        String probe = "window.confirmQuickFrame(" + JSONObject.quote(quickTicket) + ")";
        try {
            owner.evaluateJavascript(probe, result -> {
                if (!currentFrame(owner, revision) || !"true".equals(result)) return;
                try {
                    owner.postVisualStateCallback(revision, new WebView.VisualStateCallback() {
                        @Override public void onComplete(long id) {
                            if (!currentFrame(owner, id)) return;
                            cancelQuickFrame();
                            if (quickOpen) {
                                if (!running || dispatching || media.active() || !quickAttached()) {
                                    closeQuick(true);
                                    return;
                                }
                            } else {
                                if (!running || dispatching || media.active()) return;
                                quickDraining = quickMoving = false;
                                routeScreens(); // Move the still-hidden clean frame first.
                            }
                            if (owner == web) owner.setVisibility(View.VISIBLE);
                        }
                    });
                } catch (RuntimeException lostSurface) { /* The watchdog owns recovery. */ }
            });
        } catch (RuntimeException lostRenderer) { /* The watchdog owns recovery. */ }
    }

    private void closeQuick(boolean denied) {
        cancelQuickFrame();
        String ticket = quickTicket;
        quickTicket = "";
        quickOpen = false;
        quickDraining = true;
        quickMisses = 0;
        if (quickMoving || denied) web.setVisibility(View.INVISIBLE);
        syncCount();
        if (denied) emit("quickDenied", ticket);
        waitQuickFrame();
    }

    private void quickSurface(boolean open, String ticket) {
        if (!open) {
            if (quickOpen && quickTicket.equals(ticket)) closeQuick(false);
            return;
        }
        if (ticket.isEmpty() || !ready || !running || dispatching || media.active() || web == null ||
                rendererLost || isFinishing() || isDestroyed() || !quickHost()) {
            guardQuickFrame();
            emit("quickDenied", ticket);
            return;
        }
        if (quickOpen && quickTicket.equals(ticket)) return;
        cancelQuickFrame();
        quickMoving = quickDraining || web.getParent() != primary || web.getVisibility() != View.VISIBLE;
        if (quickMoving) web.setVisibility(View.INVISIBLE);
        quickTicket = ticket;
        quickOpen = true;
        quickDraining = false;
        routeScreens();
        if (!quickAttached()) { closeQuick(true); return; }
        emit("quickReady", ticket);
        if (quickMoving) waitQuickFrame();
    }
    // The launcher keeps one JS context, even when its display changes.
    private void routeScreens(){
        // Preserve the last primary frame while an external game takes over.
        // Never replace a seated cartridge with the grid during that handoff.
        if(!running||dispatching||web==null)return;
        boolean use=running&&!stageUnavailable&&secondary!=null&&hardware!=null&&hardware.panelEnabled&&
                !"tv".equals(display)&&!("auto".equals(display)&&docked);
        if(use&&stage==null){
            try{
                stage=new WebView(this);
                DisplayPace.bind(stage);
                stage.getSettings().setJavaScriptEnabled(true);
                stage.getSettings().setAllowFileAccess(false);
                stage.getSettings().setAllowContentAccess(false);
                stage.addJavascriptInterface(new StageBridge(),"StageBridge");
                stage.setWebViewClient(localClient());
                stage.loadUrl(BASE+"stage.html");
            }catch(RuntimeException unavailable){
                WebView partial=stage;
                stage=null;
                stageReady=false;
                stageUnavailable=true;
                use=false;
                if(partial!=null)try{partial.destroy();}catch(RuntimeException ignored){}
            }
        }
        // A transient console panel takes the physical upper display without
        // writing a new user screen assignment or creating an extra WebView.
        boolean top=swapped||quickOpen||quickDraining;
        attach(web,use&&!top?secondary:primary);
        syncCount();
        if(stage!=null){
            attach(stage,use?(top?secondary:primary):null);
            // A Quick transfer changes parents, not the artwork lifecycle.
            // Replaying resume would also restart the JS clock and scenery.
            if(paired!=use){
                if(use)stage.onResume();
                if(stageReady)stage.evaluateJavascript("window.pauseHero&&window.pauseHero("+(!use)+")",null);
                if(!use)stage.onPause();
            }
        }
        if(paired!=use){
            paired=use;
            if(ready)emit("dual",String.valueOf(use));
            if(use)showScene();
            else finishOpening();
        }
        if (quickDraining) waitQuickFrame();
    }
    private void showScene(){
        sceneSent=false;
        if(running&&!dispatching&&paired&&stageReady&&scene!=null){
            stage.evaluateJavascript("window.showHero(JSON.parse("+JSONObject.quote(scene)+"))",null);
            sceneSent=true;
        }
        finishOpening();
    }
    private void emit(String type,String data){
        runOnUiThread(()->{
            if(desk!=null && "audioDsp".equals(type))desk.audioChanged();
            if(isDestroyed()||rendererLost)return;
            if(startupFailed&&!"profile".equals(type))return;
            if("profile".equals(type)){
                if(ready)cancelConnectionWatch();
                ++profileSession;
                hardware.endGame();
                // Storage may finish switching during a launch, even while
                // Home is stopped. Keep the Android dispatch latch until a
                // pause or timeout, but release all profile-owned state now.
                clock.close();
                gameHandoff=0;
                launchId=launchToken="";
                hardware.card("","",null);
                ++sequence; // Invalidate a pending cover decode from the old library.
                manuals.reset();
                scene=null;
                services.profileChanged();
                clearImages();
            }
            else if("roms".equals(type)){services.libraryChanged();clearImages();}
            if("artSaved".equals(type) || "wallpaper".equals(type)){
                String key="wallpaper".equals(type)?"wallpaper":data;
                ++cacheVersion;
                images.remove(key); encoded.remove(key);
            }
            if("profile".equals(type)){
                try{ hardware.importControls(new JSONObject(data).optJSONObject("controls")); }
                catch(JSONException bad){ emit("status","Could not restore controller profile."); }
            }
            if(ready && !isDestroyed()){
                String js="window.receive("+JSONObject.quote(type)+","+JSONObject.quote(data)+","+profileSession+")";
                if("profile".equals(type)&&pad!=null){
                    applyOpeningProfile(js);
                }else web.evaluateJavascript(js,null);
            }
        });
    }
    private void apps(){worker.execute(()->emit("apps",emulators.apps()));}
    private void clearImages(){
        ++cacheVersion;
        encoded.evictAll(); images.evictAll();
    }
    private byte[] render(String id){
        if(id==null || id.isEmpty())return null;
        byte[] hit=encoded.get(id);
        if(hit!=null)return hit;
        try{renderSlots.acquire();}catch(InterruptedException cancelled){
            Thread.currentThread().interrupt(); return null;
        }
        try{
            int version=cacheVersion;
            hit=encoded.get(id);
            if(hit!=null)return hit;
            Bitmap bitmap=cover(id);
            if(bitmap==null)return null;
            ByteArrayOutputStream out=new ByteArrayOutputStream();
            boolean wallpaper="wallpaper".equals(id);
            if(!bitmap.compress(wallpaper?Bitmap.CompressFormat.JPEG:Bitmap.CompressFormat.PNG,92,out))return null;
            byte[] bytes=out.toByteArray();
            if(visible && version==cacheVersion)encoded.put(id,bytes);
            return bytes;
        }finally{renderSlots.release();}
    }
    private Bitmap cover(String id){
        int version=cacheVersion;
        Bitmap b=images.get(id);
        if(b!=null)return b;
        b=loadImage(id);
        if(b!=null && visible && version==cacheVersion && !"wallpaper".equals(id))
            images.put(id,b);
        return b;
    }
    private Bitmap loadImage(String id){
        Bitmap art=storage.art(id);
        if(art!=null || "wallpaper".equals(id) || id.startsWith("rom-") || id.isEmpty())return art;
        try{
            android.graphics.drawable.Drawable icon=getPackageManager().getApplicationIcon(id);
            Bitmap image=Bitmap.createBitmap(256,256,Bitmap.Config.ARGB_8888);
            android.graphics.Canvas canvas=new android.graphics.Canvas(image);
            // Preserve the alpha channel of adaptive and monochrome app icons.
            icon.setBounds(18,18,238,238);
            icon.draw(canvas);
            return image;
        }catch(android.content.pm.PackageManager.NameNotFoundException | RuntimeException missing){return null;}
    }
    private void card(JSONObject p){
        if(p.has("folder")){
            // The delayed hardware card usually repeats the immediate scene.
            // A scene held back during a handoff still needs to reach the stage.
            String next=p.toString();
            if(sceneSent && next.equals(scene))finishOpening();
            else{
                scene=next;
                showScene();
            }
        }
        int stamp=++sequence;
        String name=p.optString("title"),system=p.optString("system"),id=p.optString("id");
        // The final launch card precedes async cover decoding. Avoid showing a stale selection.
        if (!p.has("folder")) {
            // Reuse the exact selected cover immediately, including an installed app icon.
            Bitmap cached = images.get(id);
            if (cached != null && !cached.isRecycled()) {
                hardware.card(name, system, cached);
                return;
            }
            hardware.card(name, system, null);
        }
        worker.execute(()->{
            if(stamp!=sequence)return;
            Bitmap art=cover(id);
            runOnUiThread(()->{if(stamp==sequence)hardware.card(name,system,art);});
        });
    }
    // A newly loaded document can always ask to open its first profile.
    private boolean acceptsSession(String command,int session){
        return session==profileSession || "ready".equals(command);
    }
    private final class Bridge {
        @JavascriptInterface public boolean reducedRendering(){return virtualRenderer();}
        @JavascriptInterface public void buzz(int ms){
            if(rendererLost)return;
            Vibrator vibrator=getSystemService(Vibrator.class);
            if(vibrator!=null && vibrator.hasVibrator() && ms>0)
                vibrator.vibrate(VibrationEffect.createOneShot(Math.min(80,ms),VibrationEffect.DEFAULT_AMPLITUDE));
        }
        @JavascriptInterface public void send(String command,String json,int session){
            runOnUiThread(()->{
                if(isDestroyed()||rendererLost)return;
                if(!acceptsSession(command,session))return;
                String requestToken="";
                try{
                    // The submission may hold tens of thousands of games.
                    // Decode it only after checking the originating display session.
                    if ("fill".equals(command) || "fillLocal".equals(command)) {
                        services.prepare(json,"fillLocal".equals(command));
                        return;
                    }
                    JSONObject p=new JSONObject(json);
                    requestToken=p.optString("token");
                    String value=p.optString("value"),system=p.optString("system");
                    switch(command){
                        case "ready": ready=true; reportHome();
                            cancelConnectionWatch();
                            watchProfileRead();
                            displayHealth.reached(DisplayHealth.Step.BRIDGE); reportAyn(); reportVolumeScope(); reportSleep(); emit("dual",String.valueOf(paired)); storage.load(); apps(); emit("dock",Boolean.toString(docked||hardware.externalDisplay)); battery(); audioDsp.command(new JSONObject()); break;
                        case "save": storage.save(p.put("controls",hardware.exportControls()).toString()); break;
                        case "scan": storage.scan(); break;
                        case "previousRoms":
                            if (running && ready && !dispatching && pad==null && hasWindowFocus() && !isFinishing())
                                storage.scanPrevious(value);
                            break;
                        case "roms": storage.pickRoms(); break;
                        case "profile": storage.pickProfile(); break;
                        case "useLocalProfile":
                            if (running && ready && !dispatching && pad==null && hasWindowFocus() && !isFinishing())
                                storage.useLocalProfile();
                            break;
                        case "wallpaper": storage.pickWallpaper(); break;
                        case "browser": openBrowser(); break;
                        case "settings": SystemPanel.show(MainActivity.this); break;
                        case "systemTile": SystemPanel.openTile(MainActivity.this,value); break;
                        case "tileStates": refreshQuickTiles(); break;
                        case "quickSurface":
                            quickSurface(p.optBoolean("open",false),p.optString("ticket"));
                            break;
                        case "inbox":
                            if(running&&!dispatching&&!docked&&!hardware.externalDisplay&&!"tv".equals(display))Inbox.show(MainActivity.this);
                            else emit("status","View private notifications on the handheld.");
                            break;
                        case "media":
                            if (!value.matches("gallery|photos|music|video") || media.active()) break;
                            if (quickOpen) closeQuick(true);
                            emit("pause","");
                            hardware.mode("off");
                            media.panelEnabled=hardware.panelEnabled;
                            try { media.open(value); }
                            catch (RuntimeException unavailable) { mediaClosed(); throw unavailable; }
                            break;
                        case "stream":
                            hardware.mode("off");
                            if(!RemoteActivity.play(MainActivity.this,value,hardware.panelEnabled))
                                hardware.mode(display);
                            break;
                        case "lower": openLower(value); break;
                        case "home": requestHome(); break;
                        case "homeSettings": openHomeSettings(); break;
                        case "manual":
                            if (web!=null && (BASE+"index.html").equals(web.getUrl())) {
                                boolean interactive=running && ready && !dispatching && pad==null
                                        && !media.active() && !homeChooserOpen && hasWindowFocus();
                                manuals.command(p,session,interactive);
                            }
                            break;
                        case "peanutFolder": peanutFolder.open(value,p.optBoolean("includeFrontend",false)); break;
                        case "cancelPeanutFolder": peanutFolder.cancel(value); break;
                        case "apps": apps(); break;
                        case "sleep":
                        case "volumeScope":
                        case "aynSetup":
                            if (running && ready && !dispatching && hasWindowFocus() && !isFinishing() &&
                                    !isDestroyed() && pad==null && !media.active() &&
                                    ("sleep".equals(command)
                                        ? AynKeyService.sleepAction(MainActivity.this, value)
                                        : AynKeyService.configure(MainActivity.this, "aynSetup".equals(command) ? "ayn" : value))) {
                                try { startActivity(new Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS)); }
                                catch (RuntimeException blocked) {
                                    emit("status","Open Android Settings → Accessibility → Cartigan · AYN, volume & sleep.");
                                }
                            }
                            break;
                        case "aynRestore":
                            if (running && ready && !dispatching && hasWindowFocus()) AynKeyService.restore();
                            break;
                        case "testKey":
                            if(!running || !ready || dispatching || media.active() || homeChooserOpen)
                                emit("keyTest","cancelled");
                            else hardware.testKey(status->emit("keyTest",status));
                            break;
                        case "cancelTestKey": hardware.dismissTestKey(); break;
                        case "learn": hardware.learn(value); break;
                        case "audioDsp":
                            if (p.length()==0 || (running && ready && !dispatching && pad==null &&
                                    !isFinishing() && hasWindowFocus())) audioDsp.command(p);
                            break;
                        case "updates":
                            if(ready && !dispatching && pad==null && !media.active())updates.action(value);
                            break;
                        case "displayReport":
                            if(ready && !dispatching && pad==null && !media.active())showDisplayReport();
                            break;
                        case "keyboard":
                            if (running && ready && !dispatching && !rendererLost && pad==null &&
                                    !media.active() && !homeChooserOpen && !isFinishing() && !isDestroyed() &&
                                    hasWindowFocus()) keyboardSetup.action(value);
                            break;
                        case "keyboardStyle":
                            keyboardSetup.style(p.optString("accent"),p.optBoolean("dark",false),p.optInt("theme"));
                            break;
                        case "mode":
                            NativeBackdrop.remember(MainActivity.this, p.optBoolean("nativeMotion", true),
                                    p.optString("wallPace"), p.optString("upperIcons"));
                            primary.setBackgroundColor(p.optBoolean("dark",false) ? 0xff132536 : 0xffedf8f5);
                            OutsideVolume.style(MainActivity.this,p.optBoolean("themedVolume",true),
                                p.optString("accent"),p.optBoolean("dark",false),
                                p.optBoolean("volumeMotion",true),p.optBoolean("volumeHaptic",true));
                            OutsideVolume.restoreMeter(MainActivity.this,volumeMeter);
                            hardware.idleOptions(p.optBoolean("idleDim",true),p.optInt("idleLevel",15),
                                p.optInt("idleDelay",5),p.optBoolean("gameTools",true),
                                p.optBoolean("companionMotion",false),p.optInt("blackAfter",0));
                            hardware.panelEnabled=p.optBoolean("panel",true);
                            hardware.panelStyle(p.optString("accent"),p.optBoolean("labels",true),
                                p.optBoolean("dark",false),p.optBoolean("companionGallery",false),
                                p.optBoolean("spotlight",false));
                            aynNight=p.optBoolean("dark",false);
                            aynMotion=p.optBoolean("volumeMotion",true);
                            ConsoleDialog.setPalette(p.optString("accent"),aynNight);
                            services.setPalette(p.optString("accent"),p.optBoolean("dark",false));
                            display=value;
                            swapped=p.optBoolean("swapped",false);
                            if(!media.active())hardware.mode(display);
                            routeScreens();
                            break;
                        case "scene":
                            if(p.has("folder")){scene=p.toString();showScene();}
                            break;
                        case "card": card(p); lights.refresh(); break;
                        case "lights": lights.mode(p.optBoolean("on"),p.optInt("level",40),
                            p.optBoolean("eco"),p.optBoolean("check"),p.optBoolean("single"),p.optString("region")); break;
                        case "book": achievements.show(); break;
                        case "room":
                            String gameId=p.getString("id");
                            rooms.show(p.getString("title"),system,()->emit("roomReady",gameId));
                            break;
                        case "share":
                            if(value.length()<=240){
                                Intent share=new Intent(Intent.ACTION_SEND).setType("text/plain")
                                    .putExtra(Intent.EXTRA_TEXT,value);
                                startActivity(Intent.createChooser(share,"Share player card"));
                            }
                            break;
                        case "scrapeControl": services.scrapeControl(p.optInt("ticket"),value); break;
                        case "service": services.run(value,p.optString("id"),p.optString("title")); break;
                        case "launcherAudit":
                            worker.execute(()->emit("launcherAudit",emulators.readiness(value)));
                            break;
                        case "candidates": worker.execute(()->emit("candidates",emulators.candidates(system,value))); break;
                        case "launchPeanut":
                        case "launch":
                            boolean titleLink="launchPeanut".equals(command);
                            String token=p.optString("token");
                            if(!running||dispatching){
                                failLaunch(token,"Wait for Home to resume.");
                                break;
                            }
                            String uri=titleLink ? "" : p.getString("uri");
                            String id=titleLink ? p.optString("id","") : p.getString("id");
                            String originSystem=storage.launchOrigin(system,id,uri,titleLink);
                            if(originSystem==null){
                                failLaunch(token,"Library changed. Select the game again."); break;
                            }
                            if(!titleLink && !"Android".equals(system) && (!storage.allows(uri) || !storage.sameRoot())){
                                failLaunch(token,"Choose your ROM folder and rescan to renew access."); break;
                            }
                            boolean dual=p.optBoolean("dual");
                            boolean companion=companionFor(paired,docked,dual,titleLink,system,id,uri);
                            hardware.cancelTestKey();
                            dispatching=true;
                            launchSession=session;
                            launchToken=token;
                            launchId=id;
                            if(dual)hardware.mode("off");
                            String error=titleLink
                                ? emulators.launchPeanut(p.optString("pkg"),p.opt("titleId"))
                                : emulators.launch(uri,system,p.optString("pkg"),p.optString("core"));
                            if(!error.isEmpty()){
                                dispatching=false;
                                hardware.mode(display);
                                routeScreens();
                                failLaunch(token,error);
                            }else{
                                if(companion){
                                    JSONObject style=p.optJSONObject("companion");
                                    String noteId=id.isEmpty() && titleLink ? p.optString("titleId") : id;
                                    hardware.stageNotebook(storage.notebookKey(originSystem,noteId),
                                        style!=null && style.optBoolean("startBlack",false));
                                    hardware.stageCompanion(style==null?"":style.optString("face"),
                                        style!=null && style.optBoolean("still",false),
                                        style==null?-1:style.optInt("delay",-1),
                                        style==null?-1:style.optInt("blackAfter",-1),
                                        style==null?100:style.optInt("spinRate",100),
                                        style==null?-1:style.optInt("level",-1));
                                }
                                // Only an accepted intent can arm the next pause.
                                companionPending=companion;
                                gameHandoff=SystemClock.elapsedRealtime()+HANDOFF_MS;
                                uiThread.removeCallbacks(handoffTimeout);
                                uiThread.postDelayed(handoffTimeout,HANDOFF_MS);
                            }
                            break;
                    }
                }catch(Exception e){
                    if("launch".equals(command)||"launchPeanut".equals(command)){
                        dispatching=false;gameHandoff=0;hardware.mode(display);routeScreens();
                        failLaunch(requestToken,"Launch unavailable. Check permissions and installed apps.");
                    }else emit("error","Action unavailable. Check permissions and installed apps.");
                }
            });
        }
    }
    private final Handler uiThread=new Handler(Looper.getMainLooper());
    private final Runnable handoffTimeout=()->{
        if(!dispatching||!running||isDestroyed())return;
        gameHandoff=0;
        dispatching=false;
        hardware.mode(display);
        routeScreens();
        if(launchSession==profileSession)
            failLaunch(launchToken,"The game did not take focus. Check the selected launcher.");
    };
    // Called only for explicit launch commands. Android settings, pickers and
    // other activity transitions do not create a companion handoff.
    private static boolean companionFor(boolean paired, boolean docked, boolean dual,
                                        boolean titleLink, String system, String id, String uri) {
        if (!paired || docked || dual) return false;
        if (titleLink || !"Android".equals(system)) return true;
        // Library apps use their launchable package name as both ID and URI.
        return !id.isEmpty() && id.equals(uri);
    }
    // ACTION_BATTERY_CHANGED is sticky. Use one snapshot for both fields, so USB
    // power without an active charge never shows the charging bolt.
    private String batterySnapshot = "-1";
    private boolean watchingBattery;
    private final BroadcastReceiver powerReceiver = new BroadcastReceiver(){
        @Override public void onReceive(Context context, Intent intent){
            if (!watchingBattery) return;
            if (android.os.PowerManager.ACTION_POWER_SAVE_MODE_CHANGED.equals(intent.getAction())) {
                hardware.refreshPace();
            } else updateBattery(intent);
        }
    };
    private void updateBattery(Intent intent){
        if (intent == null || !Intent.ACTION_BATTERY_CHANGED.equals(intent.getAction())) return;
        int level = intent.getIntExtra(BatteryManager.EXTRA_LEVEL, -1);
        int scale = intent.getIntExtra(BatteryManager.EXTRA_SCALE, 0);
        boolean known = intent.getBooleanExtra(BatteryManager.EXTRA_PRESENT, true)
                && scale > 0 && level >= 0 && level <= scale;
        int percent = known ? Math.round(100f * level / scale) : -1;
        boolean charging = known && intent.getIntExtra(BatteryManager.EXTRA_STATUS, 0)
                == BatteryManager.BATTERY_STATUS_CHARGING;
        String snapshot = "{\"level\":" + percent + ",\"charging\":" + charging + "}";
        if (snapshot.equals(batterySnapshot)) return;
        batterySnapshot = snapshot;
        if (ready && running) battery();
    }
    private void battery(){ emit("battery", batterySnapshot); }
    private void watchBattery(){
        if (watchingBattery) return;
        watchingBattery = true;
        try {
            IntentFilter power = new IntentFilter(Intent.ACTION_BATTERY_CHANGED);
            power.addAction(android.os.PowerManager.ACTION_POWER_SAVE_MODE_CHANGED);
            updateBattery(registerReceiver(powerReceiver, power));
        } catch (SecurityException blocked) {
            watchingBattery = false;
        }
    }
    @Override protected void onActivityResult(int req,int result,Intent data){
        if(updates.result(req,result))return;
        if(manuals.result(req,result,data))return;
        if(peanutFolder.result(req,result,data))return;
        if(achievements.result(req,result,data)||media.result(req,result,data)||services.result(req,result,data))return;
        if(req==8372){homeChooserOpen=false;reportHome();return;}
        if(!storage.result(req,result,data)) super.onActivityResult(req,result,data);
    }
    private boolean controlsVolume(KeyEvent e){
        return running && !dispatching && !retryRequested && !homeChooserOpen &&
            rescue==null && hasWindowFocus() && desk!=null && desk.isShown() &&
            volumeMeter!=null && volumeMeter.key(e);
    }
    private boolean volumeKey(KeyEvent e){
        if(!running || dispatching || rendererLost || !hasWindowFocus() || volumeMeter==null)
            return false;
        boolean home=ready && pad==null;
        boolean nativePanel=nativeStartup && !ready && pad!=null && pad.isShown() &&
            desk==null && rescue==null && !retryRequested && !homeChooserOpen &&
            entrance.canOpen();
        return (home || nativePanel) && volumeMeter.key(e);
    }
    boolean filteredVolume(KeyEvent e){
        return desk!=null ? controlsVolume(e) : volumeKey(e);
    }
    @Override public boolean dispatchKeyEvent(KeyEvent e){
        // A declined volume key belongs to Android, never to the controller mapper.
        if(ShelfRocker.volumeKey(e.getKeyCode()))return filteredVolume(e)||super.dispatchKeyEvent(e);
        if(desk!=null)return super.dispatchKeyEvent(e);
        if(pad!=null && e.getKeyCode()==KeyEvent.KEYCODE_BUTTON_B){
            if(e.getAction()==KeyEvent.ACTION_DOWN && e.getRepeatCount()==0)onBackPressed();
            return true;
        }
        if(pad!=null && e.getKeyCode()==KeyEvent.KEYCODE_BUTTON_A && e.getAction()==KeyEvent.ACTION_DOWN
                && e.getRepeatCount()==0 && entrance.canOpen())pad.focusAction();
        return (pad==null && !rendererLost && hardware!=null && hardware.key(e)) || super.dispatchKeyEvent(e);
    }
    @Override public boolean dispatchGenericMotionEvent(MotionEvent e){
        if(desk!=null)return desk.stick(e)||super.dispatchGenericMotionEvent(e);
        if(pad!=null && entrance.canOpen() && pad.stick(e))return true;
        return (pad==null && !rendererLost && hardware!=null && hardware.motion(e)) || super.dispatchGenericMotionEvent(e);}
    @Override public void onBackPressed(){
        if(desk!=null){desk.back();return;}
        if(pad!=null){
            if(!getIntent().hasCategory(Intent.CATEGORY_HOME))super.onBackPressed();
            return;
        }
        if(!hardware.cancelTestKey())controllerInput("b");
    }
    @Override public void onWindowFocusChanged(boolean focus){super.onWindowFocusChanged(focus);
        if(!focus)closeAynPanel();
        if(nativeStartup){
            if(focus)reportAyn();
            else nativeAynSince=-1;
        }
        if(desk!=null){
            if(focus){
                OutsideVolume.restoreMeter(this,volumeMeter);
                desk.refresh();
            }else desk.suspend();
        }
        if(hardware!=null){if(focus){immersive();if(ready&&running&&keyboardSetup!=null)keyboardSetup.refresh();hardware.refresh();if(lights!=null)lights.refresh();}else{if(lights!=null)lights.blur();hardware.focusLost();if(pad!=null)pad.clearPress();}}}
    @Override protected void onStart(){super.onStart();visible=true;hardware.start();}
    private void immersive(){
        if(Build.VERSION.SDK_INT>=30){
            WindowInsetsController controller=getWindow().getInsetsController();
            if(controller!=null){
                controller.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
                controller.hide(WindowInsets.Type.systemBars());
            }
        }else getWindow().getDecorView().setSystemUiVisibility(5894);
    }

    private void openLower(String pkg){
        // The picker may have closed before this bridge call reached Android.
        if(!running || !ready || pad!=null || dispatching || homeChooserOpen ||
                media.active() || isFinishing() || !hasWindowFocus())return;
        Intent app=getPackageManager().getLaunchIntentForPackage(pkg);
        if(app==null || getPackageName().equals(pkg)){
            emit("error","App unavailable.");
            return;
        }
        app.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        int id=hardware.lowerDisplayId();
        android.app.ActivityManager manager=getSystemService(android.app.ActivityManager.class);
        if(id<0 || manager==null || !manager.isActivityStartAllowedOnDisplay(this,id,app)){
            emit("error","Lower display unavailable for apps.");
            return;
        }
        // Permission or display state can change while we release the panel.
        // A rejected start won't produce onResume to put the layout back.
        hardware.mode("off");
        try{
            if(hardware.lowerDisplayId()==id){
                startActivity(app,android.app.ActivityOptions.makeBasic().setLaunchDisplayId(id).toBundle());
                return;
            }
        }catch(RuntimeException denied){
            // Never redirect a lower-screen request to the default display.
        }
        restoreDisplayMode();
        emit("error","Could not open the app on the lower display.");
    }

    private void restoreDisplayMode(){
        // Preserve the user's choice for a retry, including force-TV.
        hardware.mode(web==null || nativeStartup || rendererLost ? "off" : display);
    }

    void mediaClosed(){
        if(isDestroyed()||isFinishing())return;
        restoreDisplayMode();
        if (quickDraining) routeScreens();
        if(visible&&ready)emit("resume","");
        immersive();
    }

    // Two taps can arrive before Android pauses us for the system chooser.
    void reportSleep() {
        if (running && ready) emit("sleepState", AynKeyService.sleepState(this));
    }

    void reportVolumeScope() {
        if (running && ready) emit("volumeScope", AynKeyService.scope(this));
    }

    // The physical key never enters the library's Quick transfer protocol.
    // Its temporary controls belong to the primary activity window only.
    private boolean hasUpperWindow(){
        return running && ready && !dispatching && !rendererLost && !homeChooserOpen &&
                pad==null && desk==null && web!=null && !media.active() && hasWindowFocus() &&
                !isFinishing() && !isDestroyed() && !quickOpen && !quickDraining &&
                primary.isAttachedToWindow() && quickHost();
    }

    // Query keyguard on input, keeping the system call out of the frame loop.
    private boolean ownsAynPanel(){
        if(!hasUpperWindow())return false;
        KeyguardManager lock=getSystemService(KeyguardManager.class);
        return lock!=null && !lock.isKeyguardLocked();
    }

    private void toggleAynPanel(){
        if(aynPanel!=null){closeAynPanel();return;}
        if(!ownsAynPanel())return;
        hardware.stopDirection();
        aynPanel=new AynPanel(this,aynNight,aynMotion,this::closeAynPanel);
        shell.addView(aynPanel,-1,-1);
    }

    private void closeAynPanel(){
        if(aynPanel==null)return;
        hardware.stopDirection();
        shell.removeView(aynPanel);
        aynPanel=null;
    }

    private void controllerInput(String key){
        if(aynPanel!=null){
            if(!ownsAynPanel())closeAynPanel();
            else aynPanel.input(key);
        }else if("quick".equals(key)){
            toggleAynPanel();
        }else{
            // quickReady attaches the panel before its first frame is visible.
            // Keep navigation and cancel, but never activate a hidden tile or Home.
            if(!"mappingChanged".equals(key)){
                if(quickDraining)return;
                if(quickOpen && (web==null || web.getVisibility()!=View.VISIBLE)){
                    switch(key){
                        case "up": case "down": case "left": case "right":
                        case "l": case "r": case "b": break;
                        default: return;
                    }
                }
            }
            emit("input",key);
        }
    }

    private long nativeAynSince=-1;

    // A native shortcut never redirects focus to a presentation or a different app.
    private boolean ownsNativeAyn() {
        if (!running || !nativeStartup || !AynKeyService.owns(this) || !hasWindowFocus() ||
                pad==null || pad.getParent()!=shell || !pad.isAttachedToWindow() ||
                isFinishing() || isDestroyed()) return false;
        Display upper=pad.getDisplay();
        return upper!=null && upper.isValid() && upper.getDisplayId()==Display.DEFAULT_DISPLAY &&
                upper.getState()==Display.STATE_ON;
    }

    void reportAyn() {
        if (running && ready) emit("aynState", AynKeyService.active() ? "on" : "off");
        if (nativeStartup && pad!=null) {
            boolean available=ownsNativeAyn();
            nativeAynSince=available ? SystemClock.uptimeMillis() : -1;
            pad.aynHint(available);
        }
    }

    void aynPressed(long downTime) {
        // Reject queued presses before either the startup menu or the launcher key probe.
        long age=SystemClock.uptimeMillis()-downTime;
        if (age<0 || age>=500) return;
        if (nativeStartup) {
            if (nativeAynSince<0 || downTime<nativeAynSince ||
                    !ownsNativeAyn() || !pad.canUseAyn() || !entrance.canOpen() || desk!=null ||
                    rescue!=null || retryRequested || homeChooserOpen || dispatching || media.active() ||
                    ready || startedWeb || rendererLost || web!=null || pendingProfile!=null) return;
            KeyguardManager lock=getSystemService(KeyguardManager.class);
            if (lock!=null && !lock.isKeyguardLocked()) openDesk();
            return;
        }
        if (!running || !ready || !hasWindowFocus() || pad != null || web == null ||
                rendererLost || dispatching || homeChooserOpen || media.active() ||
                isFinishing() || isDestroyed() || hardware == null) return;
        if (!hardware.filteredAyn()) toggleAynPanel();
    }

    private boolean homeChooserOpen;
    private android.app.role.RoleManager homeRoles(){
        return getSystemService(android.app.role.RoleManager.class);
    }
    private void reportHome(){
        try {
            android.app.role.RoleManager roles=homeRoles();
            if(roles!=null && roles.isRoleAvailable(android.app.role.RoleManager.ROLE_HOME)){
                emit("homeState",roles.isRoleHeld(android.app.role.RoleManager.ROLE_HOME)?"held":"available");
                return;
            }
        } catch(RuntimeException ignored){}
        emit("homeState","unknown");
    }
    private void openBrowser(){
        if (!running || !ready || dispatching || pad!=null || media.active() ||
                isFinishing() || !hasWindowFocus()) return;
        // Release the launcher Presentation before the browser owns the lower
        // display. No URL, credentials or profile data cross this boundary.
        if(paired && !docked && !hardware.externalDisplay && hardware.panelEnabled &&
                BrowserActivity.findLower(this)!=null){
            hardware.mode("off");
            try {
                startActivity(new Intent(this,BrowserActivity.class));
                return;
            } catch (ActivityNotFoundException | SecurityException unavailable){
                restoreDisplayMode();
            }
        }
        // Retain the default browser for single screen and TV layouts.
        Intent intent=Intent.makeMainSelectorActivity(Intent.ACTION_MAIN, Intent.CATEGORY_APP_BROWSER);
        try {
            startActivity(intent);
        } catch (ActivityNotFoundException | SecurityException unavailable) {
            emit("status","No browser available. Install or enable one in Android settings.");
        }
    }

    private void openHomeSettings(){
        if(!running || homeChooserOpen)return;
        try {
            startActivity(new Intent(Settings.ACTION_HOME_SETTINGS));
            homeChooserOpen=true;
        }
        catch(RuntimeException unavailable){
            emit("status","In Android Settings, open Apps → Default apps → Home app.");
        }
    }
    private void requestHome(){
        if(!running || homeChooserOpen)return;
        try {
            android.app.role.RoleManager roles=homeRoles();
            if(roles!=null && roles.isRoleAvailable(android.app.role.RoleManager.ROLE_HOME)
                && !roles.isRoleHeld(android.app.role.RoleManager.ROLE_HOME)){
                startActivityForResult(roles.createRequestRoleIntent(android.app.role.RoleManager.ROLE_HOME),8372);
                homeChooserOpen=true;
                return;
            }
        } catch(RuntimeException ignored){}
        openHomeSettings();
    }
    @Override protected void onResume(){
        super.onResume();
        updates.resume();
        services.scrapeForeground(true);
        hardware.refreshPace();
        clearFrameLimit();
        if(pad!=null){libraryDrawn=false;artDrawn=null;}
        audioDsp.foreground(true);
        homeChooserOpen=false;
        hardware.endGame();
        gameHandoff=0;
        dispatching=false;
        uiThread.removeCallbacks(handoffTimeout);
        RemoteActivity.stop();
        lights.resume();
        JSONObject session=clock.resume();
        if(session!=null && launchSession==profileSession)emit("playtime",session.toString());
        launchSession=-1;
        launchId=launchToken="";
        if(web!=null)web.onResume();
        if(ready) reportHome();
        running=true;
        AynKeyService.attach(this);
        entrance.returned();
        if(ready)watchProfileRead();
        else watchConnection();
        if(pendingProfile!=null)pendingProfile.arm();
        if(startupFailed)finishOpening();
        if(rendererLost)recoverDisplay();
        else if(nativeStartup)showNativeHome();
        else if(pad!=null){
            if(!startedWeb){
                // Submit the native screen to the compositor before provider setup.
                shell.getViewTreeObserver().registerFrameCommitCallback(beginWeb);
                shell.invalidate();
                uiThread.removeCallbacks(beginWeb);
                uiThread.postDelayed(beginWeb,300);
            }
            uiThread.removeCallbacks(offerApps);
            uiThread.postDelayed(offerApps,Math.max(0L,startupDeadline-SystemClock.uptimeMillis()));
        }
        // Clear the stale launch scene before reattaching either WebView.
        if(scene!=null)try{
            JSONObject state=new JSONObject(scene);
            if(state.has("insertion")){state.remove("insertion");scene=state.toString();}
        }catch(JSONException badState){scene=null;}
        routeScreens();
        if(ready&&pad!=null)showLibraryAfterDraw();
        if(ready)emit("dual",String.valueOf(paired));
        showScene();
        immersive();
        watchBattery();
        if(!media.active()){
            restoreDisplayMode();
            if(ready){apps();emit("resume","");}
        }
        deliverHome();
    }
    @Override protected void onPause(){
        closeAynPanel();
        services.scrapeForeground(false);
        updates.pause();
        if (watchingBattery) {
            watchingBattery = false;
            unregisterReceiver(powerReceiver);
        }
        cancelConnectionWatch();
        if(desk!=null)desk.suspend();
        nativeAynSince=-1;
        AynKeyService.detach(this);
        storage.hideScanReview();
        volumeMeter.pause();
        hardware.focusLost();
        // A busy UI thread or sleep can delay the uptime-based callback.
        // Check elapsed time once for history, playtime and the lower screen.
        boolean departed=dispatching && gameHandoff>0 && SystemClock.elapsedRealtime()<=gameHandoff;
        leavingForLaunch=departed;
        if(dispatching && launchSession==profileSession){
            if(departed){
                clock.launch(launchId);
                emit("departed",launchToken);
            }else{
                failLaunch(launchToken,"The game did not take focus. Check the selected launcher.");
            }
        }
        running=false;
        if (quickOpen) closeQuick(true);
        else if (quickDraining) cancelQuickFrame();
        closeRescue();
        syncCount();
        uiThread.removeCallbacks(handoffTimeout);
        boolean game=departed && companionPending;
        gameHandoff=0;
        dispatching=false;
        // Let a stopped Home's unanimated lower panel show through. Leave the
        // upper frame in place to avoid flashes before Android's app transition.
        if(stage!=null){
            if(stageReady)stage.evaluateJavascript("window.pauseHero&&window.pauseHero(true)",null);
            stage.onPause();
            if(stage.getParent()!=primary)attach(stage,null);
        }
        if(web!=null&&web.getParent()!=primary)attach(web,null);
        paired=false;
        if(game)hardware.beginGame();else hardware.endGame();
        lights.pause();
        clock.pause();
        Inbox.close(this);
        media.pause();
        emit("pause","");
        if(web!=null)web.onPause();
        super.onPause();
    }
    @Override protected void onStop(){audioDsp.foreground(false);leavingForLaunch=false;keyboardSetup.close();visible=false;rooms.close();hardware.stop();clearImages();super.onStop();}
    @Override public void onTrimMemory(int level){
        super.onTrimMemory(level);
        if(level>=TRIM_MEMORY_RUNNING_LOW)clearImages();
    }
    @Override protected void onDestroy(){
        updates.close();
        cancelConnectionWatch();
        cancelQuickFrame();
        cancelProfile();
        clearFrameLimit();
        closeRescue();
        uiThread.removeCallbacks(handoffTimeout);
        uiThread.removeCallbacks(afterLoss);
        uiThread.removeCallbacks(offerApps);
        uiThread.removeCallbacks(beginWeb);
        if(healthDialog!=null){healthDialog.dismiss();healthDialog=null;}
        if(desk!=null){desk.disarm();desk=null;}
        entrance.close();
        rendererLost=true;
        WebView oldWeb=web, oldStage=stage;
        web=stage=null;
        stageReady=paired=false;
        Inbox.stopCount(this);counting=false;
        audioDsp.close();
        manuals.reset();
        peanutFolder.close();
        ready=false;visible=false;sequence++;clearImages();rooms.close();achievements.close();lights.pause();clock.close();media.close();hardware.destroy();releaseView(oldStage);services.close();storage.close();worker.shutdownNow();releaseView(oldWeb);super.onDestroy();
    }
}
