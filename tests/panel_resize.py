"""Execute the real sizing and reflow methods against the same long-lived rail."""
import subprocess,tempfile
from pathlib import Path

src=Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home'
s=(src/'LaunchPanel.java').read_text()
def part(a,b):return s[s.index(a):s.index(b,s.index(a))]
java="""class Test {
    static class DeskGlyph {enum Shape {APPS,CARTRIDGE,BUTTONS,DEVICE,HOME}}
    static class LinearLayout {
        static int HORIZONTAL=0,VERTICAL=1,GONE=8;
        int orientation,visibility;
        static class LayoutParams {
            int width,height,start;
            void setMarginStart(int n){start=n;}
        }
        LayoutParams lp=new LayoutParams();
        LayoutParams getLayoutParams(){return lp;}
        void setLayoutParams(LayoutParams n){lp=n;}
        void setPadding(int l,int t,int r,int b){}
        void setOrientation(int o){orientation=o;}
        int getVisibility(){return visibility;}
        void requestLayout(){}
    }
    int GONE=8,lastWidth,lastHeight;
    float lastDensity,lastFont,fontScale=1,density=1;
    LinearLayout column=new LinearLayout(),rail=new LinearLayout(),brand=new LinearLayout(),icon=new LinearLayout();
    int apps,library,controls,retry,home,calls;
    void mark(int button,DeskGlyph.Shape glyph){calls++;}
    PanelSize size;
    int dp(int x){return Math.round(x*density);}
    Test getResources(){return this;}
    Test getConfiguration(){return this;}
    Test getDisplayMetrics(){return this;}
""" + part('    static final class PanelSize', '    private final TextView detail;') + part('    private void fit(', '    private void mark(') + """
    void test(){
        for(int iteration=0;iteration<30;iteration++){
            for(float d:new float[]{1,1.25f,2,3}){
                density=d;
                for(float f:new float[]{1,1.5f,2}){
                    fontScale=f;
                    for(int w:new int[]{800,424,280,1080,480,1920}){
                        fit(dp(w),dp(480));
                        boolean wide=w>=650*f && w>=480*1.28f;
                        assert (column.orientation==0)==wide;
                        assert rail.lp.start==(wide?dp(28):0);
                        assert brand.lp.width==(wide?dp(258):-1);
                        int span=rail.lp.width+2*dp(14)+(wide?rail.lp.start+brand.lp.width:0);
                        assert span<=dp(w)+1;
                        assert icon.lp.width==icon.lp.height;
                        int before=calls;
                        fit(dp(w),dp(480));
                        assert before==calls;
                    }
                }
            }
        }
    }
    public static void main(String[] args){new Test().test();}
}"""
with tempfile.TemporaryDirectory() as d:
    p=Path(d)/'Test.java'
    p.write_text(java)
    subprocess.run(['java','-ea',p],check=True)
print('PASS 2,160 native panel measurements, device density, font changes, reflow, margins and repeat suppression')

