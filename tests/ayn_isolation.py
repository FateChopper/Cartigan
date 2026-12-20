"""Run the actual AYN service and activity paths against out-of-order hardware events."""
from pathlib import Path
import runpy
import subprocess
import tempfile

# Reuse the service test's fake Android environment, including the live
# MainActivity methods it embeds. Running it also checks the ordinary path.
fixture = runpy.run_path(str(Path(__file__).with_name('ayn_service.py')))
java = fixture['java']
checks = fixture['stubs'] + """
class DelayedAyn {
    static void send(AynKeyService service, long time, int action, int repeats) {
        SystemClock.down=time;
        assert service.onKeyEvent(new KeyEvent(194, VerifyService.GPIO, action, repeats, false));
    }

    public static void main(String[] args) {
        var service=new AynKeyService();
        var launcher=new MainActivity();
        service.onServiceConnected();
        AynKeyService.attach(launcher);

        // No delayed event from a previous owner may complete a key probe.
        SystemClock.now=2000;
        launcher.testResult="pending";
        send(service,1500,0,0);
        send(service,1500,1,0);
        assert "pending".equals(launcher.testResult) : "old press captured after return";
        launcher.testResult=null;
        send(service,1200,0,0);
        send(service,1200,1,0);
        send(service,2001,0,0);
        send(service,2001,1,0);
        assert launcher.opens==0 : "stale or future press opened AYN";

        send(service,2000,0,0);
        send(service,2000,0,1);
        assert launcher.opens==1;
        // The first UP is lost. A genuinely new press still works.
        SystemClock.now=2080;
        send(service,2080,0,0);
        assert launcher.opens==2 : "lost release swallowed the next tap";
        // A stale UP must not reset the second press. No duplicate opens.
        send(service,2000,1,0);
        send(service,2080,0,0);
        send(service,2080,0,2);
        send(service,2080,1,0);
        assert launcher.opens==2 : "late release rearmed a held key";

        // While the game owns the screen, both edges are consumed quietly.
        AynKeyService.detach(launcher);
        SystemClock.now=2160;
        send(service,2160,0,0);
        send(service,2160,1,0);
        assert launcher.opens==2;
        service.onDestroy();
    }
}
"""
with tempfile.TemporaryDirectory() as tmp:
    host = Path(tmp) / 'AynKeyService.java'
    source = (java / 'AynKeyService.java').read_text()
    host.write_text('\n'.join(line for line in source.splitlines() if not line.startswith('import android.')))
    test = Path(tmp) / 'DelayedAyn.java'
    test.write_text(checks)
    subprocess.run(['javac', '--release', '17', '-d', tmp, host, java / 'AynSignal.java', test], check=True)
    subprocess.run(['java', '-ea', '-cp', tmp, 'dev.thor.home.DelayedAyn'], check=True)
print('PASS AYN stale presses, missed release recovery, held-key isolation and gameplay')
