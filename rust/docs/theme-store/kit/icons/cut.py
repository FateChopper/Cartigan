"""Cuts Cartigan's icons out of paper: solid shapes with straight, scissored edges, as polygons in a square of 1000."""
from cells import *
from scipy import ndimage as N
from skimage import measure
from shapely.geometry import Polygon, MultiPolygon, box, LineString, Point
from shapely.ops import unary_union
from shapely import affinity
LINE={'BACK','PREV','NEXT','SEARCH','RECENT','DOWN','CHECK','FLIP','PLUS','SHUFFLE','REMOVE','UP','BROW','NOSE','GLASSES','MARKS','MINUS','WIFI','BLUETOOTH','CHART','EQUAL','QUICK','PLAYLIST','MUSIC','SUN','USER'}
FILLH={'QUICK','PLAYLIST','MUSIC','SUN','USER'}   # heads and knobs are full
def poly(mask,s):
    """Outlines of a mask as polygons in 1000 units."""
    m=np.pad(mask.astype(float),2); m=N.gaussian_filter(m,1.0); out=[]
    cs=measure.find_contours(m,0.5); ps=[]
    for c in cs:
        if len(c)<8: continue
        p=Polygon([(x-2+.5,y-2+.5) for y,x in c]).buffer(0)
        if p.area>25: ps.append(p)
    ps.sort(key=lambda p:-p.area); shape=Polygon()
    for p in ps: shape=shape.symmetric_difference(p)
    return affinity.scale(shape,1000/s,1000/s,origin=(0,0))
def solid(n,a):
    L=a>127; k=n.replace('LINE_','')
    s=a.shape[0]
    if n.startswith('POCKET') or n=='BRAND': return poly(L,s)
    out,_=N.label(~np.pad(L,1)); outside=(out==out[0,0])[1:-1,1:-1]; I=~outside&~L; S=L|I
    if k in LINE:
        m=S if k in FILLH else L
        return poly(m,s).buffer(16,join_style=2,mitre_limit=2)
    # Whatever floats inside is cut out, with what it holds.
    lab,c=N.label(L); C=np.zeros_like(L)
    border=N.binary_dilation(outside,iterations=2)
    for i in range(1,c+1):
        q=lab==i
        if not (q&border).any(): C|=N.binary_fill_holes(q)
    return poly(S,s).difference(poly(C,s).buffer(6)) if C.any() else poly(S,s)
def scissors(g,tol):
    """Straight cuts instead of curves, and sharp corners."""
    g=g.buffer(10,join_style=2,mitre_limit=1.6).buffer(-10,join_style=2,mitre_limit=1.6).simplify(tol)
    g=g.buffer(0); return MultiPolygon([p for p in (g.geoms if hasattr(g,'geoms') else [g]) if p.area>300])
from own import OWN
def every(tol=14):
    out={}
    for n,uv,a in cells():
        out[n]=(uv, OWN[n]() if n in OWN else scissors(solid(n,a),tol))
    return out
if __name__=='__main__':
    from PIL import ImageDraw
    c=every(); W=12; S=150; K=4
    im=Image.new('RGB',(W*S,(len(c)+W-1)//W*(S+14)),(250,243,228)); d=ImageDraw.Draw(im)
    for i,(n,(_,g)) in enumerate(c.items()):
        x,y=i%W*S,i//W*(S+14); m=Image.new('L',(S*K,S*K)); e=ImageDraw.Draw(m); f=(S-20)*K/1000
        for p in g.geoms:
            e.polygon([(10*K+u*f,4*K+v*f) for u,v in p.exterior.coords],fill=255)
        for p in g.geoms:
            for h in p.interiors: e.polygon([(10*K+u*f,4*K+v*f) for u,v in h.coords],fill=0)
        im.paste((43,42,51),(x,y),m.resize((S,S),Image.LANCZOS)); d.text((x+4,y+S-8),n.replace('LINE_','').replace('POCKET_','P_'),fill=(200,60,30))
    im.save('/tmp/cut.png')
