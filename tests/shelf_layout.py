"""Run the production recovery row policy at small, dual-screen, and television sizes."""
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess

src=Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home'
shelf=(src/'RescueLibrary.java').read_text()
assert 'setScreenReaderFocusable(true)' in shelf
assert 'setContentDescription((g.favorite?"Favorite. ":"")+g.title+", "+g.system+", "+g.filename)' in shelf
assert 'labels.addView(name,-1,-2)' in shelf and 'labels.addView(info,-1,-2)' in shelf
assert 'name.setMaxLines(metrics.titleLines)' in shelf
assert 'prompt.setVisibility(active?VISIBLE:INVISIBLE)' in shelf
assert 'ic_media_play' not in shelf and 'new CartridgePlate()' in shelf
assert 'list.setNextFocusUpId(search.getId())' in shelf and 'search.setNextFocusDownId(list.getId())' in shelf
assert 'if (metrics.cover==0) return;' in shelf
assert shelf.index('if (metrics.cover==0) return;')<shelf.index('storage.art(g.id)')
assert 'if (bound==g) cover.setImageBitmap(thumb)' in shelf
test="""package dev.thor.home;
class Probe {
    public static void main(String[] args) {
        int count=0;
        for (int w : new int[]{240,280,320,424,480,620,800,1080,1240,1920}) {
            for (int h : new int[]{180,240,300,384,480,540,720,1080}) {
                for (float f : new float[]{.85f,1f,1.2f,1.35f,1.5f,1.8f,2f}){
                    ShelfMetrics m = new ShelfMetrics(w,h,f);
                    int width = w - 2*m.margin;
                    int heading = width - 2*m.headerKey - m.backKey;
                    assert m.headerKey>=48 && m.backKey>=48;
                    assert heading>=80;
                    float labels=width-2*m.inset-m.cover-4-(m.cover>0?10:0)-(m.prompt?60*f:0);
                    assert labels>=5*17*f : w+" @ "+f+" = "+labels;
                    if(w<240*f) assert m.cover==0;
                    if(m.shortScreen) assert m.titleLines==1 && m.margin<=6;
                    if(w==800 && h==480 && f==1) assert m.prompt && m.cover==58 && m.titleLines==2;
                    if(w==280 && f==2) assert !m.prompt && m.narrow;
                    count++;
                }
            }
        }
        System.out.println("PASS "+count+" native recovery layout policies, readable label allocation and focus prompts");
    }
}"""
with TemporaryDirectory() as tmp:
    path=Path(tmp,'Probe.java')
    path.write_text(test)
    subprocess.run(['javac','--release','17','-d',tmp,src/'ShelfMetrics.java',path],check=True)
    subprocess.run(['java','-ea','-cp',tmp,'dev.thor.home.Probe'],check=True)

