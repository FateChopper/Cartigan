"""Exercise the production catalogue and title keys against synthetic API rows."""
from pathlib import Path
import subprocess, tempfile

src=Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home'
def source(file):
    return '\n'.join(line for line in (src/file).read_text().splitlines()
                     if not line.startswith(('package ','import org.json.')))
java=source('RaCatalogue.java')+'\n'+source('ScrapeNames.java')+"""
class JSONArray extends java.util.ArrayList<Object> {
    JSONArray(Object... entries){super(java.util.Arrays.asList(entries));}
    int length(){return size();}
    JSONObject optJSONObject(int n){return get(n) instanceof JSONObject o ? o : null;}
    String optString(int n,String d){return get(n) instanceof String s?s:d;}
}
class JSONObject extends HashMap<String,Object> {
    Object opt(String k){return get(k);}
    int optInt(String k,int d){return get(k) instanceof Number n?n.intValue():d;}
    long optLong(String k,long d){return get(k) instanceof Number n?n.longValue():d;}
    String optString(String k,String d){return get(k) instanceof String s?s:d;}
    JSONArray optJSONArray(String k){return get(k) instanceof JSONArray a?a:null;}
}
class Check {
    static JSONObject row(int system,int id,String title,String image,String... values) {
        JSONObject o=new JSONObject();
        o.put("ConsoleID",system);
        o.put("ID",id);
        o.put("Title",title);
        o.put("ImageIcon",image);
        o.put("Hashes",new JSONArray((Object[])values));
        return o;
    }
    public static void main(String[] args) {
        assert RaCatalogue.console("GBA")==5 && RaCatalogue.console("GB")==4;
        assert RaCatalogue.console("GBC")==6 && RaCatalogue.console("NES")==7;
        assert RaCatalogue.console("PS1")==12 && RaCatalogue.console("NDS")==18;
        assert RaCatalogue.console("Switch")==0 && RaCatalogue.console(null)==0;
        String a="A".repeat(32), b="b".repeat(32), c="c".repeat(32), d="d".repeat(32);
        JSONArray list=new JSONArray(row(4,1,"Rolling Sky","/Images/000123.png",a),
            row(5,2,"Rolling Sky","/Images/000027.png",a),
            row(4,3,"Paper Boat","/Images/000000.png",b,c),
            row(4,4,"Paper Boat (USA)","/Images/010100.png",c,d),
            row(4,3,"Paper Boat","/Images/000000.png",c),
            row(4,5,"Rolling Sky 2","https://other.invalid/image"),
            row(4,6,"Rolling Sky [Subset - Extra]","/Images/012.png",a),
            row(4,7,"Cafe","/Images/2.png?x=1","invalid"),
            row(4,-2,"Rolling Sky","",a),null);
        RaCatalogue map=RaCatalogue.parse(4,list);
        assert !map.isEmpty() && RaCatalogue.parse(6,list).isEmpty();
        assert RaCatalogue.parse(4,null).isEmpty() && RaCatalogue.parse(0,list).isEmpty();
        RaCatalogue.Hit hit=map.resolve(a.toLowerCase(Locale.ROOT),"Paper Boat");
        assert hit.id==1 && hit.byHash && hit.icon.equals("/Images/000123.png");
        assert RaCatalogue.parse(5,list).resolve(a,null).id==2;
        assert map.resolve(b,"Rolling Sky").id==3 && map.resolve(b,"").icon.isEmpty();
        assert map.resolve(c,"Rolling Sky")==null && map.resolve(d,null).id==4;
        assert map.resolve(null,"Paper Boat")==null;
        hit=map.resolve(null,"rolling_sky (USA)");
        assert hit.id==1 && !hit.byHash && hit.title.equals("Rolling Sky");
        assert map.resolve(null,"Rolling Sky 2").icon.isEmpty();
        assert map.resolve("", "Rolling Sky 3")==null && map.resolve("invalid","Café").icon.isEmpty();
        assert map.resolve("invalid","Missing")==null;
        JSONArray bulk=new JSONArray();
        for(int i=1;i<=20000;i++)bulk.add(row(4,i,"Game "+i,"/Images/000007.png"));
        RaCatalogue catalog=RaCatalogue.parse(4,bulk);
        for(int i=1;i<=20000;i++)assert catalog.resolve(null,"Game "+i+" (USA)").id==i;
        System.out.println("PASS console separation, exact hash priority, ambiguous rows, icon safety and 20,000 local lookups");
    }
}
"""
with tempfile.TemporaryDirectory() as tmp:
    f=Path(tmp)/'Check.java'
    f.write_text(java)
    subprocess.run(['javac','--release','17',str(f)],check=True)
    subprocess.run(['java','-ea','-cp',tmp,'Check'],check=True)
