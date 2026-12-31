"""Holding the gas alone no longer triggers an artificial stop at the edge."""
from pathlib import Path
import sys
exec(Path("neo/meter.py").read_text().split("pair='duo'")[0])
track = int(sys.argv[1])-1
assert 0 <= track < 33
for _ in range(track if track<17 else 33-track):
    press(8 if track<17 else 4)
press(16)
assert state[1]==track
outside=0
for f in range(5000):
    tick(16)
    if abs(me[1])>108 and me[2]>0:
        outside+=1
    if me[7] or outside>=200:
        break
print(track+1, 'A',f,'z',me[0],'x',me[1],'speed',me[2],'place',me[7],'off',outside)
if 'check' in sys.argv:
    assert outside>=200 or me[7]
