"""Papercraft's letters: Commissioner with its flares, as three fixed weights.
make.py <Commissioner variable ttf> <Plain.ttf of Cartigan> <out dir>"""
import sys, warnings
from fontTools.ttLib import TTFont, newTable
from fontTools.ttLib.tables._k_e_r_n import KernTable_format_0
from fontTools.varLib.instancer import instantiateVariableFont
from fontTools import subset
warnings.filterwarnings('ignore')
src, plain, out = sys.argv[1:]
wanted = set(TTFont(plain).getBestCmap()) | set(range(0x20, 0x250)) | set(range(0x370, 0x530)) | set(range(0x2010, 0x2040)) | {0x20ac, 0x2122, 0xd7, 0xb7}
def pairs(f, chars):
    """What the kern feature does to two plain letters, because Cartigan reads only the old table."""
    gpos = f['GPOS'].table; found = {}
    marks = {i for r in gpos.FeatureList.FeatureRecord if r.FeatureTag == 'kern' for i in r.Feature.LookupListIndex}
    for i in sorted(marks):
        for st in gpos.LookupList.Lookup[i].SubTable:
            if st.LookupType == 9: st = st.ExtSubTable
            if st.LookupType != 2: continue
            cover = set(st.Coverage.glyphs) & chars
            if st.Format == 1:
                for g, ps in zip(st.Coverage.glyphs, st.PairSet):
                    if g not in chars: continue
                    for r in ps.PairValueRecord:
                        v = r.Value1.XAdvance if r.Value1 and hasattr(r.Value1, 'XAdvance') else 0
                        if r.SecondGlyph in chars: found.setdefault((g, r.SecondGlyph), v)
            else:
                for g in cover:
                    row = st.Class1Record[st.ClassDef1.classDefs.get(g, 0)].Class2Record
                    for h in chars:
                        v = row[st.ClassDef2.classDefs.get(h, 0)].Value1
                        v = getattr(v, 'XAdvance', 0) if v else 0
                        if v: found.setdefault((g, h), v)
    return {k: v for k, v in found.items() if abs(v) >= 12}
for name, weight in [('Quiet', 560), ('Plain', 700), ('Title', 860)]:
    f = TTFont(src); instantiateVariableFont(f, dict(FLAR=100, VOLM=100, slnt=0, wght=weight), inplace=True)
    cmap = f.getBestCmap(); plainest = {cmap[c] for c in list(range(0x20, 0x7f)) + list(range(0x391, 0x3ca)) if c in cmap}
    kern = pairs(f, plainest)
    o = subset.Options(); o.layout_features = []; o.hinting = False; o.name_IDs = [0, 1, 2, 4, 6, 13, 14]; o.drop_tables += ['GPOS', 'GSUB', 'GDEF', 'STAT', 'MVAR', 'DSIG']; o.glyph_names = False; o.notdef_outline = True
    order = f.getGlyphOrder(); s = subset.Subsetter(o); s.populate(unicodes=wanted); 
    new = {}
    s.subset(f)
    t = KernTable_format_0(True); t.coverage = 1; t.version = 0; t.tupleIndex = None; t.kernTable = {k: v for k, v in kern.items() if k[0] in f.getReverseGlyphMap() and k[1] in f.getReverseGlyphMap()}
    k = newTable('kern'); k.version = 0; k.kernTables = [t]; f['kern'] = k
    for r in f['name'].names:
        if r.nameID in (1, 4, 6): r.string = 'Cartigan Papercraft ' + name if r.nameID != 6 else 'CartiganPapercraft-' + name
    f.save(f'{out}/{name}.ttf'); print(name, len(f.getBestCmap()), len(t.kernTable))
