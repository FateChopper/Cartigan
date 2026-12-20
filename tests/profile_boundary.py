"""Interleave an SD profile switch, delayed native delivery and real Home actions."""
from pathlib import Path
import os
from subprocess import run
from tempfile import TemporaryDirectory
from playwright.sync_api import sync_playwright

main = Path(__file__).resolve().parents[1] / 'app/src/main'
src = main/'java/dev/thor/home'
host = (src/'MainActivity.java').read_text()
storage = (src/'Storage.java').read_text()
# Run the actual native gates using a paused UI queue and fake folder identities.
gate = host[host.index('    private boolean acceptsSession('):host.index('    private final class Bridge')]
assert host.index('++profileSession;') < host.index('JSONObject.quote(data)+","+profileSession')
assert host.index('if(!acceptsSession(command,session))return;') < host.index('case "save":')
delivery = storage[storage.index('        Folder owner=current;', storage.index('    private void publishRoms(')):
                   storage.index('    void save(String json)')]
probe = """
class Switch {
    int profileSession;
    class Folder {}
    Folder current, presented;
    Switch activity=this;
    boolean closed;
    Runnable queued;
    int deliveries;
    void runOnUiThread(Runnable work){queued=work;}
    void emit(String key,String value){deliveries++;assert key.equals("roms")&&value.equals("B");}
""" + gate + storage[storage.index('    Object profileIdentity()'):storage.index('    boolean protectedArt(')] + """
    void post(String games){
""" + delivery + """
    void run(){
        current=presented=new Folder();
        profileSession=1;
        post("A");
        current=new Folder();
        queued.run();
        assert deliveries==0;
        presented=current;
        profileSession++;
        queued.run();
        assert deliveries==0;
        assert !acceptsSession("save",1) && !acceptsSession("launch",1);
        assert acceptsSession("ready",0) && acceptsSession("save",2);
        post("B");
        queued.run();
        assert deliveries==1;
        closed=true;
        queued.run();
        assert deliveries==1;
    }
    public static void main(String[] args){new Switch().run();}
}
"""
with TemporaryDirectory() as tmp:
    (Path(tmp)/'Switch.java').write_text(probe)
    run(['javac','Switch.java'], cwd=tmp, check=True)
    run(['java','-ea','Switch'], cwd=tmp, check=True)

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get('CHROME'))
    page = browser.new_page(offline=True, reduced_motion='reduce', viewport=dict(width=620,height=540))
    errors = []
    page.on('pageerror',lambda err:errors.append(str(err)))
    page.add_init_script("""window.calls=[];
      window.Thor={buzz(){},send(cmd,body,session){calls.push({cmd,p:JSON.parse(body),session})}};
      window.profile=n=>receive('profile',JSON.stringify({
        tourDone:true,boot:'Off',motion:false,music:false,signature:'Player'+n
      }),n);
      window.library=(id,n)=>receive('roms',JSON.stringify([{
        id, title:id+' title', uri:'fixture/'+id, system:'GBA'
      }]),n);
      window.homeText=()=>document.querySelector('#home').innerText;
      window.last=cmd=>calls.filter(c=>c.cmd===cmd).at(-1);""")
    page.goto((main/'assets/index.html').as_uri())
    assert page.evaluate("last('ready').session") == 0
    assert page.evaluate('profile(1)') is True
    page.evaluate("""()=>{
      receive('dual','true');
      receive('apps',JSON.stringify([{system:'Android',id:'app',uri:'app',title:'Device App'}]),1);
      library('First',1); act('folder',0); act('favorite'); act('open');
    }""")
    assert page.evaluate("last('save').p.favorites") == ['First']
    assert page.evaluate("last('save').session===1 && last('launch').session===1")
    # Do not wait for the replacement index. Include a late acknowledgement.
    assert page.evaluate('profile(2)') is True
    page.evaluate("""()=>{
      receive('departed',last('launch').p.token);
      calls.length=0;
      library('First',1);
      receive('playtime',JSON.stringify({id:'First',seconds:73}),1);
      act('folder',0); act('favorite');
    }""")
    assert 'No titles here yet' in page.evaluate('homeText()')
    assert page.evaluate("!last('save')&&!last('launch')&&!JSON.stringify(calls).includes('First')")
    page.evaluate("library('Second',2)")
    assert 'Second title' in page.evaluate('homeText()')
    assert page.evaluate('profile(2)') is True
    page.evaluate("act('folder',0);act('favorite')")
    assert page.evaluate("last('save').p.favorites") == ['Second']
    assert page.evaluate("last('save').session===2 && !('profileSession' in last('save').p)")
    page.evaluate("""()=>{
      act('open');
      window.currentLaunch=last('launch').p.token;
      calls.length=0;
      receive('launchFailed',JSON.stringify([currentLaunch,'Old launch']),1);
      receive('departed',currentLaunch,1);
      receive('playtime',JSON.stringify({id:'Second',seconds:73}),1);
    }""")
    assert page.evaluate("!last('save')")
    page.evaluate("""()=>{
      receive('departed',currentLaunch,2);
      receive('playtime',JSON.stringify({id:'Second',seconds:14}),2);
      receive('resume','',2);
    }""")
    assert page.evaluate("last('save').p.recent") == ['Second']
    assert page.evaluate("last('save').p.playtime") == {'Second':14}
    page.evaluate("act('android')")
    assert 'Device App' in page.evaluate('homeText()')
    # An untagged native replacement is never a known same-session refresh.
    assert page.evaluate('profile()') is True
    page.evaluate("act('folder',0)")
    assert 'No titles here yet' in page.evaluate('homeText()')
    assert not errors,errors
    browser.close()
print('PASS profile switch, stale writes and ROMs, app retention, delayed launch, same-session refresh')
