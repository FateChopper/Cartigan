"""Compile the actual rocker handling against a deterministic Android audio double."""
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess

java = Path(__file__).resolve().parents[1] / 'app/src/main/java/dev/thor/home'
meter = (java / 'VolumeMeter.java').read_text()
activity = (java / 'MainActivity.java').read_text()


def section(source, start, end):
    pos = source.index(start)
    return source[pos:source.index(end, pos)]


code = (java / 'MeterWave.java').read_text().split('package dev.thor.home;')[1] + """
class Rocker {
""" + section(meter, '    private static final int READBACK_MS', '    private final AudioManager') + """
    static final int KEYCODE_VOLUME_UP=24, KEYCODE_VOLUME_DOWN=25, KEYCODE_VOLUME_MUTE=164;
    static final int ACTION_DOWN=0,ACTION_UP=1,STREAM_MUSIC=3,ADJUST_RAISE=1,ADJUST_LOWER=-1,
                     ADJUST_TOGGLE_MUTE=101,ADJUST_SAME=0,FLAG_SHOW_UI=1,MODE_NORMAL=0,VISIBLE=0,GONE=8;
    record KeyEvent(int getKeyCode,int getAction,int getRepeatCount,long getDownTime){
        boolean isCanceled(){return getRepeatCount<0;}
    }
    static class AudioManager {
        boolean fixed,deny,mute,failRead,failAfter,ignore;
        int level=5,mode,steps,stock,requests;
        int getMode(){return mode;}
        boolean isVolumeFixed(){return fixed;}
        int getStreamMaxVolume(int stream){return 10;}
        int getStreamMinVolume(int stream){return 0;}
        boolean isStreamMute(int stream){return mute;}
        int getStreamVolume(int stream){
            if(failRead)throw new SecurityException();
            return level;
        }
        void adjustStreamVolume(int stream,int delta,int flags){
            assert stream==STREAM_MUSIC;
            if(delta==ADJUST_SAME){assert flags==FLAG_SHOW_UI;stock++;return;}
            assert flags==0;
            if(deny)throw new SecurityException();
            requests++;
            if(ignore)return;
            if(delta==ADJUST_TOGGLE_MUTE)mute=!mute;
            else level=Math.max(0,Math.min(10,level+delta));
            steps++;
            if(failAfter)failRead=true;
        }
    }
    AudioManager audio=new AudioManager();
    static class SystemClock {static long now;static long uptimeMillis(){return now;}}
    static class ValueAnimator {static boolean enabled=true;static boolean areAnimatorsEnabled(){return enabled;}}
    static class HapticFeedbackConstants {static int CLOCK_TICK=4;}
    int visibility=GONE; boolean enabled=true,muted,motion=true,haptics=true; int percent; String label;
    MeterWave wave=new MeterWave();
    java.util.function.BooleanSupplier outside;
    int feedback,held=-1,delay,readDelay;
    long lastSignal,nextStep,confirmBy;
    static long androidUntil;
    int pendingLevel=-1,pendingDirection;
    boolean pendingMute;
    Rocker clock=this;
    boolean attached=true;
    int getVisibility(){return visibility;}
    boolean isAttachedToWindow(){return attached;}
    void performHapticFeedback(int tick){assert tick==4;feedback++;}
    long[] presses={-1,-1,-1};
    Runnable refresh=this::refreshLevel, hide=()->setVisibility(GONE);
    void setVisibility(int value){visibility=value;}
    void setContentDescription(String label){}
    Runnable repeat=this::repeatStep;
    void removeCallbacks(Runnable event){if(event==repeat)delay=0;}
    void postDelayed(Runnable event,int ms){
        assert ms>0;
        if(event==repeat){assert delay==0;delay=ms;}
        if(event==refresh)readDelay=ms;
    }
    void tick(){
        assert delay>0;
        SystemClock.now+=delay;
        delay=0;
        repeat.run();
    }
    void invalidate(){}
    boolean running=true,ready=true,dispatching,rendererLost,focus=true;
    Rocker pad=null,desk,rescue,entrance=this;
    boolean nativeStartup,retryRequested,homeChooserOpen,hidden,busy;
    boolean isShown(){return !hidden;}
    boolean canOpen(){return !busy;}
    boolean hasWindowFocus(){return focus;}
    Rocker volumeMeter=this;
""" + section(meter,'    void pause()', '    @Override protected void onDetachedFromWindow') + section(
    meter, '    boolean key(KeyEvent event)', '    @Override protected void onDraw'
) + section(activity, '    private boolean controlsVolume(', '    @Override public boolean dispatchKeyEvent') + """
    boolean down(int code,int repeats){return volumeKey(new KeyEvent(code,0,repeats,123));}
    boolean up(int code){return volumeKey(new KeyEvent(code,1,0,123));}
    void check(){
        assert !down(42,0) && !up(24) && !down(24,1);
        assert down(24,0) && delay==360 && down(24,1) && down(24,2);
        assert audio.steps==1 && feedback==1;
        tick();assert delay==112;tick();
        assert up(24) && delay==0 && feedback==1;
        assert audio.steps==3 && audio.level==8 && label.equals("80%") && visibility==VISIBLE;
        assert !up(24) && !down(24,3);
        assert down(25,0) && up(25) && audio.level==7;
        assert down(164,0) && down(164,1) && delay==0 && up(164) && label.equals("Mute") && audio.steps==5;
        assert down(164,0) && up(164) && percent==70;
        audio.level=1;
        assert down(25,0) && label.equals("Mute");
        pause(); assert visibility==GONE && !up(25) && !down(25,1);
        enabled=false; assert !down(24,0); enabled=true;
        focus=false; assert !down(24,0); focus=true;
        dispatching=true; assert !down(24,0); dispatching=false;
        running=false; assert !down(24,0); running=true;
        audio.mode=2; assert !down(24,0); audio.mode=0;
        audio.fixed=true; assert !down(24,0); audio.fixed=false;
        audio.deny=true; assert !down(24,0) && !up(24); audio.deny=false;
        assert audio.level==0;
        audio.failRead=true; assert !down(24,0) && !up(24) && audio.level==0;
        audio.failRead=false;audio.failAfter=true;
        assert down(24,0) && up(24) && audio.level==1 && visibility==GONE;
        audio.failRead=audio.failAfter=false; audio.level=4; refresh.run(); assert label.equals("40%");
        hide.run(); assert visibility==GONE;
        ready=false;pad=this;assert !down(24,0);
        nativeStartup=true;
        int before=audio.steps;
        for (int i=0;i<9;i++){
            hidden=i==0;busy=i==1;retryRequested=i==2;homeChooserOpen=i==3;
            desk=i==4?this:null;rescue=i==5?this:null;focus=i!=6;
            rendererLost=i==7;enabled=i!=8;
            assert !down(24,0);
        }
        enabled=true;
        assert audio.steps==before && down(24,0) && down(24,1);
        tick();
        assert down(24,-1) && !down(24,2) && !up(24);
        assert audio.steps==before+2 && label.equals("60%") && visibility==VISIBLE;
        KeyEvent upKey=new KeyEvent(24,0,0,234);
        assert !controlsVolume(upKey);
        desk=this;nativeStartup=false;rendererLost=true;
        assert controlsVolume(upKey) && controlsVolume(new KeyEvent(24,1,0,234));
        assert audio.steps==before+3 && label.equals("70%");
        dispatching=true;assert !controlsVolume(upKey);dispatching=false;
        hidden=true;assert !controlsVolume(upKey);hidden=false;
        focus=false;assert !controlsVolume(upKey);focus=true;
        rescue=this;assert !controlsVolume(upKey);rescue=null;
        running=false;assert !controlsVolume(upKey);running=true;
        enabled=false;assert !controlsVolume(upKey);
        assert audio.steps==before+3;
    }
    void hold(){
        assert down(24,0);
        while(delay>0)tick();
        assert audio.level==10 && audio.steps==5 && feedback==1 && up(24);
        assert down(25,0);
        while(delay>0)tick();
        assert audio.level==0 && audio.steps==15 && feedback==2 && up(25);
        assert down(24,0);focus=false;tick();focus=true;
        assert audio.level==1 && delay==0 && up(24);
        assert down(24,0);audio.mode=2;tick();audio.mode=0;
        assert audio.level==2 && delay==0 && up(24);
        assert down(24,0);SystemClock.now+=4100;tick();
        assert audio.level==3 && delay==0 && up(24);
        assert down(24,0);outside=()->false;tick();
        assert audio.level==4 && delay==0 && up(24);
        outside=()->true;
        assert down(24,0);tick();assert audio.level==6;
        assert down(25,0) && up(24);tick();
        assert audio.level==4 && delay>0 && up(25) && delay==0;
        int old=feedback;
        haptics=false;motion=false;
        assert down(24,0) && up(24) && feedback==old && !wave.running(SystemClock.now);
        motion=true;ValueAnimator.enabled=false;
        assert down(24,0) && up(24) && !wave.running(SystemClock.now);
    }
    void firmwareRepeats(){
        audio.level=3;
        assert down(24,0) && audio.level==4;
        // Withhold the scheduled timer. Firmware repeats still advance a hold.
        SystemClock.now+=359;
        assert down(24,1) && audio.level==4;
        SystemClock.now++;
        assert down(24,2) && audio.level==5 && delay==112;
        repeat.run();
        assert audio.level==5;
        for(int n=0;n<112;n++){
            SystemClock.now++;
            assert down(24,n+3);
        }
        assert audio.level==6 && delay==112;
        tick();
        assert down(24,115) && audio.level==7 && feedback==1;
        assert up(24) && delay==0;
        SystemClock.now+=500;
        repeat.run();assert audio.level==7;
        for(int n=0;n<5;n++)assert down(25,0) && up(25);
        assert audio.level==2 && feedback==6;
    }
    void noChange(){
        audio.level=10;
        assert down(24,0);
        refresh.run();
        assert up(24) && audio.stock==0;
        audio.ignore=true;audio.level=5;
        assert down(24,0);
        audio.level=6; // Delayed Android readback is not a refusal.
        refresh.run();
        assert up(24) && audio.stock==0 && percent==60;
        assert down(24,0) && up(24);
        SystemClock.now+=180;refresh.run();
        assert audio.level==6 && audio.stock==1 && delay==0 && visibility==GONE;
        assert !down(24,0) && !up(24);
        assert !new Rocker().down(25,0);
        SystemClock.now+=3001;
        audio.ignore=false;
        assert down(25,0) && up(25) && audio.level==5;
    }
    void delayedHold(){
        // A slower audio route can confirm after the first poll but before repeat.
        audio.ignore=true;
        assert down(24,0);
        SystemClock.now+=190;refresh.run();
        assert audio.stock==0 && readDelay==170 && audio.requests==1;
        SystemClock.now+=170;
        audio.level=6;audio.ignore=false;
        repeat.run();
        assert audio.level==7 && delay==112 && audio.requests==2 && up(24);

        // Losing the first read must not prevent a later confirmed hold.
        audio.failAfter=true;
        assert down(25,0) && visibility==GONE && delay==360;
        audio.failAfter=audio.failRead=false;
        tick();
        assert audio.level==5 && delay==112 && audio.stock==0 && up(25);

        // Releasing after the early poll preserves fallback without another step.
        audio.ignore=true;
        assert down(24,0);
        SystemClock.now+=180;refresh.run();
        assert audio.stock==0 && up(24);
        SystemClock.now+=180;refresh.run();
        assert audio.requests==5 && audio.stock==1 && delay==0;
        SystemClock.now+=3001;
        assert down(24,0);
        SystemClock.now+=180;refresh.run();
        SystemClock.now+=180;repeat.run();
        assert audio.requests==6 && audio.stock==2 && delay==0 && up(24);
        SystemClock.now+=3001;
    }
    void unconfirmedRepeat(){
        assert down(24,0) && audio.level==6;
        audio.ignore=true;
        tick(); // Android confirmed the tap, then ignored a held step.
        assert audio.requests==2;
        SystemClock.now+=112;
        assert down(24,1);
        repeat.run();
        assert audio.requests==2 : "a pending adjustment must not be retried";
        SystemClock.now+=68;
        // A firmware event may arrive before the delayed readback callback.
        assert down(24,2);
        assert audio.stock==0 && audio.requests==2 && delay==180;
        SystemClock.now+=180;
        assert down(24,3);
        assert audio.stock==1 && delay==0 && visibility==GONE;
        assert audio.requests==2 && up(24);
        SystemClock.now+=3001;
        audio.ignore=false;
        assert down(25,0) && audio.level==5;
        audio.ignore=true;
        tick();
        SystemClock.now+=180;
        audio.level=4; // The other route took longer than a repeat to confirm.
        audio.ignore=false;
        refresh.run();
        assert down(25,1) && audio.level==3 && audio.stock==1;
        assert delay==112 && up(25);
    }
    void confirmedHoldRecovery(){
        assert down(24,0) && audio.level==6;
        // A cosmetic refresh fails after the write already succeeded.
        audio.failRead=true;
        SystemClock.now+=180;
        refresh.run();
        assert visibility==GONE && audio.requests==1;
        audio.failRead=false;
        SystemClock.now+=180;
        repeat.run();
        assert audio.level==7 && percent==70 && visibility==VISIBLE : "refresh dropped a confirmed hold";
        assert audio.requests==2 && delay==112 && up(24);
    }
    void slowRepeat(boolean timerFirst){
        assert down(25,0) && audio.level==4;
        audio.ignore=true;
        tick();
        assert audio.requests==2 && audio.level==4;
        SystemClock.now+=180;
        if(timerFirst)repeat.run();else refresh.run();
        assert audio.stock==0 && audio.requests==2 : "late second step fell back to Android";
        assert down(25,1) && audio.requests==2;
        SystemClock.now+=80;
        audio.level=3;audio.ignore=false;
        SystemClock.now+=100;
        if(timerFirst)refresh.run();else repeat.run();
        assert down(25,2) && audio.requests==3 && audio.level==2 && delay==112;
        repeat.run();
        assert audio.requests==3 && audio.stock==0 && up(25);
    }
    void releasedWhilePending(){
        assert down(24,0) && audio.level==6;
        audio.ignore=true;
        tick();
        SystemClock.now+=180;
        refresh.run();
        assert delay==180 && audio.requests==2 && audio.stock==0;
        assert up(24) && delay==0;
        // Feedback can update the meter after release, but never restart a hold.
        SystemClock.now+=180;
        audio.level=7;audio.ignore=false;
        refresh.run();
        repeat.run();
        assert percent==70 && delay==0 && audio.requests==2 && audio.stock==0;
    }
    void delayedDuplicate(){
        assert volumeKey(new KeyEvent(24,0,0,100));
        assert volumeKey(new KeyEvent(24,1,0,100));
        assert volumeKey(new KeyEvent(24,0,0,200));
        assert audio.requests==2 && feedback==2;
        // The filter can deliver an old event after a new press is active.
        assert volumeKey(new KeyEvent(24,0,0,100));
        assert volumeKey(new KeyEvent(24,1,0,100));
        assert audio.requests==2 && feedback==2 : "old DOWN adjusted the new press";
        tick();
        assert audio.level==8 && volumeKey(new KeyEvent(24,1,0,200));
        assert delay==0;
    }
    void oppositeFeedback(){
        audio.ignore=true;
        assert down(24,0);
        audio.level=4; // A delayed DOWN from a previous action cannot confirm UP.
        SystemClock.now+=180;
        refresh.run();
        SystemClock.now+=180;
        repeat.run();
        assert audio.requests==1 && audio.stock==1 && delay==0 : "unrelated change confirmed the wrong direction";
        assert up(24);
        SystemClock.now+=3001;
    }
    void waveGeometry(){
        long time=100;
        for(int n=0;n<300;n++){
            int target=(n*17)%101;
            float before=wave.position(time);
            wave.move(target,time,n==0);
            if(n>0)assert Math.abs(wave.position(time)-before)<.001f;
            for(int frame=0;frame<112;frame++){
                float level=wave.position(time+frame);
                assert level>=0 && level<=20;
                for(int i=0;i<20;i++){
                    float lift=MeterWave.lift(i,level,wave.strength(time+frame));
                    assert 15-lift>=9 && 29+lift<=35;
                }
            }
            time+=112;
            assert wave.position(time)==target/5f;
        }
        assert !wave.running(time+210) && wave.strength(time+210)==0;
    }
    public static void main(String[] args){
        new Rocker().check();
        new Rocker().hold();
        new Rocker().firmwareRepeats();
        new Rocker().noChange();
        new Rocker().delayedHold();
        new Rocker().confirmedHoldRecovery();
        new Rocker().slowRepeat(true);
        new Rocker().slowRepeat(false);
        new Rocker().releasedWhilePending();
        new Rocker().delayedDuplicate();
        new Rocker().oppositeFeedback();
        new Rocker().unconfirmedRepeat();
        new Rocker().waveGeometry();
    }
}
"""
with TemporaryDirectory() as temp:
    path = Path(temp) / 'Rocker.java'
    path.write_text(code)
    subprocess.run(['javac','--release','17',path], check=True)
    subprocess.run(['java','-ea','-cp',temp,'Rocker'], check=True)
print('PASS held volume, stale keys, late and opposite feedback, release, focus/call/lock cancellation, mute, haptics and 672,000 ripple bar bounds')
