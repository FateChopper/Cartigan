"""font.py <out.ttf>: the icons as a font, U+E000 and on, in the order of `cells`."""
import sys
from cut import every
from shapely.geometry.polygon import orient
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen
c=every(); names=list(c); fb=FontBuilder(1000,isTTF=True); order=['.notdef']+names
fb.setupGlyphOrder(order); fb.setupCharacterMap({0xE000+i:n for i,n in enumerate(names)})
gl={'.notdef':TTGlyphPen(None).glyph()}
for n in names:
    pen=TTGlyphPen(None)
    for p in c[n][1].geoms:
        p=orient(p,1.0)  # counterclockwise with y down is clockwise with y up
        for ring in [p.exterior,*p.interiors]:
            pts=[(round(x),round(1000-y)) for x,y in ring.coords[:-1]]
            pen.moveTo(pts[0]); [pen.lineTo(q) for q in pts[1:]]; pen.closePath()
    gl[n]=pen.glyph()
fb.setupGlyf(gl); fb.setupHorizontalMetrics({n:(1000,0) for n in order}); fb.setupHorizontalHeader(ascent=1000,descent=0)
fb.setupNameTable({'familyName':'Cartigan Papercraft Icons','styleName':'Regular'}); fb.setupOS2(sTypoAscender=1000,sTypoDescender=0,usWinAscent=1000,usWinDescent=0); fb.setupPost(keepGlyphNames=False)
for n,m in fb.font['hmtx'].metrics.items(): fb.font['hmtx'].metrics[n]=(1000, getattr(fb.font['glyf'][n],'xMin',0) or 0)
fb.save(sys.argv[1]); print(len(names)); open('order.txt','w').write('\n'.join(names))
