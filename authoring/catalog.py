"""Generate the steps catalog GLBs with Sculta Studio. Run from the project root.
Millimetres, +Z towards output. Mechanical envelope from catalog, cosmetics illustrative.
"""
from pathlib import Path
from math import sin,cos,pi,tau,tan,acos,radians
import shutil
from sculta_studio import Scene, Material
out=Path("authoring/parts")
out.mkdir(exist_ok=True)
steel=Material("Turned steel","#bec3c5",.83,.29)
satin=Material("Satin","#959b9e",.79,.34)
rubber=Material("NBR","#242527",.04,.66)
dark=Material("Black oxide","#4b4e51",.61,.34)
gold=Material("Gold","#dfac68",.68,.31)
nickel=Material("Nickel","#d2d4d4",.85,.25)
ink=Material("Mask","#244540",.13,.43)
ceramic=Material("Ceramic","#ac9272",.2,.33)
resin=Material("Molded resin","#29292b",.1,.43)
signal=Material("Socket","#e48436",.04,.33)
def circle(r,x=0,y=0,n=48,angle=0):
 return [(x+r*cos(i*tau/n+angle),y+r*sin(i*tau/n+angle)) for i in range(n)]
def save(s,key):
 s.export(out/key,preview=416)
 shutil.move(str(out/(key+'.glb')),str(Path('assets/models')/(key+'.glb')))
def ring(s,name,lo,hi,w,mat,b=.18,z=0,n=72):
 h=w/2
 s.lathe(name,[(lo,-h+b),(lo+b,-h),(hi-b,-h),(hi,-h+b),(hi,h-b),(hi-b,h),(lo+b,h),(lo,h-b)],mat,ring=True,at=(0,0,z),segs=n)
def bearing(key,bore,od,w):
 s=Scene()
 a=bore/2;r=od/2;b=(r-a)*.256
 ring(s,"InnerRace",a,a+b,w,steel)
 ring(s,"OuterRace",r-b,r,w,steel)
 for i,t in enumerate([-1,1]):
  if key!='6806':
   ring(s,"DustShield"+str(i),a+b,r-b,.42,rubber,.065,t*(w/2-.35))
   ring(s,"SealLip"+str(i),a+b+.24,a+b+.56,.11,dark,.04,t*(w/2-.104))
  else:
   ring(s,"Cage"+str(i),a+b+.2,r-b-.2,.32,gold,.08,t*(w/2-1.8))
 if key=='6806':
  for j,(x,y) in enumerate(circle((r+a)/2,n=16)):
   s.add('Ball'+str(j),'sphere(1.42)',nickel,at=(x,y,0))
 save(s,key)
for row in [('688',8,16,5),('608',8,22,7),('6002',15,32,9),('6805',25,37,7),('6806',30,42,7)]:
 bearing(*row)
for name,r,h in [('d4',2,8),('d8',4,6),('sense',3,1.25)]:
 s=Scene()
 s.lathe('Body',[(r-.21,-h),(r,-h+.34),(r,h-.22),(r-.18,h)],nickel if name=='sense' else satin,segs=48)
 save(s,name)
for name,l in [('m10',10),('m20',20)]:
 s=Scene();s.box("Magnet",(2,10,l),nickel,bevel=.07);save(s,name)
s=Scene()
s.extrude("Hex",circle(5.5/3**.5,n=6),8,satin,holes=[circle(1.45,n=32)],at=(0,0,-4))
save(s,"spacer")
s=Scene()
s.extrude('Socket',circle(2.75),1.7,dark,holes=[circle(1.44,n=6)],at=(0,0,1.3))
s.lathe('Underside',[(2.53,0),(2.75,.12),(2.75,1.30)],dark,segs=48)
s.cylinder("SocketFloor",1.46,.02,resin,at=(0,0,1.31),segs=12)
s.lathe('Thread',[(1.23,-8)]+[pair for i in range(15) for pair in ((1.48,-7.75+i*.5),(1.26,-7.5+i*.5))]+[(1.45,0)],satin,segs=24)
save(s,"m3")
s=Scene()
s.extrude('Clip',[(r*cos(t),r*sin(t)) for r,ts in [(14.25,range(9,352,2)),(12.35,range(351,8,-2))] for t in [radians(i) for i in ts]],1.2,dark,at=(0,0,-.6))
save(s,'clip')
s=Scene()
profile=[]
rb=10*cos(radians(20))
def inv(r):
 a=acos(min(1,rb/r))
 return tan(a)-a
for i in range(20):
 for side in [-1,1]:
  for k in (range(7) if side==-1 else reversed(range(7))):
   r=8.75+2.25*k/6
   t=i*tau/20+side*(pi/40-.003+inv(10)-inv(r))
   profile.append((r*cos(t),r*sin(t)))
s.extrude('Pinion',profile,10,dark,holes=[circle(4,n=56)],at=(0,0,-5))
save(s,'sun20')
def board(key,width,length,h):
 s=Scene()
 w=width/2;l=length/2
 holes=[(x*(w-4),y*(l-4))for x in [1,-1] for y in [1,-1]]
 outline=[]
 for i,(x,y) in enumerate([(w-3,l-3),(3-w,l-3),(3-w,3-l),(w-3,3-l)]):
  for j in range(9):
   t=(i+j/8)*pi/2
   outline.append((x+3*cos(t),y+3*sin(t)))
 s.extrude("PCB",outline,1.6,ink,holes=[circle(1.6,x,y,24) for x,y in holes],at=(0,0,-.8))
 for i,(x,y) in enumerate(holes):
  for j,z in enumerate([-.82,.82]):
   s.lathe("Pad"+str(i)+str(j),[(1.6,-.02),(2.6,-.02),(2.6,.02),(1.6,.02)],gold,ring=True,segs=32,at=(x,y,z))
 for idx,(x,y,z,side) in enumerate([(0,0,1.45,5.2),(-6,6,-1.35,8)]):
  s.box("Chip"+str(idx),(side,side,1.1),resin,bevel=.08,at=(x,y,z))
  for j in range(10):
   for k in [-1,1]:
    s.box('Leg%d_%d_%d'%(idx,j,k+1),(.89,.23,.23),steel,at=(x+k*(side/2+.36),y+(j-4.5)*.46,z*.72))
 for i in range(6):
  x=-11+4.4*i
  s.box('Mosfet'+str(i),(3.8,5.1,1.35),resin,bevel=.12,at=(x,-10,-1.475))
  for j in [-1,1]:
   s.box('Gate%d_%d'%(i,j+1),(3.5,.7,.23),steel,at=(x,-10+j*2.7,-.91))
  for j in range(3):
   s.box('Cap%d_%d'%(i,j),(3.2,1.4,1.1),ceramic,at=(x,-15-j*1.9,-1.35))
 for i in range(3):
  x=16
  y=-10+i*10
  s.cylinder('DrivePad'+str(i),2.6,.12,gold,at=(x,y,-.86),segs=32)
  s.cylinder('Port'+str(i),1.7,.18,satin,at=(x,y,-.99),segs=32)
 for i in range(2):
  x=-7+14*i
  s.box('Header'+str(i),(11,6,h-2.9),signal if i==0 else rubber,at=(x,l-4,-(h-2.9)/2-.8),bevel=.3)
  for k in [-1,1]:
   s.cylinder('Terminal%d_%d'%(i,k+1),1.65,.12,resin,at=(x+2.5*k,l-4,-h+2.04),segs=24)
 for i in range(9):
  s.box('Resistor'+str(i),(2,1,.78),satin,at=(-17,-10+i*2.6,-1.19))
 save(s,key)
board('n1',46,46,8)
board('r4',46,53,10)
