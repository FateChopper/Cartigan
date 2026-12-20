"""Make both standalone R356 previews. No Android SDK needed."""
from pathlib import Path
import shutil,subprocess,sys,tempfile
root=Path(__file__).resolve().parents[1]
out=Path(sys.argv[1]).resolve() if len(sys.argv)>1 else root/'build'/'web'
out.mkdir(exist_ok=True,parents=True)
with tempfile.TemporaryDirectory() as scratch:
    for tool in ['bundle.py','dual.py']:
        command=[sys.executable,root/'tools'/tool,scratch]
        if tool=='bundle.py':
            command.append('--html-only')
        subprocess.run(command,check=True)
    for variant in ['Preview','Dual']:
        file=Path(scratch)/('Cartigan-R8-'+variant+'.html')
        shutil.copyfile(file,out/('Cartigan-R356-'+variant+'.html'))
