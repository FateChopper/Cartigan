"""Direct collection picker counts are computed from the same titles as the result list."""
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess
src=Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home'
s=(src/'RescueLibrary.java').read_text()
assert 'section = key("", "Choose collection", this::collections)' in s
assert 'if (question == d && version == revision) selectTab(which);' in s
def part(a,b):
    i=s.index(a)
    return s[i:s.index(b,i)]
java="""import java.util.*;
class Test {
    final List<String> tabs=List.of("All games","Recent","Favorites","3DS","GBA","Switch");
    record Game(String system,String terms,int recent,boolean favorite,String id){}
    List<Game> shown=List.of();
    final List<Game> games=new ArrayList<>();
    int tab;
""" + part('    private String[] collectionLabels','    private void collections()') + part('    private final Map<Integer,String> places','    private void filter()') + part('    private List<Game> matching(', '    private void updateStatus') + """
    void run(){
        for(int i=0;i<20000;i++){
            String system=tabs.get(3+i%3);
            games.add(new Game(system,PocketQuery.fold(system+" Tést Game "+i),i%2==0?1:-1,i%5==0,"item"+i));
        }
        tab=0;
        assert restoreTarget("",-1)==null;
        shown=games;
        tab=1;
        assert restoreTarget("",9401)==null;
        shown=matching("");
        tab=0;
        assert "item9401".equals(restoreTarget("",304));
        shown=games;
        assert positionFor("item9401")==9401 && positionFor("gone")==0;
        assert restoreTarget("Tést",143)==null;
        tab=1;
        assert restoreTarget("TEST",17)==null;
        tab=0;
        assert "item17".equals(restoreTarget("test",-1));
        assert restoreTarget("new search",2)==null;
        shown=List.of();
        assert "item143".equals(restoreTarget("",0));
        tab=1;
        assert "item608".equals(restoreTarget("",-1));
        // Exercise the user's paste path, including a distinct last word.
        tab=0;
        String pasted="TÉST test  ".repeat(5000);
        assert scanMatches(pasted,null)==games.size();
        assert scanMatches(pasted+" Switch",null)==matching("Switch").size();
        assert scanMatches(pasted+" unknown",null)==0;
        StringBuilder many=new StringBuilder();
        for(int i=0;i<10000;i++)many.append(i).append(" ");
        assert scanMatches(many.toString(),null)==0;
        assert new PocketQuery("a b ab").matches("ab");
        for(String q:new String[]{"", "GaMe", "TEST 3ds", "123", "Switch Test 5","no match"}){
            for(tab=0;tab<tabs.size();tab++){
                assert scanMatches(q,null)==matching(q).size();
                String[] labels=collectionLabels(q);
                assert labels.length==tabs.size();
                assert labels[tab].equals("✓  "+tabs.get(tab)+"    ·    "+matching(q).size());
                for(int i=0;i<tabs.size();i++) assert labels[i].startsWith("✓")== (i==tab);
            }
        }
    }
    public static void main(String[] args){new Test().run();}
}
""" + (src/'PocketQuery.java').read_text().split('package dev.thor.home;')[1]
with TemporaryDirectory() as tmp:
    check=Path(tmp)/'Test.java'
    check.write_text(java)
    subprocess.run(['java','-ea',check],check=True)
print('PASS 10,000 repeated and distinct terms, count-only parity and 36 collection queries over 20,000 games with favorites, history and system counts')
