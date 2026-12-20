"""Exercise the native submit path without a network, device or user keys."""
from pathlib import Path
import subprocess
import tempfile

java = Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home'
ui = (java/'ServiceKeys.java').read_text()
source = (java/'Services.java').read_text()
for call in ('Goal.SESSION, null', 'Goal.COVERS, () -> search(id, term)',
             'Goal.PROFILE, this::profile', 'Goal.SCRAPE, start'):
    assert 'keys(ServiceKeys.'+call+')' in source
assert 'LengthFilter(161)' in ui
assert 'apply.setOnClickListener(v -> submit(accept))' in ui
assert 'ACCESSIBILITY_LIVE_REGION_POLITE' in ui
assert 'afterTextChanged(Editable text) { error.setVisibility(View.GONE); }' in ui

goal = ui[ui.index('    enum Goal'):ui.index('    private final Goal goal;')]
submit = ui[ui.index('    private void submit('):ui.index('    private Button button(')]
test = r"""
import java.util.*;
class Credentials {
    static class View { static final int VISIBLE=0; }
    class TextView {
        String text="";
        boolean visible;
        void setVisibility(int state){visible=state==View.VISIBLE;}
        void setText(String value){text=value;}
    }
    class EditText extends TextView {
        void requestFocusFromTouch(){focus=this;}
        int length(){return text.length();}
        String getText(){return text;}
    }
    interface Apply {void accept(String art,String player,String key);}
    EditText grid=new EditText(), user=new EditText(), api=new EditText(),focus;
    Map<EditText,TextView> errors=Map.of(grid,new TextView(), user,new TextView(), api,new TextView());
    boolean showing=true;
    int calls;
    boolean isShowing(){return showing;}
    void dismiss(){showing=false;}
    Goal goal;
""" + goal + submit + r"""
    void run(Goal purpose, String artwork, String player, String key, int wrong) {
        showing=true; calls=0; focus=null; goal=purpose;
        grid.text=artwork; user.text=player; api.text=key;
        Apply commit=(a,p,k)->{
            calls++;
            assert !showing && a.equals(artwork.trim()) && p.equals(player.trim()) && k.equals(key.trim());
        };
        submit(commit);
        if (wrong==0) {
            submit(commit); // late duplicate click
            assert calls==1 && !showing && focus==null;
        } else {
            assert calls==0 && showing;
            assert focus==List.of(grid,user,api).get(wrong-1);
            TextView message=errors.get(focus);
            assert message.visible && !message.text.isEmpty() && !message.text.contains("sample");
            assert artwork.equals(grid.text) && player.equals(user.text) && key.equals(api.text);
        }
    }
    void check() {
        for (Goal task:Goal.values()) for (int mask=0;mask<8;mask++) {
            boolean art=(mask&1)!=0, player=(mask&2)!=0, key=(mask&4)!=0;
            int bad=0;
            if (task==Goal.COVERS) bad=art?0:1;
            else if (task==Goal.PROFILE || player || key) bad=!player?2:!key?3:0;
            run(task,art?" sample-art ":"",player?" sample player ":"",key?" sample-web ":"",bad);
        }
        for (String malformed:new String[]{"sample key","sample\nkey","s\u00a0mple","sample\u200bkey","x".repeat(161)}) {
            run(Goal.COVERS,malformed,"","",1);
            run(Goal.PROFILE,"","sample",malformed,3);
        }
        run(Goal.SESSION,"x".repeat(160),"","",0);
        run(Goal.PROFILE,"","  ","sample-key",2);
        run(Goal.COVERS,"   ","","",1);
    }
    public static void main(String[] args){new Credentials().check();}
}
"""
with tempfile.TemporaryDirectory() as temp:
    main = Path(temp)/'Credentials.java'
    main.write_text(test)
    subprocess.run(['java','-ea','--source','17',main],check=True)
print('PASS four service tasks, required fields, recovery focus, privacy, blank Steam fallback and late clicks')
