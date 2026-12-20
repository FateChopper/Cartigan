"""Run the shipped Quick panel routing and pause methods with host Java doubles.
Android's physical presentation, notification service and activity stack are not simulated.
"""
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess

activity = Path(__file__).resolve().parents[1] / "app/src/main/java/dev/thor/home/MainActivity.java"
source = activity.read_text()


def section(first, after):
    start = source.index(first)
    return source[start:source.index(after, start)]


java = """
import java.util.*;
import java.util.concurrent.Executor;
import java.util.function.IntConsumer;
class MainActivity extends Parent {
    MainActivity updates=this;
    List<Runnable> jobs=new ArrayList<>(), replies=new ArrayList<>();
    Executor worker=jobs::add;
    void post(Runnable reply){replies.add(reply);}
    static class SystemPanel {
        static int calls;
        static String states(MainActivity ignored){return "tile"+(++calls);}
    }
    MainActivity desk;
    long nativeAynSince=123;
    final Object powerReceiver=new Object();
    boolean watchingBattery=true;
    int batteryStops;
    void unregisterReceiver(Object receiver){
        assert receiver==powerReceiver && !watchingBattery;
        batteryStops++;
    }
    int suspends;
    void suspend(){suspends++;}
    void cancelConnectionWatch(){}
    static final String BASE="local/";
    static class StageBridge {}
    static class JSONArray{JSONArray put(String s){return this;}}
    static class JSONObject{static String quote(String s){return s;}}
    String recorded="",departed="";
    void launch(String id){assert recorded.isEmpty();recorded=id;}
    Object localClient(){return null;}
    record Display(int getDisplayId,int getState,int getFlags,Mode getMode){
        record Mode(int getPhysicalWidth,int getPhysicalHeight){}
        boolean isValid(){return true;}
        static final int STATE_ON=2,DEFAULT_DISPLAY=0,FLAG_PRIVATE=4,FLAG_PRESENTATION=8;
    }
    static final Display upper=new Display(0,2,0,new Display.Mode(1920,1080)),
       lower=new Display(4,2,8,new Display.Mode(1080,1240)),
       tv=new Display(8,2,8,new Display.Mode(3840,2160));
    static class View { static final int VISIBLE=0,INVISIBLE=4; }
    boolean isDestroyed(){return false;}
    boolean isFinishing(){return false;}
    static class ViewGroup {
        Display display=upper;
        Display getDisplay(){return display;}
        List<WebView> children=new ArrayList<>();
        WebView child(){assert children.size()<=1;return children.isEmpty()?null:children.get(0);}
        void removeView(WebView v){
            assert children.contains(v) && v.parent==this;
            children.remove(v); v.parent=null; changes++;
        }
    }
    static class FrameLayout extends ViewGroup {
        void addView(WebView v,int w,int h){
            assert v.parent==null;
            children.add(v); v.parent=this; changes++;
        }
    }
    static int changes,created,destroys; static boolean rejectStage;
    static class DisplayPace { static void bind(WebView v){assert v!=null;} }
    static class WebView {
        FrameLayout parent;
        boolean paused;
        int resumes,heroCommands;
        WebView(MainActivity activity){created++;}
        Object getParent(){return parent;}
        WebView getSettings(){return this;}
        void setJavaScriptEnabled(boolean b){}
        void setAllowFileAccess(boolean b){}
        void setAllowContentAccess(boolean b){}
        void addJavascriptInterface(Object o,String key){}
        void setWebViewClient(Object client){}
        void loadUrl(String url){assert url.equals(BASE+"stage.html"); if(rejectStage)throw new IllegalStateException();}
        void destroy(){assert parent==null;destroys++;}
        int visibility;
        boolean detached,delay,drop,fail,negative;
        Runnable flush;
        int getVisibility(){return visibility;}
        void setVisibility(int value){visibility=value;}
        boolean isAttachedToWindow(){return parent!=null&&!detached;}
        Display getDisplay(){return parent==null?null:parent.getDisplay();}
        static abstract class VisualStateCallback { public abstract void onComplete(long id); }
        void postVisualStateCallback(long id,VisualStateCallback cb){
            if(fail)throw new IllegalStateException();
            if(delay)flush=()->cb.onComplete(id);
            else cb.onComplete(id);
        }
        void evaluateJavascript(String script,java.util.function.Consumer<String> callback){
            if(script.contains("pauseHero"))heroCommands++;
            if(callback!=null&&!drop)callback.accept(negative?"false":"true");
        }
        void onResume(){paused=false;resumes++;}
        void onPause(){paused=true;}
    }
    static class Inbox {
        static IntConsumer observer;
        static int starts,stops;
        static void watchCount(MainActivity a,Executor worker,IntConsumer listener){
            assert observer==null && a.running && !a.docked && !a.dispatching && !a.display.equals("tv");
            observer=listener; starts++;
        }
        static void stopCount(MainActivity a){assert observer!=null; observer=null; stops++;}
        static void close(MainActivity a){}
    }
    static class SystemClock {static long elapsedRealtime(){return 1000;}}
    static class Hardware {
        boolean panelEnabled=true,game,externalDisplay;
        void focusLost(){}
        void beginGame(){game=true;}
        void endGame(){game=false;}
    }
    Hardware hardware=new Hardware();
    MainActivity lights=this, clock=this, media=this, uiThread=this, volumeMeter=this;
    MainActivity storage=this, services=this;
    void scrapeForeground(boolean visible){assert !visible;}
    void hideScanReview(){}
    boolean mediaActive;
    boolean active(){return mediaActive;}
    Runnable timeout;
    void postDelayed(Runnable task,long delay){assert timeout==null&&delay>0;timeout=task;}
    void removeCallbacks(Object callback){if(callback==timeout)timeout=null;}
    void expire(){Runnable task=timeout;assert task!=null;timeout=null;task.run();}
    int recovered;
    void rendererGone(WebView owner){assert owner==web&&owner.visibility==View.INVISIBLE;recovered++;}
    Object handoffTimeout;
    void pause(){}
    void showScene(){}
    int profileSession=1;
    boolean docked,leavingForLaunch,ready=true;
    String display="auto";
    List<String> counts=new ArrayList<>();
    List<String> results=new ArrayList<>();
    List<String> tiles=new ArrayList<>();
    void emit(String kind,String value){if(kind.startsWith("quick"))results.add(kind+value);if(kind.equals("departed"))departed=value;if(kind.equals("alertCount"))counts.add(value);if(kind.equals("tileStates"))tiles.add(value);}
    record Payload(boolean open,String ticket){
        String optString(String field){assert field.equals("ticket");return ticket;}
        boolean optBoolean(String field,boolean fallback){
            assert field.equals("open") && !fallback;
            return open;
        }
    }
""" + section("private WebView web, stage;", "// Android pauses") + section(
    "private static void attach(", "private void showScene()"
) + section("@Override protected void onPause()", "@Override protected void onStop()") + """
    void closeAynPanel(){}
    int rescueCloses;
    void closeRescue(){assert !running;rescueCloses++;}
    void finishOpening(){}
    void quick(boolean open){
        quick(open,"1");
    }
    void quick(boolean open,String ticket){
        Payload p=new Payload(open,ticket);
        String cmd="quickSurface";
        switch(cmd){
""" + section('case "quickSurface":', 'case "inbox":') + """
        }
    }
    void pairedLayout(boolean upper){
        assert paired && primary.child()==(upper?web:stage) && secondary.child()==(upper?stage:web);
        assert !stage.paused;
    }
    void noCount(){
        assert !counting && Inbox.observer==null;
        assert counts.isEmpty() || counts.get(counts.size()-1).equals("-1");
    }
    void check(boolean reverse){
        primary=new FrameLayout(); secondary=new FrameLayout();
        secondary.display=lower;
        int previous=created;
        web=new WebView(this);
        swapped=reverse; running=true;
        routeScreens(); stageReady=true;
        pairedLayout(reverse); noCount();
        int resumes=stage.resumes;
        quick(true); pairedLayout(true);
        assert counting && swapped==reverse;
        assert results.equals(List.of("quickReady1"));
        int start=Inbox.starts, before=changes;
        quick(true);
        assert changes==before && Inbox.starts==start;
        IntConsumer late=Inbox.observer;
        late.accept(4);
        assert counts.equals(List.of("4"));
        int calls=SystemPanel.calls;
        refreshQuickTiles();refreshQuickTiles();
        assert calls==SystemPanel.calls && tiles.isEmpty();
        jobs.remove(0).run();jobs.remove(0).run();
        replies.remove(0).run();assert tiles.isEmpty();
        replies.remove(0).run();assert tiles.equals(List.of("tile"+(calls+2)));
        refreshQuickTiles();jobs.remove(0).run();
        quick(false); pairedLayout(reverse); noCount();
        replies.remove(0).run();assert tiles.size()==1;
        assert stage.resumes==resumes && stage.heroCommands==0;
        assert counts.equals(List.of("4","-1"));
        late.accept(9);
        assert counts.size()==2;

        quick(true);
        docked=true; routeScreens(); noCount();
        assert !paired && primary.child()==web && stage.parent==null && stage.paused;
        quick(false); quick(true); noCount();
        display="handheld"; routeScreens(); pairedLayout(true); noCount();
        docked=false; hardware.externalDisplay=true; routeScreens(); noCount(); pairedLayout(true);
        hardware.externalDisplay=false; routeScreens(); assert counting;
        display="tv"; routeScreens(); noCount();
        assert !paired && primary.child()==web;
        display="auto"; routeScreens(); pairedLayout(true);
        assert counting;
        desk=this; onPause(); noCount(); assert rescueCloses==1;
        assert !watchingBattery && batteryStops==1;
        assert nativeAynSince==-1;
        assert suspends==1;desk=null;
        assert primary.child()==web && secondary.child()==null && web.paused && stage.paused;
        before=changes;
        quick(false); quick(true); noCount();
        assert changes==before;
        quick(false);
        watchingBattery=true; running=true; web.onResume(); routeScreens(); pairedLayout(reverse);
        assert !hardware.game;

        // Start from a seated cartridge. Ignore late panel events during handoff.
        assert recorded.isEmpty() && departed.isEmpty();
        dispatching=true; launchSession=profileSession; gameHandoff=2000; companionPending=true; launchId="Bravo";launchToken="run2";
        before=changes;
        quick(true); quick(false); routeScreens();
        assert before==changes; pairedLayout(reverse); noCount();
        WebView seated=primary.child();
        onPause(); noCount(); assert rescueCloses==2;assert recorded.equals("Bravo") && departed.equals("run2");
        assert !watchingBattery && batteryStops==2;
        assert hardware.game && leavingForLaunch && !paired && !running;
        assert primary.child()==seated && secondary.child()==null;
        before=changes;
        quick(true); quick(false); routeScreens();
        assert changes==before && primary.child()==seated && secondary.child()==null;
        assert swapped==reverse && created==previous+2;
        assert Inbox.starts==Inbox.stops;
        noCount();
        System.out.println("PASS swap="+reverse+" upper Quick panel, restore, dock/TV counts, pause, launch handoff and game isolation");
    }
    void movement(){
        primary=new FrameLayout();secondary=new FrameLayout();secondary.display=lower;
        running=true;web=new WebView(this);
        routeScreens();quick(true,"");assert results.remove(0).equals("quickDenied");
        primary.display=lower;
        quick(true,"2"); assert results.remove(0).equals("quickDenied2") && !quickOpen;
        primary.display=new Display(0,2,0,new Display.Mode(1240,1080));
        quick(true,"3"); assert results.remove(0).equals("quickDenied3");
        primary.display=upper;web.detached=true;
        quick(true,"4"); assert results.remove(0).equals("quickDenied4");
        web.detached=false;web.delay=true;
        quick(true,"5");quick(false,"5");pairedLayout(true);Runnable old=web.flush;
        quick(true,"6");quick(false,"5");old.run();pairedLayout(true);
        assert quickOpen && results.equals(List.of("quickReady5","quickReady6"));
        primary.display=lower;guardQuickFrame();
        assert web.visibility==View.INVISIBLE && !quickOpen && quickDraining;
        assert results.get(2).equals("quickDenied6");
        web.flush.run();pairedLayout(false);assert web.visibility==View.VISIBLE;
        primary.display=tv;quick(true,"7");quick(false,"7");pairedLayout(true);
        web.flush.run();pairedLayout(false);assert results.get(3).equals("quickReady7");
        running=false;quick(true,"8");running=true;dispatching=true;quick(true,"9");
        assert results.subList(4,6).equals(List.of("quickDenied8","quickDenied9"));
        System.out.println("PASS lower host, movement, stale closure, detached view, TV, paused, handoff and frame guards");
    }
    void frames(){
        primary=new FrameLayout();secondary=new FrameLayout();secondary.display=lower;
        running=true;web=new WebView(this);routeScreens();
        web.delay=true;
        quick(true,"a");pairedLayout(true);
        assert web.visibility==View.INVISIBLE && timeout!=null;
        Runnable opening=web.flush;
        quick(false,"a");opening.run();
        assert web.visibility==View.INVISIBLE && quickDraining;
        Runnable oldClose=web.flush;
        quick(true,"b");oldClose.run();
        assert web.visibility==View.INVISIBLE && quickOpen;
        web.flush.run();
        assert web.visibility==View.VISIBLE && timeout==null;
        quick(false,"b");
        assert web.visibility==View.INVISIBLE;
        expire();assert web.visibility==View.INVISIBLE;
        web.flush.run();pairedLayout(false);
        assert web.visibility==View.VISIBLE && timeout==null;
        web.delay=false;web.drop=true;
        quick(true,"c");assert web.visibility==View.INVISIBLE;
        web.drop=false;expire();pairedLayout(false);
        assert web.visibility==View.VISIBLE && results.contains("quickDeniedc");
        web.negative=true;quick(true,"d");
        assert web.visibility==View.INVISIBLE;
        web.negative=false;expire();pairedLayout(false);
        web.delay=true;quick(true,"e");Runnable paused=web.flush;
        onPause();paused.run();assert timeout==null && web.visibility==View.INVISIBLE;
        running=true;web.onResume();routeScreens();web.flush.run();pairedLayout(false);
        assert web.visibility==View.VISIBLE;
        quick(true,"f");mediaActive=true;web.flush.run();noCount();
        assert quickDraining && web.visibility==View.INVISIBLE;
        mediaActive=false;routeScreens();web.flush.run();pairedLayout(false);
        web.delay=false;web.fail=true;quick(true,"g");
        expire();expire();assert recovered==0 && web.visibility==View.INVISIBLE;
        expire();assert recovered==1 && timeout==null;
        System.out.println("PASS hidden handoff, rapid reversal, stale callbacks, missed fences, pause, media and recovery");
    }
    public static void main(String[] args){
        new MainActivity().frames();
        new MainActivity().movement();
        for(boolean swap:new boolean[]{false,true})new MainActivity().check(swap);
        MainActivity a=new MainActivity();
        a.primary=new FrameLayout(); a.secondary=new FrameLayout(); a.running=true;
        a.web=new WebView(a);
        rejectStage=true;
        a.routeScreens(); a.routeScreens();
        assert !a.paired && a.stage==null && a.stageUnavailable && !a.stageReady;
        assert a.primary.child()==a.web && a.secondary.child()==null && destroys==1;
        System.out.println("PASS partial secondary setup failure preserves primary and disposes once");
    }
}
class Parent {protected void onPause(){}}
class AynKeyService {static void detach(MainActivity activity){}}
"""
with TemporaryDirectory() as folder:
    file = Path(folder) / "MainActivity.java"
    file.write_text(java)
    subprocess.run(["java", "-ea", str(file)], check=True)
