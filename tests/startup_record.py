"""Run the production guard with a persistent in-memory store across app updates."""
from pathlib import Path
import subprocess, tempfile

src=Path('app/src/main/java/dev/thor/home/StartupRecord.java').resolve()
code="""
package android.content;
public class SharedPreferences {
 public boolean opening, lightweight, writable=true;
 public int committed,applied;
 public long version=-1;
 public boolean getBoolean(String key,boolean def){
    if(key.equals("nativeHome")){assert !def;return lightweight;}
    assert key.equals("opening")&&!def;return opening;
 }
 public long getLong(String key,long def){assert key.equals("openingBuild")&&def==-1;return version;}
 public Editor edit(){return new Editor();}
 public class Editor {
    boolean next=opening,mode=lightweight;
    long build=version;
    public Editor putBoolean(String key,boolean value){
        if(key.equals("nativeHome"))mode=value;
        else{assert key.equals("opening")&&value;next=value;}
        return this;
    }
    public Editor putLong(String key,long value){assert key.equals("openingBuild");build=value;return this;}
    public Editor remove(String key){
        if(key.equals("opening"))next=false;
        else{assert key.equals("openingBuild");build=-1;}
        return this;
    }
    private void save(){opening=next;version=build;lightweight=mode;}
    public boolean commit(){committed++;if(writable)save();return writable;}
    public void apply(){applied++;save();}
 }
}
"""
test="""
package dev.thor.home;
import android.content.SharedPreferences;
class Check {
 static void transitions() {
    SharedPreferences store=new SharedPreferences();
    store.opening=true; // A release with no version marker stopped during startup.
    StartupRecord unknown=new StartupRecord(store,0);
    assert !unknown.prepare(false) && store.committed==0;
    StartupRecord current=new StartupRecord(store,121);
    assert !current.needsRetry() && unknown.needsRetry() && store.committed==0;
    assert current.prepare(false) && store.version==121 && store.committed==1;
    assert current.nextStart(false).contains("Retry Cartigan");
    assert current.nextStart(true).endsWith("Native Home");
    assert store.committed==1 && store.version==121;
    assert !new StartupRecord(store,121).prepare(false);
    assert !new StartupRecord(store,120).prepare(false);
    assert !unknown.prepare(false) && store.version==121;
    StartupRecord update=new StartupRecord(store,122);
    assert update.nextStart(false).endsWith("Full library") && store.version==121;
    assert update.prepare(false) && store.version==122;
    assert !update.prepare(false);
    assert update.prepare(true);
    update.failed();
    assert !update.prepare(false);
    update.drawn();
    assert !store.opening && store.version==-1;
    assert unknown.prepare(false) && store.version==0;
    assert !unknown.prepare(false) && !current.prepare(false);
    assert current.prepare(true) && store.version==121;
    current.drawn();
    assert current.prepare(false);
    current.drawn();
    current.failed(); // Renderer exits after a successful first frame.
    assert !current.prepare(false) && update.prepare(false);
    assert new StartupRecord(store,1L<<34).prepare(false);
    assert !new StartupRecord(store,1L<<34).prepare(false);
 }
 public static void main(String[] args){
  transitions();
  SharedPreferences preferences=new SharedPreferences();
  StartupRecord initial=new StartupRecord(preferences,121);
  assert !initial.nativeHome() && initial.prepare(false);
  initial.failed();
  initial.nativeHome(true);
  StartupRecord restored=new StartupRecord(preferences,121);
  assert restored.nativeHome() && preferences.opening && !restored.prepare(false);
  assert restored.prepare(true);
  restored.drawn();
  StartupRecord upgrade=new StartupRecord(preferences,122);
  assert upgrade.nativeHome() && !preferences.opening;
  upgrade.nativeHome(false);
  assert !upgrade.nativeHome() && upgrade.prepare(false);
  System.out.println("PASS opt-in Native Home, preserved crash marker, one-time retry and reversible preference across upgrades");
  for(int i=0;i<65536;i++){
    SharedPreferences store=new SharedPreferences();
    boolean armed=false;
    int commits=0,applies=0;
    for(int j=i,n=0;n<8;n++,j>>=2){
      StartupRecord r=new StartupRecord(store,121);
      assert r.needsRetry()==armed;
      assert r.nextStart(false).contains("Retry Cartigan")==armed;
      switch(j&3){
        case 0 -> {assert r.prepare(false)==!armed;if(!armed)commits++;armed=true;}
        case 1 -> {assert r.prepare(true);armed=true;commits++;}
        case 2 -> {r.drawn();armed=false;applies++;}
        case 3 -> {r.failed();armed=true;applies++;}
      }
      assert armed==store.opening&&commits==store.committed&&applies==store.applied;
      assert store.version==(armed?121:-1);
    }
  }
  SharedPreferences store=new SharedPreferences();store.writable=false;
  assert new StartupRecord(store,121).prepare(false);
  System.out.println("PASS startup marker 65536 sequences, legacy migration, upgrades, downgrades, unknown version, failed commit and explicit retry");
 }
}
"""
with tempfile.TemporaryDirectory() as d:
 p=Path(d)
 (p/'SharedPreferences.java').write_text(code)
 (p/'Check.java').write_text(test)
 subprocess.run(['javac','--release','17','-d',p,src,p/'SharedPreferences.java',p/'Check.java'],check=True)
 subprocess.run(['java','-ea','-cp',p,'dev.thor.home.Check'],check=True)
