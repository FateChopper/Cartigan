"""Exercise the native app grid's real refresh with a deterministic focus owner."""
from pathlib import Path
import subprocess
import tempfile

home = Path(__file__).resolve().parents[1] / 'app/src/main/java/dev/thor/home'
src = (home/'PocketActivity.java').read_text()
assert 'if(!active(request))return;\n                publishApps(result);' in src
assert 'back=button("Back",v->onBackPressed());' in src
assert 'restoreFilter(getLastNonConfigurationInstance());' in src and 'find.setSaveEnabled(false);' in src
assert 'if (drawerKey(event)) return true;' in src and 'putString(' not in src
def method(start, end):
    return src[src.index(start):src.index(end, src.index(start))]

code = """
import java.util.*;
""" + (home/'PocketQuery.java').read_text().split('package dev.thor.home;')[1] + """
class Drawer {
    record ComponentName(String pkg, String activity){}
    static class PocketApps {
        static class Entry {
            ComponentName component;
            String terms;
            Entry(String pkg, String name) {
                component = new ComponentName(pkg,name);
                terms = PocketQuery.fold(pkg+" "+name);
            }
        }
    }
    class View {
        String label;
        int index = -1;
        int columns=4, height=228;
        boolean layout;
        boolean isLayoutRequested(){return layout;}
        int getNumColumns(){return columns;}
        int getHeight(){return height;}
        int getPaddingTop(){return 6;}
        int getPaddingBottom(){return 12;}
        int getVerticalSpacing(){return 10;}
        void reset(){}
        int getSelectedItemPosition(){return index;}
        int first, last=10;
        int getFirstVisiblePosition(){return first;}
        int getLastVisiblePosition(){return last;}
        void setSelection(int n){assert n >= 0 && n < entries.size(); index = n;}
        boolean hasFocus(){return focus == this;}
        void requestFocus(){focus=this;}
        void requestFocusFromTouch(){focus=this;}
        void setText(String s){label=s;}
        void setContentDescription(String s){}
        void evictAll(){}
        void notifyDataSetChanged(){}
        void recount(){}
    }
    View settings=new View(), back=new View(), grid=new View(), find=new View(), status=new View();
    View focus=settings, cache=new View(), tiles=new View(), editor;
    int restore, tileHeight=100, pageFrom=-1, pageTo;
    View navigator=new View();
    boolean live=true;
    boolean navigating(){return live;}
    boolean freshKey(KeyEvent e){return e.fresh;}
    static class KeyEvent {
        static final int KEYCODE_BUTTON_B=1, KEYCODE_BUTTON_L1=2, KEYCODE_BUTTON_R1=3, ACTION_DOWN=0;
        int action, code, repeat;
        boolean fresh=true, cancelled;
        KeyEvent(int code){this.code=code;}
        int getKeyCode(){return code;}
        int getRepeatCount(){return repeat;}
        int getAction(){return action;}
        boolean isCanceled(){return cancelled;}
    }
    boolean loaded, unavailable, headerUsed, catalogPending=true;
    List<PocketApps.Entry> entries=List.of(), all;
    String query="";
    ComponentName touched, restored, beforeSearch;
    boolean finished;
    void finish(){finished=true;}
    boolean isFinishing(){return finished;}
    boolean isDestroyed(){return false;}
    void nextFrame(){assert !catalogPending;}
""" + method('    private int locate(', '    @Override protected void onResume') + method(
    '    private void publishApps(', '    private boolean active(') + method(
    '    private boolean drawerKey(', '    private void focusGrid(') + method(
    '    private List<PocketApps.Entry> matching(', '    private void openSearch(').replace('@Override ', '') + """
    static final PocketApps.Entry one=new PocketApps.Entry("app.main","One"),
        two=new PocketApps.Entry("app.main","Two"),
        alias=new PocketApps.Entry("app.main","Alias"),
        other=new PocketApps.Entry("app.other","Two");
    void run() {
        publishApps(List.of(one,two));
        assert grid.hasFocus() && grid.index==0;
        grid.setSelection(1);
        publishApps(List.of(two,one));
        assert grid.index==0 && grid.hasFocus();
        touched=one.component;
        publishApps(List.of(one,other,two));
        assert grid.index==0 && touched==null && one.component.equals(restored);
        grid.setSelection(2);
        publishApps(List.of(alias,other));
        assert find.hasFocus() && grid.index==1 && status.label.equals("Choose another app");
        grid.requestFocus();
        publishApps(null);
        assert find.hasFocus() && entries.isEmpty() && unavailable;
        publishApps(List.of(other,one));
        assert grid.index==0 && restored.equals(other.component);
        query="no matches";
        publishApps(List.of(other,one));
        assert entries.isEmpty() && find.hasFocus();
        query="";
        back.requestFocus();
        publishApps(List.of(two));
        assert back.hasFocus();
        Drawer fresh=new Drawer();
        fresh.restored=two.component;
        fresh.restore=77;
        fresh.publishApps(List.of(alias,other));
        assert fresh.find.hasFocus() && fresh.grid.index==1;
        Drawer explicit=new Drawer();
        explicit.headerUsed=true;
        explicit.restored=two.component;
        explicit.publishApps(List.of(alias));
        assert explicit.settings.hasFocus();
    }
    void filter() {
        List<PocketApps.Entry> apps=List.of(one,other,two,alias);
        publishApps(apps);
        grid.setSelection(2);
        applyQuery("two");
        assert grid.hasFocus() && grid.index==1 && restored.equals(two.component);
        assert back.label.equals("Clear") && find.label.contains("two");
        grid.index=-1;
        assert selectedComponent().equals(two.component);
        grid.last=0;
        assert selectedComponent().equals(other.component);
        grid.last=10;
        Drawer rotated=new Drawer();
        rotated.restored=restored;
        rotated.restoreFilter(onRetainNonConfigurationInstance());
        rotated.publishApps(List.of(alias,two,one,other));
        assert rotated.entries.size()==2 && rotated.grid.index==0;
        assert rotated.query.equals("two") && rotated.back.label.equals("Clear");
        rotated.grid.setSelection(1);
        rotated.onBackPressed();
        assert !rotated.finished && rotated.grid.index==3 && rotated.entries.size()==4;
        assert rotated.restored.equals(other.component) && rotated.back.label.equals("Back");
        assert rotated.onRetainNonConfigurationInstance()==null;
        rotated.onBackPressed();
        assert rotated.finished;

        applyQuery("missing");
        assert entries.isEmpty() && find.hasFocus();
        onBackPressed();
        assert !finished && grid.index==2 && grid.hasFocus();
        applyQuery("missing");
        publishApps(List.of(alias,other));
        onBackPressed();
        assert find.hasFocus() && !finished;
        Drawer clean=new Drawer();
        clean.restoreFilter(null);
        clean.publishApps(apps);
        assert clean.entries.size()==4 && clean.query.isEmpty();
    }
    void pages() {
        List<PocketApps.Entry> list = new ArrayList<>();
        for(int i=0;i<18;i++) list.add(new PocketApps.Entry("app."+i, "Game "+i));
        publishApps(list);
        assert pageRows()==2 && status.label.contains("L/R Page");
        KeyEvent left=new KeyEvent(2), right=new KeyEvent(3);
        grid.setSelection(3);
        assert drawerKey(right) && grid.index==11;
        right.repeat=1;
        assert drawerKey(right) && grid.index==11;
        right.repeat=0;
        assert drawerKey(right) && grid.index==17;
        assert drawerKey(right) && grid.index==17;
        assert drawerKey(left) && grid.index==11;
        assert drawerKey(left) && grid.index==3;
        catalogPending=true;
        assert drawerKey(right) && grid.index==3;
        catalogPending=false;
        grid.layout=true;
        assert drawerKey(right) && grid.index==3;
        grid.layout=false;
        live=false;
        assert drawerKey(right) && grid.index==3;
        live=true;
        grid.height=12;
        grid.columns=3;
        pageFrom=-1;
        assert pageRows()==1 && drawerKey(right) && grid.index==6;
        applyQuery("game 1");
        assert grid.index==0 && drawerKey(right) && grid.index==3;
        KeyEvent b=new KeyEvent(1);
        b.fresh=false;
        assert drawerKey(b) && !query.isEmpty();
        b.fresh=true;
        b.cancelled=true;
        assert drawerKey(b) && !query.isEmpty();
        b.cancelled=false;
        assert drawerKey(b) && query.isEmpty() && !finished;
        for(int i=1;i<=100;i++){
            b.repeat=i;
            assert drawerKey(b) && !finished;
        }
        b.action=1; b.repeat=0;
        assert drawerKey(b) && !finished;
        b.action=0;
        assert drawerKey(b) && finished;
        assert !drawerKey(new KeyEvent(52));
    }
    public static void main(String[] args){new Drawer().run();new Drawer().filter();new Drawer().pages();}
}
"""
with tempfile.TemporaryDirectory() as tmp:
    path=Path(tmp)/'Drawer.java'
    path.write_text(code)
    subprocess.run(['javac','--release','17',path],check=True)
    subprocess.run(['java','-ea','-cp',tmp,'Drawer'],check=True)
print('PASS app grid return, reordering, removed aliases, changed packages, lookup failure, filter restoration, shoulder paging and held B')
