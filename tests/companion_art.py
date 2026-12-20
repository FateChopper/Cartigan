"""Geometric checks for CompanionArt. Widths use deterministic estimates."""
from pathlib import Path
import re, tempfile, subprocess
here = Path(__file__).resolve()
src = here.parents[1]/'app/src/main/java/dev/thor/home/CompanionArt.java'
if not src.exists(): src=here.with_name("CompanionArt.java")
body=re.sub(r'(?m)^(?:package [\w.]+|import android\.[\w.*]+);\s*','',src.read_text())
body+=re.sub(r'(?m)^(?:package [\w.]+|import android\.[\w.*]+);\s*','',src.with_name('PlayStatus.java').read_text())
test = r"""
record Bitmap(int getWidth,int getHeight){boolean isRecycled(){return false;}}
class RectF {
    float l,t,r,b;
    void set(float l,float t,float r,float b){this.l=l;this.t=t;this.r=r;this.b=b;}
}
class Color {
    static final int WHITE=-1;
    static int red(int c){return c>>16&255;}
    static int green(int c){return c>>8&255;}
    static int blue(int c){return c&255;}
    static int rgb(int r,int g,int b){return 0xff000000|r<<16|g<<8|b;}
}
class Path {
    enum Direction {CW}
    void close(){}
    void reset(){}
    void lineTo(float x,float y){}
    void moveTo(float x,float y){}
    void cubicTo(float a,float b,float c,float d,float e,float f){}
    void addRoundRect(float a,float b,float c,float d,float e,float f,Direction direction){}
}
class Typeface {
    static final int NORMAL=0,BOLD=1;
    static Typeface create(String name,int weight){return new Typeface();}
}
class Shader {enum TileMode { CLAMP }}
class LinearGradient extends Shader {
    int start;
    LinearGradient(float x,float y,float r,float b,int start,int end,TileMode mode){this.start=start;}
    LinearGradient(float x,float y,float r,float b,int[] colors,float[] offsets,TileMode mode){
        assert x==-20 && r==20 && colors.length==3 && (colors[0]>>>24)==0 && (colors[2]>>>24)==0;
    }
}
class Paint {
    static final int ANTI_ALIAS_FLAG=1,FILTER_BITMAP_FLAG=2;
    int color; float size; Shader shader;
    void setColor(int c){color=c;}
    void setShader(Shader s){shader=s;}
    void setTextSize(float s){size=s;}
    void setTypeface(Typeface face){}
    float measureText(String text){
        double width=text.codePoints().mapToDouble(c->c>255?1:c==' '?.3:Character.isUpperCase(c)?.68:.56).sum();
        return (float)width*size;
    }
}
class TextPaint extends Paint {TextPaint(int flags){}}
class TextUtils {
    enum TruncateAt {END}
    static String ellipsize(String s,Paint p,float max,TruncateAt where){
        if(p.measureText(s)<=max)return s;
        while(!s.isEmpty()&&p.measureText(s+"…")>max)s=s.substring(0,s.offsetByCodePoints(s.length(),-1));
        return s+"…";
    }
}
record Box(float l,float t,float r,float b){
    float width(){return r-l;}
    float height(){return b-t;}
    float cx(){return (l+r)/2;}
    float cy(){return (t+b)/2;}
}
class Canvas {
    final int w,h,room;
    int clips,base,frames,highlights;
    float x,y,s=1;
    Box image;
    Bitmap art;
    Deque<float[]> stack=new ArrayDeque<>();
    List<Box> lines=new ArrayList<>();
    List<String> labels=new ArrayList<>();
    List<Integer> colors=new ArrayList<>();
    Canvas(int w,int h,int reserve){this.w=w;this.h=h;room=h-Math.min(h/3,Math.max(0,reserve));}
    void save(){stack.push(new float[]{x,y,s});}
    void restore(){float[] m=stack.pop();x=m[0];y=m[1];s=m[2];}
    void translate(float a,float b){x+=a*s;y+=b*s;}
    void scale(float a,float b){assert a==b&&a>0;s*=a;}
    void clipPath(Path p){clips++;}
    void drawPath(Path path,Paint p){}
    void drawCircle(float x,float y,float radius,Paint p){assert radius>0;}
    Box check(float l,float t,float r,float b){
        Box q=new Box(x+l*s,y+t*s,x+r*s,y+b*s);
        assert q.width()>0 && q.height()>0 && q.l()>=-.01 && q.r()<=w+.01 && q.t()>=-.01 && q.b()<=room+.01
            : q+" exceeds "+w+"x"+room;
        return q;
    }
    void drawRoundRect(float l,float t,float r,float b,float rx,float ry,Paint p){
        Box rect=check(l,t,r,b);
        if (p.shader!=null) {
            float left=(w-424*s)/2, top=(room-300*s)/2;
            assert rect.l()>=left+152*s && rect.r()<=left+272*s;
            assert rect.t()>=top+53*s && rect.b()<=top+71*s;
            highlights++;
        }
        frames++;
    }
    void drawRect(float l,float t,float r,float b,Paint p){
        if(stack.isEmpty()){
            assert l==0 && t==0 && r==w && b==h;
            base=((LinearGradient)p.shader).start;
        }else check(l,t,r,b);
    }
    void drawBitmap(Bitmap art,Object src,RectF rect,Paint paint){
        assert image==null && art!=null && src==null && paint.shader==null;
        this.art=art;
        image=check(rect.l,rect.t,rect.r,rect.b);
        assert Math.abs(image.width()/image.height()*art.getHeight()/art.getWidth()-1)<.002;
    }
    void drawText(String text,float l,float baseline,Paint p){
        assert p.shader==null && p.color>>>24==255;
        labels.add(text); colors.add(p.color);
        lines.add(check(l,baseline-.8f*p.size,l+p.measureText(text),baseline+.2f*p.size));
    }
}
class CompanionCases {
    static boolean near(float a,float b){return Math.abs(a-b)<.05;}
    static void inspect(Canvas c,boolean dark,boolean details,boolean gallery,Bitmap art,String title){
        assert c.stack.isEmpty() && c.s==1 && c.x==0 && c.y==0;
        assert c.base==(dark?0xff101924:0xfffafdff);
        assert c.art==art;
        float s=Math.min(c.w/424f,c.room/300f), top=(c.room-300*s)/2;
        if(art==null){
            assert c.clips==1 && c.frames>=16;
        }else{
            assert c.clips==0 && near(c.image.cx(),c.w/2f);
            float maxW=details?(gallery?366:122)*s:c.w*.96f;
            float maxH=details?(gallery?161:107)*s:c.room*.96f;
            float ratio=Math.min(maxW/art.getWidth(),maxH/art.getHeight());
            assert near(c.image.width(),art.getWidth()*ratio) && near(c.image.height(),art.getHeight()*ratio);
            assert near(c.image.cy(),details?top+(gallery?126:127.5f)*s:c.room/2f);
        }
        if(!details){assert c.labels.isEmpty();return;}
        assert c.labels.size()==6 && c.labels.get(0).equals("11:58 PM") && c.labels.get(3).equals("100%");
        assert c.labels.get(1).equals("Now playing");
        assert c.labels.get(2).equals("2:04") && c.labels.get(5).equals("Nintendo 3DS");
        assert c.labels.get(4).equals(title.isEmpty()?"Playing":title) || (title.length()>64 && c.labels.get(4).endsWith("…"));
        assert c.colors.get(4)==(dark?0xfff1faff:0xff132d38);
        Box status=c.lines.get(1),clock=c.lines.get(2),name=c.lines.get(4),system=c.lines.get(5);
        assert c.lines.get(0).r()<status.l() && clock.r()<c.lines.get(3).l();
        assert status.r()<clock.l() && near(status.cy(),clock.cy());
        assert near(name.cx(),c.w/2f) && near(system.cx(),c.w/2f) && name.b()<system.t();
        if(c.image!=null)assert Math.max(status.b(),clock.b())<c.image.t() && c.image.b()<name.t();
    }
    public static void main(String[] args){
        boolean[] both={false,true};
        PlayStatus status = new PlayStatus(new Typeface());
        status.clock = "11:58 PM";
        status.battery = 100;
        status.charging = true;
        int runs=0;
        CompanionArt renderer=new CompanionArt();
        for(int[] size:new int[][]{{320,240},{424,369},{1240,1080}})
        for(int reserve:new int[]{0,size[1]/6,size[1]})
        for(Bitmap cover:new Bitmap[]{null,new Bitmap(512,512),new Bitmap(360,720),new Bitmap(2048,448)})
        for(boolean dark:both)
        for(boolean details:both)
        for(boolean gallery:both)
        for(String title:new String[]{"","Moonlight","Horizon 🪐 航海 and distant planets ".repeat(4)}){
            Canvas c=new Canvas(size[0],size[1],reserve);
            try{
                int accent=dark?0xff09202c:0xfffdfefd;
                renderer.identify(new String[]{"Android","3DS","Dreamcast","Arcade","Custom",null}[runs%6]);
                renderer.drawBase(c,c.w,c.h,reserve,accent,dark,details,cover,
                              title,"Nintendo 3DS",124L,status);
                if (details) {
                    float unit=Math.min(c.w/424f,c.room/300f);
                    c.save();
                    c.translate((c.w-unit*424)/2,(c.room-unit*300)/2);
                    c.scale(unit,unit);
                    renderer.object(c,cover,accent,dark,gallery,false);
                    if (!gallery || cover==null) {
                        renderer.glint(c,(float)Math.sin((runs%3-1)*.235));
                        assert c.highlights==2;
                    }
                    c.restore();
                }
                inspect(c,dark,details,gallery,cover,title);
                runs++;
            }catch(AssertionError failure){
                throw new AssertionError(c.w+"x"+c.h+" reserve="+reserve+" dark="+dark+
                    " details="+details+" gallery="+gallery+" cover="+cover+" labels="+c.labels,failure);
            }
        }
        System.out.println("PASS "+runs+" native companion layouts, labels, image bounds, aspect and canvas balance");
    }
}
"""
with tempfile.TemporaryDirectory() as tmp:
    path = Path(tmp) / "CompanionCases.java"
    path.write_text("import java.util.*;\n" + body + test)
    subprocess.run(["javac", "--release", "17", "-d", tmp, path], check=True)
    subprocess.run(["java", "-ea", "-classpath", tmp, "CompanionCases"], check=True)
