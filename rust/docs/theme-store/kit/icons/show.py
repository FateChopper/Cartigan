from cells import *
from PIL import ImageDraw
c=list(cells()); W=12; S=150
im=Image.new('RGB',(W*S,(len(c)+W-1)//W*(S+14)),(250,243,228)); d=ImageDraw.Draw(im)
for i,(n,_,a) in enumerate(c):
    x,y=i%W*S,i//W*(S+14); g=Image.fromarray(a).resize((S-20,S-20)); im.paste((43,42,51),(x+10,y+4),g); d.text((x+4,y+S-8),n.replace('LINE_','').replace('POCKET_','P_'),fill=(200,60,30))
im.save('/tmp/cells.png'); print(len(c))
