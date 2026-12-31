"""On the starting grid, verify adaptive loops with both engine channels running."""
import sys,json,ctypes as C
from pathlib import Path
exec(Path('neo/meter.py').read_text().split("pair='duo'")[0])
d.geo_z80_ram_ptr.restype=C.c_void_p
d.audio25.restype=C.c_void_p
def ram():return C.string_at(d.geo_z80_ram_ptr(),0x121)
night='night' in sys.argv
if night:
 for _ in range(9):press(4)
press(32)
name='Midnight-Express' if night else 'Turbo-Injection'
p=json.loads(Path('neo/music',name+'.trk68').read_text())
press(16)
hz=15625/264
observed=[]
for i in range(9300):
 tick(0)
 z=ram()
 assert state[0]==1 and state[2]==2 and z[1] and z[260] and z[276],(i,state,z[:6])
 section=z[3]//8-1-(14 if night else 0)
 if not observed or observed[-1][1]!=section:observed.append((i,section))
 for a in (257,273):assert z[a]<=216
# Test default cycles against the projects, independently of the linker's offsets.
counters={}
for (a,idx),(b,j) in zip(observed,observed[1:]):
 rule=p['marks'][idx+1]['rules'].get('default')
 expected=idx+1
 if rule:
  n=counters.get(idx,0)
  expected=next(k for k,m in enumerate(p['marks']) if m['id']==rule[n%len(rule)])
  counters[idx]=n+1
 assert j==expected,(observed,idx,j,expected)
assert len(counters)>=3
print(name,len(observed),observed,flush=True)
press(128);go(40)
assert state[7] and ram()[1]==0
def quiet():
 samples=C.cast(d.audio25(),C.POINTER(C.c_int16))
 assert max(map(abs,samples[:d.count25()]))<3
quiet()
old=ram()[3:5];go(40);assert ram()[3:5]==old
press(128);go(22,0x1010)
assert ram()[1] and ram()[260] and ram()[276] and ram()[3:5]!=old
press(128);press(32);go(22);quiet()
assert state[0]==0 and not ram()[1]
print('PASS cycles, pause, resume, menu',flush=True)
