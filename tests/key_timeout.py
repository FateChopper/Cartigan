"""Use the shipped Java learning timeout, assignment and cancellation with test doubles."""
from pathlib import Path
import subprocess,tempfile
hardware=Path('app/src/main/java/dev/thor/home/Hardware.java').read_text()
def part(start,end):
 return hardware[hardware.index(start):hardware.index(end,hardware.index(start))]
src="""
class TimeoutTest {
 String learning,held,msg;
 int writes;
 Object host;
 class Toast {
   static int LENGTH_LONG=1,LENGTH_SHORT=0;
   Toast makeText(Object h,String m,int l){msg=m;return this;}
   void show(){}
 }
 Toast toast=new Toast();
 class Binding {
  Binding edit(){return this;}
  Binding putString(String key,String s){assert s.equals("quick");writes++;return this;}
  void apply(){}
 }
 Binding bindings=new Binding();
 java.util.function.Consumer<String> input=s->{assert s.equals("mappingChanged");};
 class Handler {void removeCallbacks(Runnable r){}}
 Handler main=new Handler();
 Runnable repeat=()->{};
 java.util.List<String> triggers=new java.util.ArrayList<>();
""" + part('private final Runnable timeout','org.json.JSONObject exportControls').split('    org.json')[0] + part('private void cancelInput()', 'boolean filteredAyn()') + """
 void check(){
    learning="quick";timeout.run();assert learning==null && writes==0 && msg.contains("spare key");
    learning="quick";assign("pad/1");timeout.run();assert writes==1 && msg.contains("Quick panel assigned");
    learning="a";timeout.run();assert writes==1 && msg.contains("unchanged");
    msg=null;learning="quick";cancelInput();timeout.run();assert msg==null && writes==1;
 }
 public static void main(String[] args){new TimeoutTest().check();}
}
"""
with tempfile.TemporaryDirectory() as d:
 p=Path(d)/'TimeoutTest.java'
 p.write_text(src.replace('Toast.makeText','toast.makeText'))
 subprocess.run(['java','-ea',str(p)],check=True)
print('Timeout, mapping, generic timeout and focus-loss cancellation checks passed')
