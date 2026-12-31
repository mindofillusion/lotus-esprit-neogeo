from pathlib import Path
import numpy as np,subprocess,sys
new=Path('target/neo')
old=Path(sys.argv[1])/'target/neo'
out=Path(sys.argv[2])
def label(text,x,y,size,color):
 return f"drawtext=fontfile=/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf:text='{text}':x={x}:y={y}:fontsize={size}:fontcolor={color}"
filters=['scale=1920:672:flags=neighbor','pad=1920:840:0:96:0x0B111A',label('0.8.17    /    AVANT',42,29,34,'0xffc864'),label('0.8.18    /    APRÈS',1002,29,34,'0x64e9c2'),"drawbox=x=958:y=0:w=4:h=840:c=0x203446:t=fill"]
cases=[('day-solo',239,'00.04   /   Départ en ligne droite'),('night-duo',1069,'00.56   /   Trafic du joueur 1'),('night-solo',1985,'01.11 - 01.12   /   Perspective et contacts'),('night-solo',2175,'01.14 - 01.15   /   Sortie de virage')]
for i,(_,_,text) in enumerate(cases):filters.append(label(text,42,792,25,'0xe2eef7')+f":enable='between(n,{i*150},{i*150+149})'")
filters.append(label("RALENTI   ×3    /    SANS AUDIO",1380,792,24,'0x8db0dc'))
p=subprocess.Popen(['ffmpeg','-nostdin','-v','error','-y','-f','rawvideo','-s','640x224','-pix_fmt','bgra','-framerate','15625/792','-i','-','-vf',','.join(filters)+',format=yuv420p','-an','-c:v','libx264','-preset','veryfast','-threads','6','-crf','15','-movflags','+faststart',out/'Lotus-0.8.18-Comparatif.mp4'],stdin=subprocess.PIPE)
for slug,f,_ in cases:
 a,b=[np.memmap(root/(slug+'.bgra'),np.uint8,'r').reshape(-1,224,320,4) for root in (old,new)]
 for k in range(f-75,f+75):p.stdin.write(np.concatenate([a[k],b[k]],axis=1).tobytes())
p.stdin.close()
assert not p.wait()
