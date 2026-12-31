"""Assemble four synchronised captures. All PCM comes from the game."""
from engine_demo import clock,HEADER
from pathlib import Path
import numpy as np
import csv,sys,subprocess
root=Path('target/neo')
out=Path(sys.argv[1]).resolve()
out.mkdir(parents=True,exist_ok=True)
hz=15625/264
seq=[('day-solo',2,1152),('day-duo',1152,2250),('night-duo',2,1254),('night-solo',1254,2250)]
t=0
chapters=';FFMETADATA1\n'
with (root/'race.ass').open('w') as ass,(root/'race.s16').open('wb') as sound,(root/'race.bgra').open('wb') as video:
 ass.write(HEADER)
 for z,(slug,begin,end) in enumerate(seq):
  duo=slug.endswith('duo');night=slug.startswith('night')
  title='Midnight Express' if night else 'Turbo Injection'
  accent='F5CA79' if night else '61C7FF'
  players='DUO' if duo else 'SOLO'
  rows=[{k:int(v) for k,v in x.items()} for x in csv.DictReader((root/(slug+'.csv')).open())]
  cut=rows[begin:end]
  fps=sum(x['flip'] for x in cut)*hz/len(cut)
  print(slug,t,begin,end,fps)
  chapters+=f'[CHAPTER]\nTIMEBASE=1/1000\nSTART={round(t*1000/hz)}\nEND={round((t+len(cut))*1000/hz)}\ntitle={title} · {players}\n'
  pcm=np.fromfile(root/(slug+'.s16'),'<i2').reshape(-1,2)
  offsets=np.cumsum([0]+[r['words']//2 for r in rows])
  pcm=pcm[offsets[begin]:offsets[end]].astype(float)
  # Ramp only at the four edit boundaries. Never substitute the music track.
  ramp=160
  pcm[:ramp]*=np.linspace(0,1,ramp)[:,None]
  tail=24000 if z in (1,3) else ramp
  pcm[-tail:]*=np.linspace(1,0,tail)[:,None]
  assert np.max(abs(pcm))<12500
  sound.write(np.rint(pcm).astype('<i2').tobytes())
  with (root/(slug+'.bgra')).open('rb') as src:
   src.seek(begin*320*224*4)
   for i in range(len(cut)):video.write(src.read(320*224*4))
  for i in range(0,len(cut),4):
   pre=f'Dialogue: 0,{clock(t+i)},{clock(t+min(i+4,len(cut)))},Meter,,0,0,0,,'
   def txt(x,y,size,c,s):
    ass.write(pre+rf'{{\pos({x},{y})\fs{size}\c&H{c}&}}'+s+'\n')
   def bar(x,y,w,h,c):
    if w:txt(x,y,1,c,r'{\p1}m 0 0 l %d 0 %d %d 0 %d'%(w,w,h,h))
   bar(0,896,1280,2,'453427')
   bar(28,923,5,74,accent)
   txt(52,921,21,accent,'NEO GEO   /   YM2610   /   '+('25' if night else '01'))
   txt(50,952,37,'F9F5EC',title)
   txt(499,921,21,accent,players+'   /   '+('J1 + J2' if duo else 'J1'))
   txt(498,955,29,'F9F5EC',('%.2f'%fps).replace('.',',')+' i/s moy.')
   for k in range(1,3 if duo else 2):
    col='FBD565' if k==2 else '5ED4FF'
    x=827+(k-1)*218
    width=188 if duo else 406
    rev=cut[i]['rev'+str(k)] if cut[i]['fm'+str(k)] else 0
    rpm=round(1080+5920*rev/216) if rev else 0
    txt(x,921,21,col,'J'+str(k)+'   '+('DROITE' if k==2 else 'GAUCHE' if duo else 'CENTRE'))
    txt(x,950,25,'F9F5EC',f'{rpm:4d} tr/min')
    bar(x,991,width,6,'453427')
    bar(x,991,round(width*rpm/7000),6,col)
  t+=len(cut)
(root/'race.txt').write_text(chapters)
subprocess.run(['ffmpeg','-nostdin','-v','error','-y','-f','rawvideo','-s','320x224','-pix_fmt','bgra','-framerate','15625/264','-i','race.bgra','-f','s16le','-ar','55556','-ac','2','-i','race.s16','-i','race.txt','-map','0:v','-map','1:a','-map_chapters','2','-vf','scale=1280:896:flags=neighbor,pad=1280:1024:0:0:color=0x0B111A,ass=race.ass,format=yuv420p','-af','volume=7dB','-ar','48000','-c:a','aac','-b:a','256k','-c:v','libx264','-threads','8','-preset','veryfast','-crf','16','-movflags','+faststart',out/'Lotus-0.8.19-YM2610.mp4'],cwd=root,check=True)
