"""Set a reproducible grid, then let the cartridge run from the pads."""
import sys,csv
from pathlib import Path
exec(Path("neo/meter.py").read_text().split("pair='duo'")[0])
duo='duo' in sys.argv
view=int(sys.argv[1])
if duo:press(32)
press(16)
grid=bytearray()
for i in range(20):
 z,x,v,finish=(0,-41,179,0) if not i else (48,41,143,0) if i==1 else (2900+i*100,0,0,1)
 grid+=struct.pack('>Hhhh4H',z,x,v,0,view if i<2 else 0,0,0,finish)
C.memmove(d.workram()+ram_base+16,bytes(grid),320)
while state[3]<146:tick()
name='pass-'+('duo' if duo else 'solo')+str(view)
with open('target/neo/'+name+'.bgra','wb') as out,open('target/neo/'+name+'.csv','w') as f:
 rows=csv.writer(f)
 rows.writerow(['frame','time','gap','x1','x2','columns'])
 for t in range(85):
  tick(16)
  out.write(C.string_at(pic,320*224*4))
  v=(C.c_uint16*65536).from_address(d.vram())
  a=1 if page() else 189
  cols=sum((v[i*64+1]>>8)==9 and v[0x8200+i]&63>0 for i in range(a+63,a+(94 if duo else 106)))
  gap=peer[0]-me[0]
  rows.writerow([t,state[3],gap,me[1],peer[1],cols])
  if 'check' in sys.argv and -16<=gap<=0:assert cols>0,(t,gap,cols)
 assert gap< -44 and peak<=96
 print(name,peak,me[0],peer[0])
