import os,subprocess,sys
import numpy as np
from PIL import Image,ImageDraw,ImageFont
from pathlib import Path
from functools import lru_cache
out=Path(os.environ['OUT'])
# 2x integer zoom for both sources. Split at the original Amiga viewport.
episodes=[
(0,0,656,1,"D\u00e9part sans braquer","Acc\u00e9l\u00e9rateur maintenu sur les deux machines. Observez les trois chutes de vitesse."),
(0,26,106,4,"Premier contact","La voiture rouge touche celle qui la pr\u00e9c\u00e8de. Elle passe de 63 \u00e0 39 km/h et se d\u00e9porte \u00e0 droite."),
(0,217,278,4,"Deuxi\u00e8me contact","Le contact se fait sur le c\u00f4t\u00e9 droit du pare-chocs arri\u00e8re. La vitesse chute de 126 \u00e0 78 km/h."),
(0,598,656,4,"Choc \u00e0 grande vitesse","Cette fois, le choc rejette la voiture rouge vers la gauche. Sa vitesse passe de 194 \u00e0 121 km/h."),
(23,0,118,4,"D\u00e9part en diagonale","En braquant bri\u00e8vement \u00e0 droite, on accroche deux fois le m\u00eame adversaire."),
(-16,553,656,4,"\u00c9vitement","Un bref appui \u00e0 gauche au d\u00e9part suffit pour \u00e9viter le troisi\u00e8me choc \u00e0 12,52 s.")
]
white='#F1F4F7';mute='#afbdce';orange='#ffb865';cyan='#64dedd';red='#ff6659';bg='#0b1019'
@lru_cache(None)
def font(size,f):
 return ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans'+f+'.ttf',size)
def text(x,y,s,size=21,col=white,f='-Bold',anchor='lm'):
 dr.text((x,y),s,font=font(size,f),fill=col,anchor=anchor)
def box(x,y,w,h,c):dr.rectangle((x,y,x+w-1,y+h-1),fill=c)
def sec(t):return ('%05.2f'%(t/50)).replace('.',',')
@lru_cache(None)
def read(mode):
 name={0:'g',-16:'h',23:'k'}[mode]
 def table(f): return np.loadtxt(f,delimiter=',',dtype=int)[:,1:].reshape(-1,20,3)
 am=table('mesures/italie-%d.csv'%mode)
 ng=table('target/neo/probe%d.csv'%mode)
 assert np.array_equal(am,ng)
 data=np.loadtxt(name+'.dat',dtype=int)
 pages=np.where(np.diff(data[:,2])!=0)[0]+2
 # Page displayed after SCB swap. Align the last countdown tick with t=0.
 start=np.where(data[pages[:-1]-1,1]>0)[0][0]
 t=data[:,1]-data[:,3]
 ram=data[np.searchsorted(t,np.arange(657)),32:].reshape(-1,20,6)
 assert np.array_equal(ram[:,0,[0,5,1]],ng[:,0])
 frames=np.memmap(name+'.bgra',mode='r',dtype='uint8').reshape(-1,224,320,4)
 # PUAE delivers one video callback per PAL refresh, including repeated frames.
 left=np.memmap('bench/a%d.565'%mode,mode='r',dtype='uint8').reshape(-1,96,320,2)
 contacts=np.where(np.diff(am[:,0,2])<-100)[0]+1
 print(mode,start,pages[start+contacts],contacts,flush=True)
 return am,ng,frames,pages[start:],left,contacts
def make(idx,t):
 global dr
 mode,lo,hi,slow,title,note=episodes[idx]
 am,ng,frames,pages,left,hits=read(mode)
 scene=Image.new('RGB',(1344,756),bg)
 dr=ImageDraw.Draw(scene)
 box(24,25,6,57,red)
 text(48,37,'LOTUS  /  THE TRIBUTE     +     ITALIE     +     19 ADVERSAIRES',16,mute,'Mono-Bold')
 text(46,70,title,32)
 text(1319,39,('TEMPS R\u00c9EL' if slow==1 else 'RALENTI   \u00d7 4')+'     /     %02d   sur   06'%(idx+1),17,orange,'Mono-Bold','rm')
 text(1319,72,sec(t)+' s',30,white,'Mono-Bold','rm')
 for xx,name,sub,color in [(24,'AMIGA 500','PUAE   /   PAL   /   mph',orange),(680,'NEO GEO','GEOLITH   /   MVS   /   0.8.21',cyan)]:
  box(xx,104,640,2,color)
  text(xx,129,name,23,color)
  text(xx+640,129,sub,17,mute,'Mono','rm')
 # Raw emulator video only. Identical pixel scale. No interpolation.
 for xx,frame,fmt in [(24,left[t+34],'BGR;16'),(680,frames[pages[t]],'BGRX')]:
  h=len(frame)
  im=Image.frombytes('RGB',(320,h),frame.tobytes(),'raw',fmt)
  scene.paste(im.resize((640,h*2),Image.Resampling.NEAREST),(xx,152))
 box(24,360,640,240,'#131d2b')
 for x0,label,table,c in [(44,'AMIGA',am,orange),(364,'NEO GEO',ng,cyan)]:
  speed=table[:,0,2]*2575>>16
  text(x0,386,label,17,c,'Mono-Bold')
  text(x0,429,str(speed[t]),44,white,'Mono-Bold')
  text(x0+92,437,'km/h',20,mute,'Mono')
  points=[]
  for u in range(lo,hi+1):
   points.append((x0+round(278*(u-lo)/(hi-lo)),551-int(speed[u]*.41)))
  for v in [0,100,200]:box(x0,551-int(v*.41),280,1,'#344155')
  dr.line(points,fill='#536175',width=2)
  if t>lo:dr.line(points[:t-lo+1],fill=c,width=3)
  for hit in hits:
   if lo<=hit<=hi:
    xx=points[hit-lo][0]
    box(xx-1,463,3,90,red);dr.polygon([(xx-6,456),(xx+6,456),(xx,463)],fill=red)
  u,v=points[t-lo]
  box(u,461,1,93,white)
  dr.ellipse([u-4,v-4,u+4,v+4],fill=white)
  text(x0,577,sec(lo)+' s',15,mute,'Mono')
  text(x0+280,577,sec(hi)+' s',15,mute,'Mono','rm')
 box(24,625,1296,1,'#374555')
 text(24,652,'ESSAI   '+{0:'A  /  TOUT DROIT',23:'B  /  DROITE AU D\u00c9PART',-16:'C  /  GAUCHE AU D\u00c9PART'}[mode],18,white,'Mono-Bold')
 text(1320,652,'PAS   %03d   /   50 Hz'%t,18,mute,'Mono-Bold','rm')
 assert dr.textlength(note,font=font(23,''))<1296
 text(24,688,note,23,white,'')
 box(24,724,13,3,red)
 text(48,725,'Choc arri\u00e8re',16,mute,'')
 text(1320,725,'Vitesses calcul\u00e9es sur les deux machines et exprim\u00e9es en km/h',16,mute,'','rm')
 return scene
if 'encode' in sys.argv:
 cmd=['ffmpeg','-loglevel','error','-y','-f','rawvideo','-s','1344x756','-pix_fmt','rgb24','-r','50','-i','-','-c:v','libx264','-threads','8','-preset','veryfast','-crf','15','-pix_fmt','yuv420p','-movflags','+faststart',str(out/'Lotus-Collisions-Amiga-NeoGeo.mp4')]
 enc=subprocess.Popen(cmd,stdin=subprocess.PIPE)
 n=0
 for i,(_,a,b,k,*_) in enumerate(episodes):
  print(i,n/50,flush=True)
  for t in range(a,b+1):
   im=make(i,t)
   if (i,t)==(3,626):im.save(out/'Contact.png')
   enc.stdin.write(im.tobytes()*k);n+=k
 enc.stdin.close();assert enc.wait()==0;print(n/50)
else:
 for i,t in enumerate([52,63,246,626,27,626]):
  im=make(i,t)
  if i==3:im.save(out/'Contact.png')
