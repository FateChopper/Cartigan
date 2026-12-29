import re,sys
from pathlib import Path
import numpy as np
from PIL import Image
R=str(Path(__file__).resolve().parents[4]/'cartigan-ui')+'/'
def cells():
    t=open(R+'src/skin_data.rs').read()
    items=re.findall(r'pub const (\w+): Skin = Skin \{\s*picture: Picture \{ page: (\d), uv: \[([^\]]+)\], mask: ([\d.]+) \},',t,re.S)
    page=np.array(Image.open(R+'skin/page0.png'))[...,3]
    for n,p,uv,m in items:
        if n.startswith(('POCKET','LINE')) or n=='BRAND':
            x,y,r,b=[int(float(v)) for v in uv.split(',')]
            yield n,(x,y,r,b),page[y:b,x:r]
