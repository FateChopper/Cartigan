from pathlib import Path
import os,subprocess,tempfile
from playwright.sync_api import sync_playwright,expect
main=Path(__file__).resolve().parents[1]/'app/src/main'
s=(main/'java/dev/thor/home/Storage.java').read_text()
assert s.count('publishInfo();')>=2
model="""class Report {
    boolean closed;
    Report activity=this,prefs=this;
    String path,info;
    Object romTree;
    static class Folder { String rootKey="current"; Object local; java.util.Set<String> blocked=new java.util.HashSet<>(); }
    Folder current=new Folder(), presented=current;
    boolean shelfOnly,revoked;
    int pickerCode,scans;
    Object writer=this;
    String active,previous;
    Runnable pendingWrite;
    void queue(Object w,String label,Runnable run){pendingWrite=run;}
    record Uri(String value){static Uri parse(String value){return new Uri(value);}}
    boolean hasReadGrant(Uri root){return !revoked;}
    void startScan(Uri root){assert root.value().equals(previous);scans++;}
    String getString(String key,String fallback){
        return switch(key){case "profile" -> path; case "current" -> active;
            case "current-previous" -> previous; default -> null;};
    }
    boolean ownsRequest(Folder f){return !closed&&f==current;}
    Runnable pending;
    void runOnUiThread(Runnable run){pending=run;}
    void emit(String type,String msg){
        assert !msg.contains("PRIVATE");
        if(type.equals("profileInfo"))info=msg;
        else assert type.equals("status");
    }
""" + s[s.index('    private void publishInfo()'):s.index('    private void pick(int code)')] + """
    void check(){
        current.local=this;publishInfo();pending.run();assert info.equals("local|0|0|0");
        path="private://do-not-show";current.blocked.add("index");
        publishInfo();pending.run();assert info.equals("fallback|0|1|0");
        current.local=null;current.blocked.add("profile");romTree=this;
        publishInfo();pending.run();assert info.equals("external|1|1|1");
        info=null;publishInfo();current=new Folder();pending.run();assert info==null;
    }
    void history(){
        active="PRIVATE-A";previous="PRIVATE-B";
        publishInfo();pending.run();assert info.equals("external|0|0|0|1");
        scanPrevious("1");pendingWrite.run();assert scans==1;
        scanPrevious("1");publishInfo();pendingWrite.run();pending.run();
        assert scans==1 && info.endsWith("|2");
        scanPrevious("2");revoked=true;pendingWrite.run();pending.run();
        assert scans==1 && info.equals("external|0|0|0");
        revoked=false;previous=active;publishInfo();pending.run();
        assert info.equals("external|0|0|0");
        previous="PRIVATE-B";shelfOnly=true;publishInfo();pending.run();
        assert info.equals("external|0|0|0");
        shelfOnly=false;current.blocked.add("index");publishInfo();pending.run();
        assert info.equals("external|0|1|0");
        current.blocked.clear();publishInfo();pending.run();
        scanPrevious("3");current=presented=new Folder();pendingWrite.run();assert scans==1;
        publishInfo();pending.run();
        scanPrevious("4");previous="PRIVATE-C";pendingWrite.run();pending.run();assert scans==1;
        pendingWrite=null;pickerCode=1;scanPrevious("5");assert pendingWrite==null;
    }
    public static void main(String[] args){new Report().check();new Report().history();}
}"""
with tempfile.TemporaryDirectory() as d:
    f=Path(d)/'Report.java'
    f.write_text(model)
    subprocess.run(['java','-ea',f],check=True)
with sync_playwright() as pw:
    b=pw.chromium.launch(executable_path=os.environ['CHROME'])
    p=b.new_page(offline=True,viewport={'width':540,'height':460})
    p.set_default_timeout(4200)
    errors=[]
    p.on('pageerror',lambda e:errors.append(str(e)))
    p.add_init_script("""window.switches=[];window.Thor={send(cmd,body,session){window.last=cmd;if(cmd==='previousRoms')switches.push([JSON.parse(body),session])},buzz(){}}""")
    p.goto((main/'assets/index.html').as_uri())
    p.evaluate("""()=>{receive('profile',JSON.stringify({tourDone:true,boot:'Off',music:false}),2);
      receive('profileInfo','external|0|0|1',2);receive('input','start');}""")
    sheet=p.locator('#sheet')
    def choose(label):
        sheet.locator('button').filter(has=sheet.page.get_by_text(label,exact=True)).first.focus()
        p.evaluate("receive('input','a')")
    sheet.locator('.settings-header nav').get_by_text('Games', exact=True).click()
    choose('Game library')
    choose('Profile storage')
    expect(sheet).to_contain_text('Selected folder')
    expect(sheet).to_contain_text('Rescan library')
    p.evaluate("receive('profileInfo','fallback|1|1|0',2)")
    expect(sheet).to_contain_text('Local fallback')
    expect(sheet).to_contain_text('Read-only')
    expect(sheet).not_to_contain_text('Rescan library')
    p.evaluate("receive('profileInfo','external|0|0|1',1)")
    p.evaluate("receive('profileInfo','private://test',2)")
    expect(sheet).to_contain_text('Local fallback')
    expect(sheet).not_to_contain_text('private://')
    choose('Choose ROM folder')
    assert p.evaluate('last')=='roms'
    p.evaluate("receive('profileInfo','local|0|1|1|7',2)")
    expect(sheet).not_to_contain_text('Previous ROM folder')
    p.evaluate("receive('profileInfo','local|0|0|1|8',2)")
    choose('Previous ROM folder')
    expect(sheet.locator('button.current')).to_have_text('Keep current folder')
    p.evaluate("receive('input','a')")
    expect(sheet.locator('h2')).to_have_text('Profile storage')
    choose('Previous ROM folder')
    stale=sheet.get_by_text('Scan previous folder',exact=True).element_handle()
    p.evaluate("receive('profileInfo','local|0|0|1|9',2)")
    stale.evaluate('item=>item.click()')
    assert p.evaluate('switches')==[]
    choose('Previous ROM folder')
    confirm=sheet.get_by_text('Scan previous folder',exact=True).element_handle()
    confirm.click()
    confirm.evaluate('item=>item.click()')
    assert p.evaluate('switches')==[[{'value':'9'},2]]
    assert not errors,errors
    for touch in (True,False):
        for w,h in ((540,460),(880,720)):
            page=b.new_page(offline=True,has_touch=touch,viewport={'width':w,'height':h})
            page.set_default_timeout(4000)
            page.on('pageerror',lambda e:errors.append(str(e)))
            page.add_init_script("window.Thor={send(){},buzz(){}}")
            page.goto((main/'assets/index.html').as_uri())
            page.evaluate("""()=>{receive('profile',JSON.stringify({tourDone:true,boot:'Off',music:false}),2);
              receive('profileInfo','external|0|0|1',2);receive('input','start');}""")
            panel=page.locator('#sheet')
            group=panel.locator('.settings-header nav').get_by_text('Games',exact=True)
            if touch:group.tap()
            else:group.click()
            for name in ['Game library','Profile storage']:
                target=panel.get_by_text(name,exact=True).first
                if touch:target.tap()
                else:target.click()
                expect(panel.locator('h2')).to_have_text(name)
            expect(panel).to_contain_text('Selected folder')
            page.evaluate("receive('input','b');receive('input','down')")
            expect(panel.locator('button.current')).to_contain_text('Browse ROM folders')
            page.close()
    assert not errors,errors
    b.close()
print('PASS active profile report, temporary fallback, restrictions, folder reconnect and stale report')

