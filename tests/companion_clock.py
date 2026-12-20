"""Run the actual game status callback against a deterministic host clock."""
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess

hw = (Path(__file__).resolve().parents[1] / "app/src/main/java/dev/thor/home/Hardware.java").read_text()
code = hw[hw.index("        private long started;"):hw.index("        @Override protected void onWindowVisibilityChanged", hw.index("        private long started;"))]
code = code.replace("android.text.format.DateFormat", "Time").replace("android.os.BatteryManager", "Meter")
code = code.replace("System.currentTimeMillis()", "nowWall")
test = """
class GameClock {
    static final int VISIBLE=0;
    static long nowWall=48_000;
    static class SystemClock {
        static long now=1_300;
        static long elapsedRealtime(){return now;}
    }
    static class Time {
        static java.text.DateFormat getTimeFormat(GameClock c){return java.text.DateFormat.getTimeInstance();}
    }
    static class Meter {
        static final int BATTERY_PROPERTY_CAPACITY=1;
        int reads;
        int getIntProperty(int key){reads++;return 62;}
        boolean isCharging(){return true;}
    }
    static class Status {String clock; int battery; boolean charging;}
    static class ObjectLayer {int pauses;void pause(){pauses++;}void refresh(){}}
    GameClock panelRoot=this, gamePanel=this, labels=this;
    final Status status=new Status();
    final ObjectLayer spinner=new ObjectLayer();
    final Meter meter=new Meter();
    GameClock getContext(){return this;}
    Meter getSystemService(Class<Meter> key){return meter;}
    boolean black, covered, hidden, artwork, off;
    boolean isShown(){return !hidden;}
    boolean inSession(){return true;}
    boolean showingArt(){return !covered;}
    boolean blackedOut(){return black;}
    int getWindowVisibility(){return off ? 8 : 0;}
    int getVisibility(){return artwork ? 8 : 0;}
    void invalidate(){}
    Runnable pending;
    long delay;
    void removeCallbacks(Runnable r){assert pending==r;pending=null;}
    boolean postDelayed(Runnable r,long d){assert pending==null;delay=d;pending=r;return true;}
""" + code + """
    void run(){
        startSession();
        assert meter.reads==1 && pending!=null && delay==12000;
        Runnable next=pending;
        pending=null;
        nowWall+=delay;
        SystemClock.now+=delay;
        next.run();
        assert delay==48000 && meter.reads==2;
        // Changing from bright to ordinary dim must preserve the queued tick.
        refreshPlayback();
        assert pending!=null && meter.reads==2;
        for(int i=0;i<5;i++){
            black=i==0;
            covered=i==1;
            hidden=i==2;
            artwork=i==3;
            off=i==4;
            refreshPlayback();
            assert pending==null && !clockScheduled;
            next.run();
            assert pending==null && meter.reads==2+i;
            black=covered=hidden=artwork=off=false;
            nowWall+=90_000;
            SystemClock.now+=90_000;
            refreshPlayback();
            assert pending!=null && meter.reads==3+i;
            assert delay==60000-Math.max(nowWall%60000,(SystemClock.now-1300)%60000);
        }
        assert spinner.pauses==1;
        finishSession();
        next.run();
        assert pending==null && !clockScheduled && meter.reads==7;
    }
    public static void main(String[] args){new GameClock().run();}
}
"""
with TemporaryDirectory() as folder:
    source = Path(folder)/"GameClock.java"
    source.write_text(test)
    subprocess.run(["java", "-ea", str(source)], check=True)
print("PASS companion clock alignment, blackout, app sheet, hidden labels, resume and teardown")
