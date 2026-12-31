"""Weighted performance of SCB page presentations, not the video encoder."""
import csv
from pathlib import Path
out=Path('mesures')
with (out/'fps.csv').open('w') as f:
 w=csv.writer(f)
 w.writerow(['mode','course','pages','refreshes','fps','min_pages_60','peak_sprites'])
 for name in ['solo','duo','duo-cockpit']:
  text=(out/(name+'.log')).read_text()
  assert 'SUCCESS' in text
  rows=[r.split() for r in text.splitlines() if r.startswith('OK ')]
  assert len(rows)==33
  for r in rows:w.writerow([name,r[1],r[8],r[2],r[10],r[12],r[6]])
  a=sum(int(r[8]) for r in rows)
  b=sum(int(r[2]) for r in rows)
  print(name,a,b,round(a/b*15625/264,4),min(float(r[10]) for r in rows),min(int(r[12]) for r in rows),max(int(r[6]) for r in rows))
