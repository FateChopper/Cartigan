"""Run the production APK handoff against an offline Android package-manager fixture."""
from pathlib import Path
import re
import subprocess
import tempfile
from xml.etree import ElementTree

root = Path(__file__).resolve().parents[1]
main = root / 'app/src/main'
manifest = main / 'AndroidManifest.xml'
if not manifest.exists():
    manifest = root / 'manifest-additions.xml'
xml = ElementTree.parse(manifest)
a = '{http://schemas.android.com/apk/res/android}'
provider, = [item for item in xml.findall('application/provider')
              if item.get(a + 'name') == 'dev.thor.home.UpdateInstaller']
assert provider.get(a + 'authorities') == 'dev.thor.cartiganpreview316.update'
assert provider.get(a + 'exported') == 'false'
assert provider.get(a + 'grantUriPermissions') == 'true'
assert any(p.get(a + 'name') == 'android.permission.REQUEST_INSTALL_PACKAGES'
           for p in xml.findall('uses-permission'))
assert any(q.get(a + 'mimeType') == 'application/vnd.android.package-archive'
           and q.get(a + 'scheme') == 'content' for q in xml.findall('queries/intent/data'))
source = (main / 'java/dev/thor/home/UpdateInstaller.java').read_text()
source = re.sub(r'(?m)^(?:package [\w.]+|import android\.[\w.]+);\s*', '', source)
source = source.replace('@Override ', '')

fixture = r"""
record Signature(int certificate){}
record SigningInfo(Signature[] getApkContentsSigners){}
class PackageInfo {
    String packageName,versionName;
    long code;
    SigningInfo signingInfo;
    PackageInfo(String name,long code,Signature... signers){
        packageName=name;this.code=code;signingInfo=new SigningInfo(signers);
    }
    long getLongVersionCode(){return code;}
}
class ActivityInfo {
    String packageName,name="Install";
    boolean exported;
    ActivityInfo(String pkg,boolean exported){this.packageName=pkg;this.exported=exported;}
}
class ResolveInfo {
    ActivityInfo activityInfo;
    ResolveInfo(String pkg,boolean exported){activityInfo=new ActivityInfo(pkg,exported);}
}
class PackageManager {
    static final int GET_SIGNING_CERTIFICATES=1,MATCH_DEFAULT_ONLY=2,MATCH_SYSTEM_ONLY=4,PERMISSION_GRANTED=0;
    static class NameNotFoundException extends Exception {}
    boolean allowed,available;
    PackageInfo current,next;
    boolean canRequestPackageInstalls(){return allowed;}
    PackageInfo getPackageInfo(String name,int flags) throws NameNotFoundException {
        assert name.equals(current.packageName) && flags==GET_SIGNING_CERTIFICATES;
        return current;
    }
    PackageInfo getPackageArchiveInfo(String path,int flags){
        assert flags==GET_SIGNING_CERTIFICATES && new File(path).isFile();
        return next;
    }
    int checkPermission(String permission,String name){
        assert permission.equals("android.permission.INSTALL_PACKAGES");
        return name.equals("android.installer") ? 0 : -1;
    }
    java.util.List<ResolveInfo> queryIntentActivities(Intent intent,int flags){
        assert flags==(MATCH_SYSTEM_ONLY|MATCH_DEFAULT_ONLY);
        return java.util.List.of(new ResolveInfo("another.app",true),new ResolveInfo("android.installer",available));
    }
}
class Context {
    PackageManager pm = new PackageManager();
    Uri revoked;
    boolean expiredGrant;
    File getCacheDir(){return new File("cache");}
    String getPackageName(){return "dev.thor.cartiganpreview316";}
    PackageManager getPackageManager(){return pm;}
    void revokeUriPermission(Uri uri,int flags){
        assert flags==1;
        revoked=uri;
        if(expiredGrant)throw new SecurityException("confidential");
    }
}
class Activity extends Context {
    Intent last;
    int request;
    void startActivityForResult(Intent i,int code){last=i;request=code;}
}
record Uri(String value) {
    static class Builder {
        String value;
        Builder scheme(String s){value=s+"://";return this;}
        Builder authority(String a){value+=a;return this;}
        Builder appendPath(String p){value+="/"+p;return this;}
        Uri build(){return new Uri(value);}
    }
    static Uri fromParts(String scheme,String pkg,String frag){return new Uri(scheme+":"+pkg);}
}
class Intent {
    static final int FLAG_GRANT_READ_URI_PERMISSION=1;
    static final String ACTION_VIEW="view",EXTRA_RETURN_RESULT="result";
    String action,type,destination;
    Uri uri;
    int flags;
    Intent(String action){this.action=action;}
    Intent(String action,Uri uri){this(action);this.uri=uri;}
    Intent setDataAndType(Uri uri,String mime){this.uri=uri;type=mime;return this;}
    Intent addFlags(int f){flags|=f;return this;}
    Intent putExtra(String key,boolean value){assert key.equals(EXTRA_RETURN_RESULT) && value;return this;}
    Intent setClassName(String pkg,String cls){destination=pkg;return this;}
}
class Settings {static final String ACTION_MANAGE_UNKNOWN_APP_SOURCES="allow";}
class OpenableColumns {static final String DISPLAY_NAME="name",SIZE="size";}
class Cursor {}
class MatrixCursor extends Cursor {
    static class RowBuilder {void add(Object value){}}
    MatrixCursor(String[] columns,int count){}
    RowBuilder newRow(){return new RowBuilder();}
}
class ContentProvider { Context getContext(){return Check.a;} }
class ContentValues {}
class ParcelFileDescriptor {
    static ParcelFileDescriptor dup(java.io.FileDescriptor fd) throws IOException {
        FileInputStream copy=new FileInputStream(fd);
        assert copy.read()=='A' : "APK must be handed over at byte zero";
        return new ParcelFileDescriptor();
    }
}
class Check {
    static Activity a=new Activity();
    interface Attempt {void run() throws IOException;}
    static int failures;
    static void blocked(Attempt action) throws IOException {
        try {action.run();} catch(IOException expected){failures++;return;}
        throw new AssertionError("Unexpected installer access");
    }
    static void rejected(Attempt action,String reason) throws IOException {
        try {action.run();} catch(UpdateInstaller.Rejected expected){
            assert expected.getMessage().contains(reason) && !expected.getMessage().contains("confidential");
            failures++;
            return;
        }
        throw new AssertionError("Unverified package accepted");
    }
    static void retry(File f,Signature key) throws Exception {
        PackageManager pm=a.pm;
        String pkg=a.getPackageName();
        pm.current=new PackageInfo(pkg,373,key);
        pm.next=new PackageInfo(pkg,376,key);
        Attempt verify=()->UpdateInstaller.verify(a,f,355,"0.0.4-alpha");
        assert !UpdateInstaller.renew(a,355);
        java.nio.file.Files.writeString(f.toPath(),"APK");
        for(String bad:new String[]{null,"0.0.5-alpha","confidential"}){
            pm.next.versionName=bad;
            rejected(verify,"version");
            assert !UpdateInstaller.reusable(a,355);
        }
        pm.next.versionName="0.0.4-alpha";
        pm.next.packageName="confidential";
        rejected(verify,"edition");
        pm.next.packageName=pkg;
        pm.next.signingInfo=new SigningInfo(new Signature[]{new Signature(2)});
        rejected(verify,"different key");
        pm.next.signingInfo=null;
        rejected(verify,"certificate");
        pm.next.signingInfo=new SigningInfo(new Signature[]{key});
        verify.run();
        assert UpdateInstaller.reusable(a,355) && !UpdateInstaller.reusable(a,356);
        UpdateInstaller provider=new UpdateInstaller();
        UpdateInstaller.install(a,355);
        Uri old=a.last.uri;
        assert UpdateInstaller.renew(a,355) && old.equals(a.revoked) && f.isFile();
        assert provider.query(old,null,null,null,null)==null;
        blocked(()->provider.openFile(old,"r"));
        UpdateInstaller.install(a,355);
        Uri fresh=a.last.uri;
        assert !old.equals(fresh) && provider.openFile(fresh,"r")!=null;

        // A cache replacement of equal length must not become trusted on retry.
        java.nio.file.Files.writeString(f.toPath(),"BAD");
        a.expiredGrant=true;
        assert UpdateInstaller.renew(a,355) && fresh.equals(a.revoked);
        a.expiredGrant=false;
        UpdateInstaller.install(a,355);
        Uri swapped=a.last.uri;
        blocked(()->provider.openFile(swapped,"r"));
        assert f.delete();
        assert !UpdateInstaller.reusable(a,355) && !UpdateInstaller.renew(a,355);
        assert swapped.equals(a.revoked) && provider.getType(swapped)==null;
        java.nio.file.Files.writeString(f.toPath(),"APK");
        blocked(()->UpdateInstaller.install(a,355));
        verify.run();
        java.nio.file.Files.writeString(f.toPath(),"short");
        assert !UpdateInstaller.renew(a,355) && !UpdateInstaller.reusable(a,355);
        UpdateInstaller.clear(a);
    }
    public static void main(String[] args) throws Exception {
        assert a.getCacheDir().mkdir();
        File f=UpdateInstaller.file(a);
        File other=new File("not-private.apk");
        java.nio.file.Files.writeString(other.toPath(),"APK");
        var pm=a.pm;
        var key=new Signature(1);
        var wrong=new Signature(2);
        String pkg=a.getPackageName();
        pm.current=new PackageInfo(pkg,365,key);
        pm.next=new PackageInfo(pkg,370,key);
        blocked(()->UpdateInstaller.verify(a,other,349));
        blocked(()->UpdateInstaller.verify(a,f,349));
        java.nio.file.Files.createSymbolicLink(f.toPath(),other.toPath().toAbsolutePath());
        blocked(()->UpdateInstaller.verify(a,f,349));
        java.nio.file.Files.delete(f.toPath());
        java.nio.file.Files.writeString(f.toPath(),"APK");
        blocked(()->UpdateInstaller.install(a,349));
        for(PackageInfo invalid:new PackageInfo[]{null,new PackageInfo("another.package",370,key),
                new PackageInfo(pkg,371,key),new PackageInfo(pkg,370,wrong),
                new PackageInfo(pkg,370,key,wrong),new PackageInfo(pkg,370)}) {
            pm.next=invalid;
            blocked(()->UpdateInstaller.verify(a,f,349));
        }
        for(int version:new int[]{343,344}){
            pm.next=new PackageInfo(pkg,version+21,key);
            blocked(()->UpdateInstaller.verify(a,f,version));
        }
        pm.next=new PackageInfo(pkg,370,key);
        UpdateInstaller.verify(a,f,349);
        blocked(()->UpdateInstaller.install(a,349));
        assert a.last==null;
        UpdateInstaller.permission(a);
        assert a.request==UpdateInstaller.PERMISSION_REQUEST && a.last.uri.value().equals("package:"+pkg);
        pm.allowed=true;
        blocked(()->UpdateInstaller.install(a,349));
        pm.available=true;
        blocked(()->UpdateInstaller.install(a,350));
        UpdateInstaller.install(a,349);
        assert a.request==UpdateInstaller.INSTALL_REQUEST && a.last.destination.equals("android.installer");
        assert a.last.flags==Intent.FLAG_GRANT_READ_URI_PERMISSION;
        Uri uri=a.last.uri;
        assert uri.value().startsWith("content://"+pkg+".update/");
        UpdateInstaller provider=new UpdateInstaller();
        assert provider.getType(uri).equals("application/vnd.android.package-archive");
        assert provider.query(uri,null,null,null,null)!=null;
        assert provider.openFile(uri,"r")!=null;
        blocked(()->provider.openFile(new Uri(uri.value()+"/other"),"r"));
        blocked(()->provider.openFile(uri,"rw"));
        java.nio.file.Files.writeString(f.toPath(),"BAD");
        blocked(()->provider.openFile(uri,"r"));
        UpdateInstaller.clear(a);
        assert !f.exists() && provider.getType(uri)==null;
        java.nio.file.Files.writeString(f.toPath(),"APK");
        UpdateInstaller.verify(a,f,349);
        blocked(()->provider.openFile(uri,"r"));
        UpdateInstaller.clear(a);
        retry(f,key);
        System.out.println("PASS installer manifest, identity, version, consent, retry, grant rotation, cleanup and "+failures+" blocked cases");
    }
}
"""
with tempfile.TemporaryDirectory() as temp:
    (Path(temp) / 'UpdateInstaller.java').write_text(source + fixture)
    subprocess.run(['javac', '--release', '17', 'UpdateInstaller.java'], cwd=temp, check=True)
    subprocess.run(['java', '-ea', 'Check'], cwd=temp, check=True)
