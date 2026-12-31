"""One starting grid and one steering policy. Only the braking point changes."""
from pathlib import Path
import csv,sys
exec(Path("neo/meter.py").read_text().split("pair='duo'")[0])
mode=sys.argv[1]
press(16)
grid=bytearray()
for i in range(20):
 z,x,v,finish=(620,-41,212,0) if not i else (3400+i*100,0,0,1)
 grid+=struct.pack('>Hhhh4H',z,x,v,0,0,0,0,finish)
C.memmove(d.workram()+ram_base+16,bytes(grid),320)
while state[3]<146:tick()
rows=[]
root=Path("target/neo")/('turn-'+mode)
with root.with_suffix('.bgra').open('wb') as out:
 for t in range(290):
  cmd=bot(me,-41)
  if mode=='brake' and me[0]<1570:cmd=(cmd&12)|32
  if mode=='neutral':cmd=16
  tick(cmd)
  rows.append([t,state[3],cmd,me[0],me[1],me[2],me[3]])
  out.write(C.string_at(pic,320*224*4))
with root.with_suffix('.csv').open('w') as f:
 w=csv.writer(f);w.writerow(['frame','time','buttons','z','x','speed','steer']);w.writerows(rows)
print(mode,'entry',next(r for r in rows if r[3]>=1600),'furthest',max(rows,key=lambda r:abs(r[4])),'offroad',sum(abs(r[4])>108 for r in rows),'end',rows[-1])
