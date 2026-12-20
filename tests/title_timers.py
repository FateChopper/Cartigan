from pathlib import Path
import tempfile, subprocess
hw=(Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home/Hardware.java').read_text()
assert 'gamePanel.start(gameTools,idleDim,nextLevel,nextDelay,nextBlack,notebook,black);' in hw
source='''class TimerCheck {
    int idleDelay=45,blackAfter=15,idleLevel=12;
''' + hw[hw.index('    private String nextFace'):hw.index('    private boolean useSpotlight()')] + '''
    public static void main(String[] a){
        TimerCheck h=new TimerCheck();
        for(int s:new int[]{5,15,30,45,60,90,120,180}){
            for(int m:new int[]{0,1,3,5,15}){
                h.stageCompanion("Cartridge",true,s,m,50,3);
                assert h.nextLevel==3;
                assert h.artTime(6000)==3000;
                assert h.nextDelay==s && h.nextBlack==m && h.nextStill;
                h.stageCompanion("",false,-1,-1,100,-1);
                assert h.nextLevel==12;
                assert h.artTime(6000)==6000;
                assert h.nextDelay==45 && h.nextBlack==15 && !h.nextStill;
            }
        }
        h.stageCompanion("Gallery",true,1,4,75,8);
        assert h.nextLevel==8;
        assert h.artTime(6000)==4500;
        for(int bad:new int[]{-1,0,1,120,9999}){
            h.stageCompanion("",false,-1,-1,bad,bad);
            assert h.nextLevel==12;
            assert h.artTime(6000)==6000;
        }
        assert h.nextDelay==45 && h.nextBlack==15;
    }
}'''
with tempfile.TemporaryDirectory() as temp:
    path=Path(temp)/'TimerCheck.java'
    path.write_text(source)
    subprocess.run(['java','-ea',str(path)],check=True)
print('PASS 40 per-title timing combinations, launch reset and invalid values')
