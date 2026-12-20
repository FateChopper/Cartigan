"""Exercise the actual pointer owner with simulated Android monotonic times."""
from pathlib import Path
from subprocess import run
from tempfile import TemporaryDirectory

java = Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home'
activity = (java/'PocketActivity.java').read_text()
for guard in ('!hasWindowFocus()', 'grid.isLayoutRequested()', 'version!=tap.generation()',
              'getPositionForView(this)', 'getPointerCount()!=1', 'registerFrameCommitCallback',
              'entry){\n            cancelTap();', 'if(changed) cancelTap();',
              'entries.get(index)!=entry', 'if(valid && up)performClick()'):
    assert guard in activity, guard
assert 'grid.setOnItemClickListener' not in activity
for parent in ('grid', 'root'):
    assert parent+'.setMotionEventSplittingEnabled(false)' in activity
assert 'if(l!=ol || t!=ot || r!=or || b!=ob) nextFrame();' in activity

test = """
class Test {
    static final Object a=new Object(), b=new Object();
    static final PocketTap t=new PocketTap();
    static boolean press(){return t.press(a,1,5,100,115,400,0,0);}
    static boolean release(){return t.track(a,1,5,100,120,400,3,4,5,true);}
    public static void main(String[] args){
        assert !press() && !release();
        int old=t.invalidate(), current=t.invalidate();
        t.presented(old,85);
        assert !press();
        t.presented(current,90);
        assert !t.fresh(88,91,400);
        assert !t.fresh(101,100,400);
        assert !t.fresh(100,2050,400);
        assert !t.press(a,1,5,100,1100,2000,0,0);
        assert t.press(a,1,5,100,101,2000,0,0);
        assert t.track(a,1,5,100,1100,2000,0,0,5,true);
        assert press() && release() && !release();
        assert press();
        t.cancel(b);
        assert release();
        assert press();
        t.cancel(a);
        assert !release();
        assert press();
        assert !t.track(a,1,5,100,116,400,4,4,5,false) && !release();
        assert press() && !t.track(a,2,5,100,116,400,0,0,5,true) && !release();
        assert press() && !t.track(a,1,6,100,116,400,0,0,5,true);
        assert press() && !t.track(a,1,5,102,116,400,0,0,5,true);
        assert press() && !t.track(a,1,5,100,500,400,0,0,5,true);
        assert press() && !t.track(b,1,5,100,116,400,0,0,5,true);
        int changed=t.invalidate();
        t.presented(changed,118);
        assert !release() && !press();
        assert t.press(b,2,7,119,119,400,0,0);
        assert t.track(b,2,7,119,120,400,0,0,5,true);
    }
}
"""
with TemporaryDirectory() as folder:
    path = Path(folder)/'Test.java'
    path.write_text(test+(java/'PocketTap.java').read_text().split('package dev.thor.home;')[1])
    run(['java','-ea',str(path)],check=True)
print('Pocket tap ownership passed for fresh, queued, cancelled, moved, rebound and stale events')

# Exercise the production Android event path with deterministic input samples.
handler = activity[activity.index('        private boolean inside('):activity.index('        void bind(')]
events = """
class Test {
    static final class SystemClock { static long uptimeMillis(){return 125;} }
    static final class ViewConfiguration { static int getLongPressTimeout(){return 400;} }
    static class MotionEvent {
        static final int ACTION_DOWN=0,ACTION_UP=1,ACTION_MOVE=2,ACTION_CANCEL=3;
        static final int FLAG_WINDOW_IS_OBSCURED=1,FLAG_WINDOW_IS_PARTIALLY_OBSCURED=2;
        int action, count=1, flags, start=100;
        float x=3,y=3;
        float[] history;
        MotionEvent(int action,float... history){this.action=action;this.history=history;}
        int getPointerCount(){return count;}
        int getFlags(){return flags;}
        int getActionMasked(){return action;}
        int getHistorySize(){return history.length;}
        float getHistoricalX(int i){return history[i];}
        float getHistoricalY(int i){return 3;}
        float getX(){return x;}
        float getY(){return y;}
        long getDownTime(){return start;}
        int getPointerId(int i){return 5;}
    }
    interface Input { boolean onTouchEvent(MotionEvent event); }
    static class Tile implements Input {
        final PocketTap tap = new PocketTap();
        boolean resumed=true,focused=true,pressed;
        int token=1,slop=5,clicks;
        int getWidth(){return 70;}
        int getHeight(){return 70;}
        boolean hasWindowFocus(){return focused;}
        void setPressed(boolean v){pressed=v;}
        void performClick(){clicks++;}
        void cancelTap(){tap.cancel(this);setPressed(false);}
""" + handler + """
    }
    public static void main(String[] args){
        Tile tile=new Tile();
        MotionEvent down=new MotionEvent(0), up=new MotionEvent(1);
        tile.onTouchEvent(down);
        tile.tap.presented(0,95);
        tile.onTouchEvent(up);
        assert tile.clicks==0;
        for(int i=0;i<10;i++){
            tile.onTouchEvent(down);
            assert tile.pressed;
            MotionEvent move=new MotionEvent(2);
            switch(i){
                case 0 -> move.count=2;
                case 1 -> move.flags=1;
                case 2 -> move.flags=2;
                case 3 -> move=new MotionEvent(2,3,35,3);
                case 4 -> move=new MotionEvent(2,3,-1,3);
                case 5 -> move.action=3;
                case 6 -> tile.focused=false;
                case 7 -> tile.token++;
                case 8 -> move.y=70;
                case 9 -> move.start=88;
            }
            tile.onTouchEvent(move);
            tile.focused=true;
            assert !tile.pressed;
            tile.onTouchEvent(up);
            assert tile.clicks==0;
        }
        tile.onTouchEvent(down);
        tile.onTouchEvent(new MotionEvent(2,2,5,3));
        assert tile.pressed;
        tile.onTouchEvent(up);
        tile.onTouchEvent(up);
        assert tile.clicks==1 && !tile.pressed;
    }
}
"""
with TemporaryDirectory() as folder:
    path = Path(folder)/'Test.java'
    path.write_text(events+(java/'PocketTap.java').read_text().split('package dev.thor.home;')[1])
    run(['java','-ea',str(path)], check=True)
print('Pocket Android event handler passed split, historical, obscured, interrupted and valid taps on host')
