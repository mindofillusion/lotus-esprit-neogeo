"""Capture actual MVS video, PCM, page flips and Z80 telemetry with pad input only."""
from pathlib import Path
import math,csv,sys
# Share the exact boot procedure, state decoding and page counter of the MVS test.
exec(Path('neo/meter.py').read_text().split("pair='duo'")[0])
for f in ['audio25','geo_z80_ram_ptr']:getattr(d,f).restype=C.c_void_p
duo='duo' in sys.argv
night='night' in sys.argv
slug=('night' if night else 'day')+('-duo' if duo else '-solo')
folder=Path('target/neo')
def ram():return C.string_at(d.geo_z80_ram_ptr(),0x121)
if duo:press(32)
if night:
 for _ in range(9):press(4)
assert state[:3]==(0,24 if night else 0,1+duo)
prev=page()
rows=[]
hz=12000000/202752
frames=2250
with (folder/(slug+'.bgra')).open('wb') as video,(folder/(slug+'.s16')).open('wb') as sound:
 for t in range(frames):
  a=bot(me,-44 if duo else -6)
  b=bot(peer,44) if duo else 0
  if t==0:a=16
  elif t<41 or 104<t<142:a=0
  if t<84 and duo:b=0
  if 820<t<852:a=0
  if 1070<t<1100:a=32
  if 1560<t<1595:a=0
  if 1830<t<1860:a=32
  if duo and (676<t<715 or 1450<t<1500 or 2030<t<2060):b=32
  # Different shifts on each pad, held long enough for an edge.
  if any(k<=t<k+5 for k in (403,665,958,1395,1745)):a|=64
  if duo and any(k<=t<k+5 for k in (325,598,844,1266,1606)):b|=64
  tick(a|(b<<8))
  video.write(C.string_at(pic,320*224*4))
  words=d.count25()
  sound.write(C.string_at(d.audio25(),words*2))
  z=ram()
  sec=(z[2]*256+z[3])//8-1
  current=page()
  rows.append([t,state[0],state[3],int(prev!=current),me[2],peer[2],me[4],peer[4],a,b,words,z[1],sec,z[4],int.from_bytes(z[59:61],'little'),z[260],z[276],z[257],z[273]])
  prev=current
  if t>10:assert state[0]==1 and me[7]==0,(t,state,me)
with (folder/(slug+'.csv')).open('w') as f:
 w=csv.writer(f);w.writerow('frame page time flip speed1 speed2 view1 view2 pad1 pad2 words music section remain cursor fm1 fm2 rev1 rev2'.split());w.writerows(rows)
print(slug,'peak sprites',peak,'frames',frames,'flips',sum(x[3] for x in rows),'fps',hz*sum(x[3] for x in rows)/frames)
print([(r[0],r[12]) for i,r in enumerate(rows) if not i or rows[i-1][12]!=r[12]][:22])
print('sound states',set((x[11],x[15],x[16]) for x in rows[20:]),'max speeds',max(x[4] for x in rows),max(x[5] for x in rows))
assert all(x[11] and x[15] and bool(x[16])==duo and (x[12]>=14)==night for x in rows[20:])
