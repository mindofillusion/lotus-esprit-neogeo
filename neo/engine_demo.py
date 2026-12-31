"""Build a listening copy of the two Geolith captures, with pedal and RPM targets.
The footer is outside the 320x224 game. Audio comes exclusively from audio25.
"""
import csv
from pathlib import Path
import subprocess
import sys

HEADER = """[Script Info]
ScriptType: v4.00+
PlayResX: 1280
PlayResY: 1024
ScaledBorderAndShadow: yes
[V4+ Styles]
Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding
Style: Meter,DejaVu Sans Mono,27,&H00FFFFFF,&H00FFFFFF,&H00000000,&H00000000,-1,0,0,0,100,100,0,0,1,0,0,7,0,0,0,1
[Events]
Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text
"""


def clock(frame):
    centis = round(frame * 26400 / 15625)
    return f'0:{centis//6000:02}:{centis//100%60:02}.{centis%100:02}'


def footer(t, frames, duo, row):
    start, end = clock(t), clock(t+frames)
    prefix = f'Dialogue: 0,{start},{end},Meter,,0,0,0,,'
    def label(x,y,size,color,content):
        return prefix + rf'{{\pos({x},{y})\fs{size}\c&H{color}&}}{content}' + '\n'
    def rect(x,y,width,height,color):
        return label(x,y,1,color,r'{\p1}m 0 0 l %d 0 %d %d 0 %d'%(width,width,height,height))
    out = rect(0,896,1280,2,'383027')
    for i in range(1,3 if duo else 2):
        speed, keys = row[f'speed{i}'],row[f'key{i}']
        gear = sum(speed>=limit for limit in (66,104,142,180))
        active = row['page']==1 and not row['pause']
        gas = keys&48==16
        target = max(1080,round(speed*7000/(70,115,170,228,287)[gear]))
        if gas and speed<27:
            target = max(target,1700+37*speed)
        if row['time']<150 and gas:
            target = 2720
        if not active:
            target = 0
        status = ('PAUSE' if row['pause'] and row['page']==1 else 'MENU') if not active else (
            'FREIN' if keys&32 else 'GAZ' if gas else 'LEVER DE PIED' if speed else 'RALENTI')
        accent = '5ED4FF' if i==1 else 'FBD565'
        base = 640*(i-1)
        title = ('J1   GAUCHE' if i==1 else 'J2   DROITE') if duo else 'SOLO   •   LOTUS ESPRIT TURBO SE'
        out += label(base+32,913,22,accent,title)
        width = 576 if duo else 1216
        if not duo:
            out += label(1022,913,22,'CBB89C','NEO GEO  /  YM2610')
        caption = f'{gear+1}   {target:4d} tr/min' if active else '–      – tr/min'
        out += label(base+32,943,30,'F9F5EC',('R. ' if duo else 'RAPPORT ')+caption)
        out += label(base+width+32-len(status)*15,945,28,accent,status)
        out += rect(base+32,993,width,8,'423426')
        if target:
            out += rect(base+32,993,round(target*width/7000),8,accent)
    return out


def main():
    folder = Path('target/neo')
    output = Path(sys.argv[1]).resolve()
    output.mkdir(exist_ok=True,parents=True)
    t = 0
    with (folder/'engine.ass').open('w',encoding='utf8') as sub:
        sub.write(HEADER)
        for mode in ('solo','duo'):
            with (folder/f'motor-{mode}.csv').open() as stream:
                rows = list(csv.DictReader(stream))
            for f in range(0,len(rows),4):
                frames = min(4,len(rows)-f)
                sub.write(footer(t,frames,mode=='duo',{k:int(v) for k,v in rows[f].items()}))
                t += frames
    subprocess.run([
        'ffmpeg','-loglevel','error','-y','-f','rawvideo','-s','320x224',
        '-pix_fmt','bgra','-framerate','15625/264','-i','concat:motor-solo.bgra|motor-duo.bgra',
        '-f','s16le','-ar','55556','-ac','2','-i','concat:motor-solo.s16|motor-duo.s16',
        '-vf','scale=1280:896:flags=neighbor,pad=1280:1024:0:0:color=0x0B111A,ass=engine.ass,format=yuv420p',
        '-af','volume=8dB','-ar','48000','-c:a','aac','-b:a','224k',
        '-c:v','libx264','-threads','6','-preset','veryfast','-crf','15','-movflags','+faststart',
        output/'Lotus-0.8.15-YM2610.mp4',
        '-map','1:a','-ar','48000','-c:a','pcm_s16le',output/'Lotus-0.8.15-YM2610.wav',
    ],cwd=folder,check=True)


if __name__ == '__main__':
    main()
