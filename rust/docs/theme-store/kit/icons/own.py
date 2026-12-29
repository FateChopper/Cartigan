"""Icons that are drawn by hand, in a square of 1000. Straight cuts, never quite even."""
import math
from shapely.geometry import Polygon as P, MultiPolygon, LineString, box
from shapely.ops import unary_union as U
from shapely import affinity as A
def ngon(x,y,r,n=12,a=.13,ry=None): return P([(x+r*math.cos(a+2*math.pi*i/n), y+(ry or r)*math.sin(a+2*math.pi*i/n)) for i in range(n)])
def line(*pts,w=90,cap=2): return LineString(pts).buffer(w/2,cap_style=cap,join_style=2,mitre_limit=2)
def out(g): g=g.buffer(0); return MultiPolygon([p for p in (g.geoms if hasattr(g,'geoms') else [g]) if p.area>300])
def user(): return out(U([ngon(500,300,185,11), P([(130,900),(160,700),(290,575),(420,630),(580,634),(714,572),(842,704),(872,896)])]))
def edit(): return out(U([P([(90,910),(128,672),(560,238),(768,440),(330,872)]), P([(612,186),(700,96),(906,298),(820,388)])]).difference(P([(150,800),(204,852),(96,920)]).buffer(0)))
def globe():
    g=ngon(500,500,440,14); lens=ngon(500,500,190,12,ry=440)
    ring=lens.difference(ngon(500,500,130,12,ry=436))
    return out(g.difference(ring).difference(box(0,338,1000,392)).difference(box(0,612,1000,664)))
def recent():
    r=ngon(530,500,420,14).difference(ngon(530,500,318,13)); r=r.difference(P([(0,330),(320,470),(320,560),(150,640),(0,640)]))
    return out(U([r,P([(60,90),(420,420),(70,448)]),line((530,300),(530,520),(690,620),w=84)]))
def record(): return out(U([ngon(500,500,450,15).difference(ngon(500,500,210,11)),ngon(500,500,100,9)]))
def camera(): return out(U([P([(50,300),(250,290),(330,150),(664,146),(744,290),(950,296),(940,850),(62,858)])]).difference(ngon(500,560,215,12)).union(ngon(500,560,130,10)))
def windows(): return out(U([P([(80,90),(700,84),(704,226),(232,232),(226,706),(88,712)]), P([(300,306),(914,300),(920,912),(306,918)])]))
def image(): return out(P([(84,92),(916,84),(910,916),(90,910)]).difference(ngon(690,300,95,9)).difference(P([(170,800),(170,660),(360,430),(520,600),(620,520),(830,720),(830,806)])))
def house(): return out(U([P([(40,520),(500,80),(960,516),(880,590),(860,574),(858,916),(146,920),(142,576),(118,596)])]).difference(P([(404,922),(410,640),(592,636),(600,922)])))
def bag(): return out(U([P([(130,330),(872,322),(930,918),(76,924)]), ngon(500,320,240,12).difference(ngon(500,320,150,11))]).difference(U([box(262,322,348,460),box(652,322,738,460)])))
def eye(): return out(U([P([(30,500),(210,300),(420,212),(596,214),(800,306),(970,498),(800,694),(590,786),(410,782),(206,700)]).difference(ngon(500,500,225,12)),ngon(500,500,120,10)]))
def mouth(): return out(P([(60,420),(300,268),(430,280),(500,340),(576,276),(700,268),(940,416),(780,650),(600,740),(400,738),(220,648)]).difference(P([(170,440),(410,470),(590,470),(836,436),(600,528),(396,530)])))
def folder(): return out(U([P([(60,130),(400,124),(500,240),(936,246),(940,372),(58,378)]), P([(50,434),(950,428),(940,880),(64,886)])]))
def all_(): return out(U([P([(170,70),(836,64),(830,152),(176,158)]),P([(80,230),(922,222),(916,776),(86,784)]),P([(172,850),(832,844),(838,934),(168,938)])]))
def marks(): return out(U([ngon(x,y,72,8,a) for x,y,a in [(230,310,.1),(430,460,.5),(680,360,.9),(240,620,.3),(480,760,.7),(730,670,.2)]]))
def hair(): return out(P([(80,740),(84,420),(210,190),(420,90),(640,94),(830,210),(930,430),(916,742),(790,560),(700,400),(520,490),(330,450),(262,414),(186,566)]))
def quick(): return out(U([line((60,270),(940,264),w=88),line((60,730),(940,736),w=88),ngon(350,268,140,10),ngon(650,734,140,10)]).difference(U([ngon(350,268,56,8),ngon(650,734,56,8)])))
OWN={'LINE_'+k:v for k,v in dict(USER=user,EDIT=edit,GLOBE=globe,RECENT=recent,RECORD=record,CAMERA=camera,WINDOWS=windows,IMAGE=image,HOUSE=house,BAG=bag,EYE=eye,MOUTH=mouth,FOLDER=folder,ALL=all_,MARKS=marks,HAIR=hair,QUICK=quick).items()}
