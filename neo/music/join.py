"""Link Tracker68 Studio 0.3 Instruments projects into the fixed YM2610 banks."""
from pathlib import Path
import tempfile,sys,struct,io,json,zipfile
here=Path(__file__).resolve().parent
sys.path.insert(0,str(Path(sys.argv[1]).resolve()/'core'))
from studio import studio,call
def word(buf,i):return struct.unpack_from('<H',buf,i)[0]
def shift(buf,i,v):struct.pack_into('<H',buf,i,word(buf,i)+v)

samples=bytearray()
streams=bytearray()
index=bytearray()
rules=[]
entries=[]
for name in ['Turbo-Injection','Midnight-Express']:
 p=json.loads((here/(name+'.trk68')).read_text())
 data=studio(dict(mode='build',project=p,profile='instruments',compact=True))[0]
 with zipfile.ZipFile(io.BytesIO(data)) as z:
  info=json.loads(z.read('audio68.json'))
  seq=bytearray(z.read('instruments.bin'))
  idx=bytearray(z.read('segments.bin'))
  v=z.read('music.v1')[:info['bytes']]
 base=len(rules)
 assert len(index)==base*8 and len(samples)%256==0
 entries.append(base)
 print(name,'section',base,'V1',len(v),'M1 table',len(seq))
 for row in info['rules']:
  rules.append([x if x in (998,999) else x+base for x in row])
 # Relocate the ADPCM descriptor pages, then the pointer operands of each unique stream.
 end=4*(info['soundsA']+info['soundsB'])
 for i in range(0,end,2):shift(seq,i,len(samples)//256)
 starts=set()
 for i in range(0,len(idx),8):
  starts.add(word(idx,i)-0x1400)
  shift(idx,i,len(streams))
 def relocate(pos):
  addr=word(seq,pos)-0x1400
  assert 0<=addr<end and addr%4==0
  shift(seq,pos,len(streams))
 i=end
 while i<len(seq):
  starts.remove(i)
  while seq[i]:
   mask=seq[i+1];i+=2
   for c in range(6):
    if mask & (1<<c):relocate(i);i+=3
   if mask>>6==2:relocate(i)
   i+=[0,1,6,3][mask>>6]
  i+=1
 assert not starts and len(info['rules'])*8==len(idx)+8
 samples+=v;streams+=seq;index+=idx+bytes(8)
assert len(samples)<=1048576 and len(streams)<=0x5400 and len(index)<=960
with tempfile.TemporaryDirectory() as root:
 d=Path(root)
 (d/'parts.pcm').write_bytes(b'')
 (d/'rules.txt').write_text('\n'.join(' '.join(map(str,row)) for row in rules))
 call('sections',d)
 (here/'markers.bin').write_bytes((d/'markers.bin').read_bytes())
(here/'music.v1').write_bytes(samples)
(here/'segments.bin').write_bytes(index)
(here/'instruments.bin').write_bytes(streams)
(here/'songs.inc').write_text('night_entry equ '+str(entries[1]*8)+'\n')
