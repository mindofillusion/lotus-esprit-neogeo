"""Combine lossless captures from shoot.py, pass_test.py and corner_test.py."""
from pathlib import Path
import numpy as np,subprocess,sys
new=Path('target/neo')
old=Path(sys.argv[1])/'target/neo'
out=Path(sys.argv[2])
def video(folder,name):
 return np.memmap(folder/(name+'.bgra'),np.uint8,'r').reshape(-1,224,320,4)
def label(text,x,y,size,color,a,b):
 return (f"drawtext=fontfile=/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf:text='{text}':x={x}:y={y}:fontsize={size}:fontcolor={color}"
         +f":enable='between(n,{a},{b})'")
filters=['scale=1920:672:flags=neighbor','pad=1920:840:0:96:0x0B111A',"drawbox=x=958:y=0:w=4:h=840:c=0x203446:t=fill"]
cases=[
 ('day-solo','day-solo',203,400,1,'01    Horizon, sol et ombres','VITESSE NORMALE'),
 ('pass-solo0','pass-solo0',8,52,6,'02    Dépassement en solo','RALENTI   ×6'),
 ('pass-duo0','pass-duo0',8,54,6,'03    Dépassement en duo','RALENTI   6'),
 ('turn-gas','turn-brake',10,289,2,'04    Même virage et même stratégie de braquage    /    0.8.19','RALENTI   ×2')]
at=0
for i,(_,_,start,end,repeat,caption,speed) in enumerate(cases):
 last=at+(end-start)*repeat-1
 left,right=('0.8.18    /    AVANT','0.8.19    /    APRÈS') if i<3 else ('PLEIN GAZ    /    Entrée  216 km/h','FREINAGE    /    Entrée à 149 km/h')
 filters.extend([label(left,42,29,34,'0xffc864',at,last),label(right,1000,29,34,'0x64e9c2',at,last),label(caption,42,792,25,'0xe2eef7',at,last),label(speed,1580,792,24,'0x8db0dc',at,last)])
 at=last+1
p=subprocess.Popen(['ffmpeg','-nostdin','-v','error','-y','-f','rawvideo','-s','640x224','-pix_fmt','bgra','-framerate','15625/264','-i','-','-vf',','.join(filters)+',format=yuv420p','-an','-c:v','libx264','-preset','veryfast','-threads','6','-crf','15','-movflags','+faststart',out/'Lotus-0.8.19-Comparatif.mp4'],stdin=subprocess.PIPE)
for i,(l,r,start,end,repeat,_,_) in enumerate(cases):
 a,b=video(old if i<3 else new,l),video(new,r)
 for k in range(start,end):
  frame=np.concatenate([a[k],b[k]],axis=1).tobytes()
  for _ in range(repeat):p.stdin.write(frame)
p.stdin.close()
assert not p.wait()
