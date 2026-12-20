"""Check the production spinner's projection, wake and callback lifecycle on a host JVM."""
from pathlib import Path
import re
import subprocess
import tempfile

src = Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home'
turntable = re.sub(r'(?m)^(package|import) [\w.]+;\s*','',(src/'Turntable.java').read_text())
hardware = (src/'Hardware.java').read_text()
selection = hardware[hardware.index('private boolean useSpotlight()'):hardware.index('void beginGame()')]
start = hardware.index('private final class Spinner extends View')
spinner = hardware[start:hardware.index('private final Spinner spinner;',start)]
spinner = spinner.replace('android.graphics.Canvas','Canvas')

model = r"""
record Bitmap(int getWidth,int getHeight) {boolean isRecycled(){return false;}}
class Paint {
    static final int ANTI_ALIAS_FLAG=1;
    Paint(int flags){}
    void setColor(int color){}
}
class Matrix {
    float[] values;
    void setValues(float[] a){values=a.clone();}
}
class Canvas {
    int saves;
    boolean side, front, back, gallery;
    float lift, bank, radius, reflection;
    float[] m;
    void save(){saves++;}
    void restore(){assert saves>0;saves--;}
    void translate(float x,float y){if (m==null && x==0) lift=-y;}
    void rotate(float degrees){bank=degrees;}
    void drawOval(float l,float t,float r,float b,Paint paint){
        assert m==null && bank==0 && lift==0 && t>=79 && b<=87 && -l==r;
        radius=Math.max(radius,r);
    }
    void scale(float sx,float sy){assert sx>0 && sx==sy;}
    void concat(Matrix matrix){m=matrix.values;}
    void drawRoundRect(float l,float t,float r,float b,float a,float d,Paint paint){
        side=true;
        verify(l,t,r,b);
    }
    void drawRect(float l,float t,float r,float b,Paint paint){}
    void verify(float l,float t,float r,float b){
        for (float x:new float[]{l,r}) for (float y:new float[]{t,b}) {
            float depth=m[6]*x+m[8];
            float left=212+(m[0]*x+m[2])/depth;
            float top=127+y/depth;
            // Reserve five additional units for the lift.
            assert depth>0 && left>=0 && left<=424;
            assert top>=45 && top<=217 : top;
            double angle=Math.toRadians(bank);
            double posed=127-lift+(left-212)*Math.sin(angle)+(top-127)*Math.cos(angle);
            assert posed>40 && posed<=217 : posed;
        }
    }
}
class CompanionArt {
    void glint(Canvas c,float sine){
        assert c.front && !c.gallery;
        c.reflection=212+162*sine;
    }
    void object(Canvas c, Bitmap art,int accent,boolean dark,boolean gallery,boolean back){
        c.back=back;
        c.front=!back;
        c.gallery=gallery;
        float r=gallery?Math.min(366f/art.getWidth(),161f/art.getHeight()):1;
        float x=gallery?r*art.getWidth()/2:72;
        float y=gallery?r*art.getHeight()/2:75;
        c.verify(-x,-y,x,y);
        assert c.m[0]>0; // No reversed artwork or mirrored type.
    }
}
class Context {}
class SystemClock {
    static long now;
    static long uptimeMillis(){return now;}
}
class View {
    static final int VISIBLE = 0;
    boolean visible=true;
    Runnable pending;
    int vsyncRequests;
    View(Context context){}
    void invalidate(){}
    int getWidth(){return 1240;}
    int getHeight(){return 1080;}
    boolean isShown(){return visible;}
    int getWindowVisibility(){return visible?0:8;}
    int getVisibility(){return getWindowVisibility();}
    void postOnAnimation(Runnable r){
        assert pending==null;
        vsyncRequests++;
        pending=r;
    }
    void removeCallbacks(Runnable r){if (pending==r) pending=null;}
    void onDetachedFromWindow(){}
    void onDraw(Canvas c){}
}
class MotionCases {
    final CompanionArt artworkFace=new CompanionArt();
    final View labels=new View(null);
    boolean active=true, spotlight=true, gallery=false, companionDark;
    String playingFace="";
    int nextRate=100;
""" + hardware[hardware.index('    private long artTime('):hardware.index('    void stageCompanion(')] + """
    int accent;
    Bitmap artwork;
    boolean playing(){return active;}
    class Idle {
        boolean allowed=true, asleep=false;
        boolean art=true;
        boolean showingArt(){return art;}
        boolean motionAllowed(){return allowed;}
        boolean dimmed(){return asleep;}
        int controlHeight(){return 166;}
    }
    final Idle gamePanel=new Idle();
""" + selection + spinner + r"""
    void run() {
        Turntable t=new Turntable();
        int frames=0;
        for (boolean gallery:new boolean[]{true,false})
        for (Bitmap b:new Bitmap[]{null,new Bitmap(400,800),new Bitmap(1200,330)}) {
            float[] last=null;
            boolean sawSide=false;
            for (int ms=0; ms<=36000; ms+=4) {
                Canvas c=new Canvas();
                t.draw(c,artworkFace,b,0,false,gallery,ms);
                assert c.saves==0 && c.front && !c.back;
                assert c.gallery==(gallery&&b!=null);
                // Both native and HTML use the same eighteen-second yaw.
                double yaw=.235*Math.sin(2*Math.PI*ms/18000);
                assert Math.abs(c.m[0]-Math.cos(yaw))<.00001;
                assert Math.abs(c.m[2]-6*Math.sin(yaw))<.00001;
                assert c.m[0]>=.97f && c.m[0]<=1f;
                double phase=2*Math.PI*ms/18000;
                if (c.gallery) {
                    assert c.bank==0 && c.radius==0 && c.reflection==0;
                    assert Math.abs(c.lift-2*(1-Math.cos(phase)))<.00001;
                } else {
                    assert Math.abs(c.lift-2.4*(1-Math.cos(3*phase)))<.00001;
                    assert Math.abs(c.bank-1.4*Math.sin(2*phase))<.00001;
                    assert Math.abs(c.radius-(53-2*c.lift))<.00001;
                    assert Math.abs(c.reflection-(212+162*Math.sin(yaw)))<.0001;
                }
                if (ms%9000==0) assert !c.side;
                if (last!=null) {
                    assert Math.abs(c.m[2]-last[2])<.0021f;
                    assert Math.abs(c.m[8]-last[8])<.0001f;
                }
                sawSide|=c.side;
                last=c.m;
                frames++;
            }
            // A full-width panorama completely obscures its side wall.
            assert sawSide==!(gallery && b!=null && b.getWidth()>b.getHeight());
        }
        Spinner view=new Spinner(null);
        // Per-title faces win over either global default, then release on reset.
        artwork=new Bitmap(360,480);
        gamePanel.allowed=false;
        for (boolean defaultSpotlight:new boolean[]{true,false}) {
            spotlight=defaultSpotlight;
            gallery=!defaultSpotlight;
            for (String face:new String[]{"Gallery","Spotlight","Cartridge",""}) {
                playingFace=face;
                Canvas selected=new Canvas();
                view.onDraw(selected);
                boolean expectSpot=face.isEmpty()?defaultSpotlight:face.equals("Spotlight");
                boolean expectGallery=face.isEmpty()?!defaultSpotlight:face.equals("Gallery");
                assert useSpotlight()==expectSpot && useGallery()==expectGallery;
                assert selected.front && selected.gallery==expectGallery && view.pending==null;
            }
        }
        artwork=null;
        spotlight=true;
        gallery=false;
        gamePanel.allowed=true;
        view.onDraw(new Canvas());
        assert view.pending!=null;
        SystemClock.now=2400;
        gamePanel.asleep=true;
        view.refresh();
        assert view.pending==null;
        SystemClock.now=60000;
        Canvas paused=new Canvas();
        view.onDraw(paused);
        assert paused.front && paused.m[2]>1 && view.pending==null;
        gamePanel.asleep=false;
        view.refresh();
        Canvas awake=new Canvas();
        view.onDraw(awake);
        assert awake.front && view.pending!=null;
        assert java.util.Arrays.equals(awake.m,paused.m);
        assert awake.lift==paused.lift && awake.bank==paused.bank && awake.radius==paused.radius;
        // A detached page cannot leave a live animation or jump ahead on return.
        gamePanel.art=false;
        view.refresh();
        view.onDraw(new Canvas());
        assert view.pending==null;
        gamePanel.art=true;
        SystemClock.now+=9000;
        Canvas returned=new Canvas();
        view.refresh();
        view.onDraw(returned);
        assert java.util.Arrays.equals(awake.m,returned.m);
        assert awake.lift==returned.lift && awake.bank==returned.bank && awake.radius==returned.radius;
        for(int rate:new int[]{100,75,50}) {
            active=false;
            view.refresh();
            active=true;
            nextRate=rate;
            int before=view.vsyncRequests;
            view.onDraw(new Canvas());
            assert view.pending!=null && view.vsyncRequests==before+1;
            // A 120 Hz display should receive a new callback on each frame
            // at all three animation speeds.
            long start=SystemClock.now;
            for (int i=1;i<=120;i++) {
                SystemClock.now=start+Math.round(i*1000.0/120);
                Runnable callback=view.pending;
                view.pending=null;
                callback.run();
                Canvas sample=new Canvas();
                view.onDraw(sample);
                assert view.pending!=null && view.vsyncRequests==before+1+i;
            }
            SystemClock.now=start+4500*100/rate;
            Canvas quarter=new Canvas();
            view.onDraw(quarter);
            assert quarter.front && quarter.m[2]>1.39;
        }
        gamePanel.allowed=false;
        view.refresh();
        Canvas centered=new Canvas();
        view.onDraw(centered);
        assert centered.front && centered.m[2]==0 && view.pending==null;
        assert centered.lift==0 && centered.bank==0 && centered.reflection==212;
        gamePanel.allowed=true;
        labels.visible=false;
        view.refresh();
        view.onDraw(new Canvas());
        assert view.pending==null;
        labels.visible=true;
        view.refresh();
        view.onDraw(new Canvas());
        assert view.pending!=null;
        view.onDetachedFromWindow();
        assert view.pending==null;
        active=false;
        view.refresh();
        active=true;
        gamePanel.allowed=false;
        Canvas reduced=new Canvas();
        view.onDraw(reduced);
        assert reduced.front && view.pending==null;
        System.out.println("PASS "+frames+" front-facing projections, depth, rise, roll, shadow, reflection, 360 simulated 120 Hz callbacks, rates, dim, wake, tabs, reduced motion and teardown");
    }
    public static void main(String[] args){new MotionCases().run();}
}
"""

with tempfile.TemporaryDirectory() as work:
    path = Path(work)/'MotionCases.java'
    path.write_text(turntable+model)
    subprocess.run(['javac','--release','17',str(path)],check=True)
    subprocess.run(['java','-ea','-cp',work,'MotionCases'],check=True)
