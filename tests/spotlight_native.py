"""Record Spotlight's real Java drawing commands on a host JVM. No device required."""
from pathlib import Path
import re
import subprocess
import tempfile

src = Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home'


def implementation(name):
    return re.sub(r'(?m)^(package|import) [\w.]+;\s*', '', (src/name).read_text())


fixture = """
record Bitmap(int getWidth, int getHeight, boolean isRecycled) {}
class Color {
    static final int WHITE = -1;
    static int red(int c) { return c>>16 & 255; }
    static int green(int c) { return c>>8 & 255; }
    static int blue(int c) { return c & 255; }
    static int rgb(int r,int g,int b) {return 0xff000000|r<<16|g<<8|b;}
}
class RectF { void set(float left,float top,float right,float bottom) {} }
class Shader {enum TileMode { CLAMP }}
class LinearGradient extends Shader {
    LinearGradient(float x,float y,float x2,float y2,int a,int b,TileMode mode) {assert y2>y;}
}
class Path {
    void moveTo(float x,float y) {}
    void lineTo(float x,float y) {}
    void close() {}
}
class Typeface {
    static final int BOLD=1, NORMAL=0;
    static Typeface create(String family, int style) {return new Typeface();}
}
class Paint {
    static final int ANTI_ALIAS_FLAG=1, FILTER_BITMAP_FLAG=2;
    int ink;
    void setColor(int color) {ink=color;}
    void setShader(Shader s) {}
    void setTypeface(Typeface t) {}
    float textSize;
    void setTextSize(float size) {assert size>0;textSize=size;}
    float measureText(String text) {return text.length()*.5f*textSize;}
    int breakText(String text,boolean forward,float maxWidth,float[] measuredWidth) {
        assert forward;
        return Math.min(text.length(),(int)(maxWidth/(textSize*.5f)));
    }

}
class TextPaint extends Paint {TextPaint(int flags) {}}
class TextUtils {
    enum TruncateAt {END}
    static String ellipsize(String value,Paint p,float width,TruncateAt at) {
        assert width>0;
        int n=p.breakText(value,true,width,null);
        return n==value.length()?value:value.substring(0,Math.max(0,n-1))+"…";
    }
}
class Canvas {
    int saves,paths,images;
    boolean tinted;
    List<String> labels = new ArrayList<>();
    void save() {saves++;}
    void restore() {assert --saves==0;}
    void translate(float x,float y) {}
    void scale(float x,float y) {assert x==y && x>0;}
    void drawCircle(float x,float y,float radius,Paint p) {}
    void drawRect(float x,float y,float r,float b,Paint p) {}
    void drawRoundRect(float x,float y,float r,float b,float u,float v,Paint p) {}
    void drawText(String value,float x,float y,Paint p) {assert saves==0; labels.add(value);}
    void drawPath(Path shape,Paint p) {paths++; tinted |= p.ink==0xff117776;}
    void drawBitmap(Bitmap art,Object source,RectF target,Paint p) {
        assert art!=null && !art.isRecycled();
        images++;
    }
}
class Cases {
    public static void main(String[] args) {
        Spotlight spot = new Spotlight();
        PlayStatus status = new PlayStatus(new Typeface());
        status.clock = "11:58 PM";
        status.battery = 100;
        int count=0;
        for (int[] screen : new int[][]{{424,369,66},{1240,1080,166},{672,378,66}})
        for (Bitmap art : new Bitmap[]{null,new Bitmap(400,500,true),new Bitmap(400,500,false)})
        for (boolean night : new boolean[]{true,false})
        for (boolean labels : new boolean[]{true,false}) {
            boolean fallback=art==null || art.isRecycled();
            if (!fallback && !labels) continue; // Full cover goes through CompanionArt.
            Canvas c = new Canvas();
            spot.draw(c,screen[0],screen[1],screen[2],art,"Horizon Coast","GameCube",83,
                      0xff117776,night,labels,status);
            assert c.saves==0 && c.images==(fallback?0:1);
            assert fallback ? c.paths>=12 && c.tinted : c.paths==0;
            assert c.labels.equals(labels ? List.of("11:58 PM","Now playing","1:23","100%","Horizon Coast","GameCube") : List.of());
            count++;
        }
        for (String system : List.of("Android","Cartigan Originals","Nintendo 3DS")) {
            for (String title : List.of("Chronicles of the Lighthouse Keepers",
                   "A".repeat(33)+"🌙"+"B".repeat(12),"Distant worlds ".repeat(10))) {
                Canvas c=new Canvas();
                spot.draw(c,424,369,69,null,title,system,83,0xff117776,false,true,status);
                assert c.labels.size()==7 : c.labels;
                assert c.labels.get(1).equals(system.equals("Android")?"Now running":"Now playing");
                assert c.labels.get(6).equals(system);
                String first=c.labels.get(4),last=c.labels.get(5);
                assert first.length()<=34 && last.length()<=34;
                assert !Character.isHighSurrogate(first.charAt(first.length()-1));
                if (title.length()<60)
                    assert (first+last).equals(title.replace(" ","")) || (first+" "+last).equals(title);
                else assert last.endsWith("…");
                count++;
            }
        }
        System.out.println("PASS "+count+" native drawing checks");
    }
}
"""
with tempfile.TemporaryDirectory() as folder:
    source = Path(folder)/'Cases.java'
    source.write_text('import java.util.*;\n'+fixture+implementation('Beacon.java')+implementation('PlayStatus.java')+implementation('Spotlight.java'))
    subprocess.run(['javac','--release','17',str(source)],check=True)
    subprocess.run(['java','-ea','-cp',folder,'Cases'],check=True)
