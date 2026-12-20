"""Test the actual native layout listener with repeat and hide events."""
from pathlib import Path
import tempfile,subprocess
src=Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home'
for name,view in [('RescueLibrary','root'),('PocketSearch','body')]:
    text=(src/(name+'.java')).read_text()
    assert text.index('PocketInsets.protect(getWindow(), '+view+');') < text.index('setContentView('+view+');')
code=(src/'PocketInsets.java').read_text()
ime=(src/'ImeInsets.java').read_text()
assert 'ImeInsets.install(root);' in (src/'CartiganIme.java').read_text()
java="""
class Build {static class VERSION {static int SDK_INT;}}
class FrameLayout extends View {
    int children=1,passes;
    WindowInsets insets;
    interface Layout {void change(View v,int l,int t,int r,int b,int pl,int pt,int pr,int pb);}
    Layout layout;
    void addOnLayoutChangeListener(Layout l){layout=l;}
    void setPadding(int l,int t,int r,int b){super.setPadding(l,t,r,b);passes++;}
    int getChildCount(){return children;}
    WindowInsets getRootWindowInsets(){return insets;}
}
class Window {boolean fits=true;void setDecorFitsSystemWindows(boolean v){fits=v;}}
class Insets {int left,top,right,bottom;}
class WindowInsets extends Insets {
    static class Type {
        static int systemBars(){return 1;}
        static int displayCutout(){return 2;}
        static int ime(){return 4;}
        static int navigationBars(){return 8;}
    }
    boolean keyboard;
    Insets getInsets(int types){assert types==(keyboard?10:7);return this;}
}
class View {
    int l=8,t=6,r=8,b=6;
    int getPaddingLeft(){return l;} int getPaddingTop(){return t;}
    int getPaddingRight(){return r;} int getPaddingBottom(){return b;}
    void setPadding(int a,int c,int d,int e){l=a;t=c;r=d;b=e;}
    java.util.function.BiFunction<View,WindowInsets,WindowInsets> handler;
    void setOnApplyWindowInsetsListener(java.util.function.BiFunction<View,WindowInsets,WindowInsets> h){handler=h;}
}
""" + ime[ime.index("final class ImeInsets"):] + code[code.index('final class PocketInsets'):] + """
class Test {
 public static void main(String[] args) {
   for(int sdk=29;sdk<=35;sdk++){
     Build.VERSION.SDK_INT=sdk;
     Window w=new Window();View v=new View();
     FrameLayout f=new FrameLayout();
     ImeInsets.install(f);
     if(sdk==29)assert f.handler==null;
     else {
       for(int i:new int[]{0,48,32,0}){
         WindowInsets x=f.insets=new WindowInsets();
         x.bottom=i;x.left=i/2;x.right=i/4;x.keyboard=true;
         assert x==f.handler.apply(f,x);
         int n=f.passes;
         f.layout.change(f,0,0,0,0,0,0,0,0);
         assert f.b==i && f.l==i/2 && f.r==i/4 && f.t==0 && n==f.passes;
         f.children=0;
         f.layout.change(f,0,0,0,0,0,0,0,0);
         assert f.b==0 && f.l==0 && f.r==0;
         f.children=1;
       }
     }
     PocketInsets.protect(w,v);
     if(sdk==29){assert w.fits&&v.handler==null;continue;}
     assert !w.fits;
     for(int b:new int[]{48,48,16,235,235,48,0})for(int side:new int[]{0,32,72,0}){
        WindowInsets x=new WindowInsets();x.bottom=b;x.left=side;x.right=side/2;x.top=side/4;
        assert x==v.handler.apply(v,x);
        assert v.l==8+side&&v.r==8+side/2&&v.t==6+side/4&&v.b==6+b;
     }
   }
 }
}"""
with tempfile.TemporaryDirectory() as tmp:
    path=Path(tmp)/'Test.java'
    path.write_text(java)
    subprocess.run(['javac',path],check=True)
    subprocess.run(['java','-ea','-cp',tmp,'Test'],check=True)
print('PASS search and game list system bar, cutout, keyboard and restore padding on SDK doubles 29–35')
