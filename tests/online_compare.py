"""Exercise real cover preview handlers with delayed network and dialog doubles."""
from pathlib import Path
import subprocess,tempfile
source=(Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home/Services.java').read_text()
methods=source[source.index('    private void preview(String id,'):source.index('    private void request(String message,')]
code="""
import java.util.*;
class Compare {
    interface Action {void click(Object d,int which);}
    static class ConsoleDialog {
        boolean cancel;
        void focusCancel(){cancel=true;}
        static class Builder extends ConsoleDialog {
            Builder(Object host){}
            Action accept,more; String title;
            Builder setTitle(String t){title=t;return this;}
            Builder setView(Object view){assert view!=null;return this;}
            Builder setPositiveButton(String label,Action action){accept=action;return this;}
            Builder setNegativeButton(String label,Action action){assert action==null;return this;}
            Builder setNeutralButton(String label,Action action){more=action;return this;}
        }
    }
    static class Bitmap{}
    Compare a=this,local=this,storage=this;
    Bitmap previous=new Bitmap(),fresh=new Bitmap();
    Object owner=new Object();
    int version,libraryVersion,generation,requests,saves;
    boolean comparing;
    String written;
    Runnable respond;
    ConsoleDialog.Builder dialog;
    Object profileIdentity(){return owner;}
    Bitmap art(String id){return previous;}
    Object compare(Bitmap current,Bitmap next){
        assert current==previous && next==fresh;
        comparing=current!=null;
        return this;
    }
    void show(ConsoleDialog.Builder b){dialog=b;}
    void saveArt(String id,byte[] data){assert data.length==1;saves++;written=id;}
    void status(String text){}
    Bitmap downloadImage(String url,int height){
        assert height==(url.equals("wide")?1920:1024);
        return fresh;
    }
    byte[] jpeg(Bitmap b){return new byte[]{1};}
    void request(String message, Job job){
        requests++;
        try{respond=job.execute();}catch(Exception failure){throw new AssertionError(failure);}
    }
""" + methods + """
    public static void main(String[] args){
        for(int stage=0;stage<3;stage++){
            for(int change=0;change<3;change++){
                Compare c=new Compare();
                c.preview("one",List.of("first","second"),0);
                if(stage!=0)c.respond.run();
                if(change==0)c.owner=new Object();
                if(change==1)c.libraryVersion++;
                if(change==2)c.generation++;
                if(stage==0){c.respond.run();assert c.dialog==null;}
                if(stage==1)c.dialog.accept.click(null,1);
                if(stage==2)c.dialog.more.click(null,2);
                assert c.saves==0 && c.requests==1;
            }
        }
        Compare c=new Compare();
        c.preview("one",List.of("first","second"),0);c.respond.run();
        assert c.dialog.cancel && c.comparing && c.saves==0;
        c.dialog.more.click(null,2);c.respond.run();
        assert c.dialog.title.equals("Cover 2 of 2") && c.dialog.cancel;
        c.dialog.accept.click(null,1);assert c.saves==1 && c.written.equals("one");
        c.previous=null;
        c.preview("wallpaper",List.of("wide"),0);c.respond.run();
        assert c.dialog.cancel && c.dialog.more==null && !c.comparing;
        c.dialog.accept.click(null,1);assert c.saves==2 && c.written.equals("wallpaper");
        c.owner=null;c.preview("ignored",List.of("one"),0);assert c.requests==3;
    }
}
"""
with tempfile.TemporaryDirectory() as temp:
    file=Path(temp)/'Compare.java'
    file.write_text(code)
    subprocess.run(['java','-ea',file],check=True)
print('PASS compare, advance, wallpaper, safe focus and nine stale manual artwork callbacks')
