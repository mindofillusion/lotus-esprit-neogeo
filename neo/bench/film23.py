"""Make the Italy comparison from two Geolith captures and the same A500 run."""
import csv, subprocess, sys
from pathlib import Path
from functools import lru_cache
import numpy as np
from PIL import Image,ImageFont,ImageDraw
from compare22 import Race

old,new,out=map(Path,sys.argv[1:4])
out.mkdir(parents=True,exist_ok=True)
shots=Path('docs/neo/0823')
shots.mkdir(parents=True,exist_ok=True)
stats=Path('mesures/0823')
stats.mkdir(parents=True,exist_ok=True)
timings=[]
cache={}
for name in ('run1','curve2'):
    a,b=cache[name]=[Race(base,name,True) for base in (old,new)]
    np.testing.assert_array_equal(a.ng,b.ng)
    for player in range(a.players):
        y=112*player
        for ver,race in [('0.8.22',a),('0.8.23',b)]:
            # Unique yellow of palette 87. Exclude both HUD and countdown.
            band=race.bgra[race.pages[:350],y+51:y+(135 if name=='run1' else 92),70:265,:3]
            counts=(band==[38,201,255]).all(axis=3).sum(axis=(1,2))
            first=int(np.flatnonzero(counts>=10)[0])
            timings.append((name,player+1,ver,first,first/50,counts[first]))
with (stats/'panneaux.csv').open('w') as f:
    w=csv.writer(f)
    w.writerow(['test','player','version','tick','seconds','yellow_pixels'])
    w.writerows(timings)
print(timings,flush=True)

WHITE='#f6f7fa'
ICE='#9eafc6'
MINT='#5af0c1'
BG='#0c131f'
@lru_cache(None)
def font(size,bold):
    return ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans'+('-Bold' if bold else '')+'.ttf',size)
def text(x,y,s,c=WHITE,size=26,b=False,anchor='lm'):
    draw.text((x,y),s,font=font(size,b),fill=c,anchor=anchor)
def stamp(t):
    return f'{t//50:02d},{t%50*2:02d} s'

# Video never retimes either game. Cuts are at identical input ticks.
clips=[
    ('run1',0,800, '01   /   SOLO     •     DÉPART', [
        (0,'Côté droit, repérez les panneaux jaunes des stands.'),
        (155,'Premier panneau visible à 1,58 s sur la 0.8.23 et à 4,94 s sur la 0.8.22.'),
        (345,'À gauche, la rangée de sapins se dessine plus tôt.'),
        (555,'Les chevrons annoncent le virage. Les deux versions Neo Geo suivent la même trajectoire.')]),
    ('run1',1850,2400,'02   /   SOLO     •     PLEINE VITESSE',[
        (1850,'Suivez le défilement des vibreurs et des pointillés au premier plan.'),
        (2040,'En Italie, les marquages défilent 2,86 fois plus vite à vitesse égale.'),
        (2220,'Même vitesse et mêmes commandes. La distance parcourue reste identique.')]),
    ('curve2',0,850,'03   /   DUO     •     TRAFIC',[
        (0,'J1 en haut, J2 en bas. Le détail suit la vue de J1.'),
        (165,'Pour J1, les premiers pixels jaunes apparaissent à 1,58 s au lieu de 5,50 s.'),
        (335,'Pour J2, ils apparaissent à 1,20 s au lieu de 5,16 s.'),
        (525,'La caméra basse laisse parfois les adversaires masquer les panneaux.'),
        (685,'Les mêmes commandes sont rejouées sur les trois écrans.')])]
video=out/'Lotus-0.8.23-Italie.mp4'
if 'stills' not in sys.argv:
    proc=subprocess.Popen(['ffmpeg','-loglevel','error','-y','-f','rawvideo','-pix_fmt','rgb24',
            '-s','1920x960','-r','50','-i','-','-an','-c:v','libx264','-threads','6','-preset',
            'veryfast','-crf','14','-pix_fmt','yuv420p','-g','100','-movflags','+faststart',str(video)],
            stdin=subprocess.PIPE)
still={('run1',215):'solo',('curve2',222):'duo',('run1',540):'arbres',('run1',2085):'vitesse'}
for name,start,end,chapter,cues in clips:
    a,b=cache[name]
    for t in range(start,end):
        shot=still.get((name,t))
        if 'stills' in sys.argv and not shot:continue
        frame=Image.new('RGB',(1920,960),BG)
        draw=ImageDraw.Draw(frame)
        text(24,36,'LOTUS     /     ITALIE',MINT,26,True)
        text(960,36,chapter,WHITE,26,True,'mm')
        text(1896,36,'TEMPS DE COURSE     '+stamp(t),ICE,23,True,'rm')
        am,ng=a.pictures(t)
        for k,im in enumerate((am,ng,b.pictures(t)[1])):
            left=640*k
            color=('#ffba71','#b7c8e8',MINT)[k]
            draw.rectangle((left+4,74,left+635,127),fill='#192538')
            draw.rectangle((left+4,74,left+10,127),fill=color)
            text(left+24,101,('AMIGA 500','NEO GEO     /     0.8.22','NEO GEO     /     0.8.23')[k],color,24,True)
            text(left+613,101,('RÉFÉRENCE','AVANT','APRÈS')[k],WHITE,19,True,'rm')
            frame.paste(im.resize((640,im.height*2),0),(left,134+(224-im.height)))
            top=12 if k==0 else (72 if name=='run1' else 43)
            view=im.crop((84,top,236,top+54))
            frame.paste(view.resize((608,216),0),(left+16,643))
        text(960,612,'DÉTAIL DE L’HORIZON     /     J1     ×4',ICE,20,True,'mm')
        text(960,900,next(s for tick,s in reversed(cues) if t>=tick),WHITE,29,True,'mm')
        draw.rectangle((0,949,1919,959),fill='#203248')
        draw.rectangle((0,949,1919*(t-start)//(end-start),959),fill=MINT)
        if shot:frame.save(shots/(shot+'.png'))
        if 'stills' not in sys.argv:proc.stdin.write(frame.tobytes())
if 'stills' not in sys.argv:
    proc.stdin.close()
    assert proc.wait()==0
