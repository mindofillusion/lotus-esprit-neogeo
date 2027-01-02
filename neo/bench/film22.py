"""Lossless source frames, nearest 2x enlargement, French commentary, 50 fps."""
from functools import lru_cache
import sys, subprocess
from pathlib import Path
import numpy as np
from PIL import Image,ImageDraw,ImageFont
from compare22 import Race

root,dest = map(Path,sys.argv[1:3])
dest.mkdir(exist_ok=True,parents=True)
chapters=[
 ('run1',0,3897,1,'Solo   /   Deux tours sans coupure',[
    (0,'Même grille et mêmes commandes. Suivez la Lotus rouge face aux 19 adversaires.'),
    (165,'Au deuxième contact, la vitesse passe de 126 à 78 km/h sur les deux machines.'),
    (360,'La vue solo Neo Geo occupe tout l’écran. Le garage reste visible sur Amiga.'),
    (535,'À 12,52 s, le choc en entrée de virage fait tomber la vitesse de 194 à 121 km/h.'),
    (800,'Les chevrons signalent la courbe. Observez la trajectoire à la sortie du virage.'),
    (1010,'À 22,52 s, la Lotus mord sur le bas-côté et heurte le panneau.'),
    (1300,'Les courbes indiquent la vitesse en km/h. Le compteur Amiga reste en miles par heure.'),
    (1710,'Les vitesses remontent ensemble. Le premier tour Neo Geo se termine à 41,20 s.'),
    (2090,'La ligne Amiga se trouve un peu après le point de départ de la grille.'),
    (2310,'En sortie de piste à 47,66 s, la vitesse chute de 252 à 125 km/h, puis à 62 km/h.'),
    (2570,'Les deux jeux reçoivent les mêmes commandes de direction à 50 Hz.'),
    (2785,'Deux contacts successifs avec le décor ralentissent la voiture.'),
    (3050,'La position du pilote coïncide. Les deux jeux ne dessinent pas la route à la même échelle.'),
    (3350,'À 69,28 s, la Lotus rattrape un concurrent. La vitesse passe de 221 à 138 km/h.'),
    (3610,'À 77,94 s, la course se termine sur Neo Geo. La version Amiga continue.')
 ]),
 ('grid1',590,735,3,'Solo   /   Tout droit dans le virage',[
    (590,'Sans braquer, la Lotus rattrape la voiture de devant, puis quitte la chaussée.'),
    (671,'À 13,90 s, le contact avec le chevron fait passer la vitesse de 131 à 65 km/h.')
 ]),
 ('pass1',43,461,1,'Solo   /   Freinage et reprise',[
    (43,'Après le premier choc, braquage à gauche, puis freinage de 2,80 à 3,30 s.'),
    (175,'La reprise part de 33 km/h. La voiture revient sur la file des adversaires.'),
    (340,'Le contact suivant survient à 8,88 s, à 157 km/h sur les deux versions.')
 ]),
 ('grid2',0,831,1,'Duo   /   Départ décalé',[
    (0,'J1 en haut, J2 en bas. Le second pilote part un emplacement devant le premier.'),
    (145,'J1 touche le trafic à 3,84 s, puis J2 à 4,50 s. Les 18 adversaires restent actifs.'),
    (322,'Le joueur 2 conduit la Lotus bleue sur Neo Geo. Les deux voitures sont rouges sur Amiga.'),
    (560,'Les deux pilotes gardent les gaz sans braquer. J2 heurte le trafic à 13,96 s.'),
    (717,'J1 sort de la piste en premier. J2 touche le bas-côté un peu plus tard.')
 ]),
 ('curve2',580,1110,1,'Duo   /   Deux trajectoires',[
    (580,'Même départ. Cette fois, J1 braque à droite à 13,54 s et J2 à 14,38 s.'),
    (775,'Le virage passe. À 17,04 s, J1 rattrape un adversaire et passe de 203 à 127 km/h.'),
    (945,'J2 reste en accélération jusqu’au contact à 21,36 s. Sa vitesse chute de 205 à 128 km/h.')
 ]),
 ('curve2',1107,1191,5,'Duo   /   Un contact qui diffère',[
    (1107,'J2 rejoint J1 sur la gauche de la piste. Surveillez la vitesse du deuxième joueur.'),
    (1145,'À 22,90 s, J2 tombe à 91 km/h sur Amiga. Sur Neo Geo, il reste à 146 km/h.'),
    (1166,'Le choc suivant sur le bas-côté accentue l’écart. Les deux trajectoires divergent.')
 ]),
 ('run2',0,449,1,'Duo   /   Passage de J1 sur la ligne',[
    (0,'Autre essai. Les deux vues sont calées sur la position du portique Amiga au passage de J1.'),
    (248,'J1 franchit la ligne en 1 min 02,84 s sur Amiga et en 58,38 s sur Neo Geo. Écart de 4,46 s.')
 ]),
 ('run2',0,449,1,'Duo   /   Passage de J2 sur la ligne',[
    (0,'Même essai, calé cette fois sur J2. Suivez les deux vues du bas et les chronomètres.'),
    (248,'J2 franchit la ligne en 59,74 s sur Amiga et en 48,38 s sur Neo Geo. Écart de 11,36 s.')
 ])
]
WHITE='#f6f7f4'; MUTED='#a6b6cb'; AM='#ffbe75'; NG='#5ce0be'; BG='#0b1019'
PILOT=['#ff7064','#76b9ff']
@lru_cache(None)
def font(size,f):
    return ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans'+f+'.ttf',size)
def text(dr,x,y,s,size=18,color=WHITE,style='-Bold',anchor='lm',width=1310):
    ft=font(size,style)
    if ft.getlength(s)>width:ft=font(int(size*width/ft.getlength(s)),style)
    dr.text((x,y),s,font=ft,fill=color,anchor=anchor)
def timer(t):
    return f'{t//3000:02d}:{(t//50)%60:02d},{(t%50)*2:02d}'
def frame(r,idx,t):
    name,start,end,slow,title,notes=chapters[idx]
    im=Image.new('RGB',(1344,756),BG)
    dr=ImageDraw.Draw(im)
    def label(*args,**kwargs):text(dr,*args,**kwargs)
    label(24,22,'LOTUS    /    THE TRIBUTE     ·     ITALIE     /     '+str(20-r.players)+' ADVERSAIRES',16,MUTED,'Mono-Bold')
    label(23,56,title,30)
    label(1320,22,f'{idx+1:02d} / {len(chapters):02d}     '+('TEMPS RÉEL' if slow==1 else f'RALENTI  ×{slow}'),16,MUTED,'Mono-Bold','rm')
    scene_tick=t
    if name=='run2':
        who=idx-6
        line=(122<<16)+344064
        marks=[int(np.flatnonzero(data[:,who,0]>=line)[0]) for data in (r.am,r.ng)]
        assert marks==([3142,2919] if who==0 else [2987,2419])
        clocks=[v+scene_tick-250 for v in marks]
        images=(r.pictures(clocks[0])[0],r.pictures(clocks[1])[1])
        label(1320,56,'RECALAGE SUR J'+str(who+1),22,PILOT[who],'Mono-Bold','rm')
    else:
        clocks=[t,t]
        images=r.pictures(t)
        label(1320,56,timer(t),30,WHITE,'Mono-Bold','rm')
    for col,(x,platform,tag,color,raw,car) in enumerate(zip((24,680),('AMIGA 500','NEO GEO'),('PUAE    /    PAL','GEOLITH    /    MVS    /    0.8.22'),(AM,NG),images,(r.am,r.ng))):
        t=clocks[col]
        if name=="run2":tag=timer(t)
        dr.rectangle((x,85,x+639,86),fill=color)
        label(x,106,platform,19,color)
        label(x+640,106,tag,21 if name=='run2' else 16,color if name=='run2' else MUTED,'Mono-Bold' if name=='run2' else 'Mono','rm')
        im.paste(raw.resize((640,raw.height*2),Image.Resampling.NEAREST),(x,126+(224-raw.height)))
        for j in range(r.players):
            y=601+42*j if r.players==2 else 620
            dr.rounded_rectangle((x,y-14,x+40,y+14),5,fill=PILOT[j])
            label(x+20,y,'J'+str(j+1),17,BG,'Mono-Bold','mm')
            v=(car[:,j,2]*2575)>>16
            label(x+109,y,str(v[t]),27,WHITE,'Mono-Bold','rm')
            label(x+116,y+2,'km/h',15,MUTED)
            pad=r.pad[t,j]
            label(x+181,y,('FREIN' if pad&32 else 'GAZ' if pad&16 else 'LIBRE')+('  ←' if pad&4 else '  →' if pad&8 else ''),17,AM if pad&32 else WHITE,'Mono-Bold')
            edge=x+639
            h=32 if r.players==2 else 59
            y0=y+h//2
            for k in (0,130,260):
                line=y0-(k*h)//260
                dr.line((edge-340,line,edge,line),fill='#233142')
            points=[(edge-(t-u)*2,y0-int(v[u])*h//260) for u in range(max(t-170,0),t+1)]
            if len(points)>1:dr.line(points,fill=color,width=3)
            px,py=points[-1]
            dr.ellipse((px-3,py-3,px+3,py+3),fill=WHITE)
    t=scene_tick
    note=next(msg for at,msg in reversed(notes) if t>=at)
    dr.rounded_rectangle((24,674,1319,731),8,fill='#182331')
    label(672,703,note,21,WHITE,'-Bold','mm',1250)
    dr.rectangle((24,744,1319,746),fill='#223042')
    dr.rectangle((24,744,24+(t-start)*1295//(end-start),746),fill=NG)
    return im

def render(i):
    name,start,end,slow,*_=chapters[i]
    r=Race(root,name,True)
    path=dest/f'part{i}.mp4'
    proc=subprocess.Popen(['ffmpeg','-loglevel','error','-y','-f','rawvideo','-pix_fmt','rgb24','-s','1344x756','-r','50','-i','-','-an','-c:v','libx264','-threads','5','-preset','veryfast','-crf','14','-pix_fmt','yuv420p','-g','100',str(path)],stdin=subprocess.PIPE)
    for t in range(start,end+1):
        scene=frame(r,i,t)
        if t in (317,609,694,719,1145) and name!="run2":scene.save(dest/f'{name}-{t}.png')
        data=scene.tobytes()
        for _ in range(slow):proc.stdin.write(data)
    proc.stdin.close()
    assert proc.wait()==0

if __name__=='__main__':
    from concurrent.futures import ProcessPoolExecutor
    with ProcessPoolExecutor(4) as pool:list(pool.map(render,range(len(chapters))))
    meta=';FFMETADATA1\ntitle=Lotus • Italie • Amiga et Neo Geo 0.8.22\n'
    tick=0
    for name,start,end,slow,title,_ in chapters:
        stop=tick+(end-start+1)*slow
        meta+=f'[CHAPTER]\nTIMEBASE=1/50\nSTART={tick}\nEND={stop}\ntitle={title}\n'
        tick=stop
    (dest/'list.txt').write_text(''.join(f"file 'part{i}.mp4'\n" for i in range(len(chapters))))
    (dest/'chapters.txt').write_text(meta)
    subprocess.run(['ffmpeg','-loglevel','error','-y','-f','concat','-i',str(dest/'list.txt'),'-i',str(dest/'chapters.txt'),'-map','0:v','-map_metadata','1','-map_chapters','1','-c','copy','-movflags','+faststart',str(dest/'Lotus-0.8.22-Amiga-NeoGeo.mp4')],check=True)
    print(tick,'frames')
