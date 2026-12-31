import ctypes as C,struct,zlib,os,sys
from pathlib import Path
cart=bytearray(Path("target/neo/Lotus-the-tribute.neo").read_bytes())
d=C.CDLL(os.environ.get("GEO_CORE","./core.so"))
bios=Path(os.environ["IR68_KIT"],"bios","neogeo.zip").read_bytes()
d.boot.argtypes=[C.c_void_p,C.c_size_t,C.c_char_p,C.c_size_t,C.c_int]
for name in ['step','workram','vram']:getattr(d,name).restype=C.c_void_p
d.set_region25(0)
assert d.boot((C.c_uint8*len(cart)).from_buffer(cart),len(cart),bios,len(bios),1)==1
d.board(0)
record=None
n=0
peak=0
ram_base=int(Path('target/neo/state.txt').read_text())
def tick(j=0,k=0):
 global n,pic,state,me,peer,peak
 n+=1;pic=d.step(j,k)+16*320*4
 raw=C.string_at(d.workram()+ram_base,48)
 state=struct.unpack('>8H',raw[:16])
 me=struct.unpack('>Hhhh4H',raw[16:32])
 peer=struct.unpack('>Hhhh4H',raw[32:])
 if state[0]==1:
  span=[0]*225
  head=0
  for a in struct.unpack('<381H',C.string_at(d.vram()+0x10400,762)):
   if a&64:a=head
   else:head=a
   if not a&63:continue
   y=(504-(a>>7))&511
   if y>=320:y-=512
   e=y+16*(a&63)
   if e>0 and y<224:
    span[max(0,y)]+=1;span[min(224,e)]-=1
  now=0
  for x in span:
   now+=x;peak=max(peak,now)
 assert d.errors25()==0,(n,state,me)
 if record is not None:record.write(C.string_at(pic,320*224*4))
def go(n,cmd=0,start=0):
 for _ in range(n):tick(cmd,start)
def page():
 return int(C.c_uint16.from_address(d.vram()+0x10402).value!=0)
for i in range(800):
 tick(0,2 if i%139<5 and i<640 else 1 if 410<i<650 and i%109<5 else 0)
 if state[2]==1 and state[0]==0 and i>10:break
go(14)
def press(k):
 go(6,k);go(6)
def bot(p,x):
 return 16|(4 if p[1]>x+7 else 8 if p[1]<x-7 else 0)
pair='duo' in sys.argv
if pair:press(32)
press(16)
prev=page()
# Compare real SCB1 tile addresses and SCB4 positions on the visible page.
def word(at):
 return C.c_uint16.from_address(d.vram()+2*at).value
def left(i,base,pitch):
 x=word(0x8400+i)>>7
 tile=word(i*64)+((word(i*64+1)&0xf0)<<12)
 assert (tile-base)%pitch==0
 return ((tile-base)//pitch)*16+((-x)&511)
def planes(i):
 low=(word(0x8200+i)&63)==5
 a=left(i,skybase+2*int(low),7)
 b=left(i+42,ridgebase,2)
 assert 0<=b<960 and abs(a*3-b)<=1,(a,b,i,n)
 return a,b
def constant(file,key):
 return int(Path('target/neo',file).read_text().split('const '+key+':u32=')[1].split(';')[0])
skybase=constant('tiles.rs','SKIES')-constant('layout.rs','SAVED')
ridgebase=constant('layout.rs','RIDGES')
samples_seen=set()
independent=0
total=0
hz=12000000/202752
launch='launch' in sys.argv
for mode in range(6):
 counts=[]
 start=state[3]
 for t in range(300):
  a=0 if mode==0 and not launch else bot(me,-44 if pair else -6)
  b=0 if not pair or (mode==0 and not launch) else bot(peer,44)
  if mode>1 and t<6:a|=64;b|=64
  tick(a|(b<<8))
  current=page()
  if current!=prev:
   i=1 if current else 189
   layer=planes(i)
   samples_seen.add(layer)
   if pair:independent+=int(planes(i+94)!=layer)
  counts.append(int(prev!=current));prev=current
 assert me[4]==max(0,mode-1)%3,(state,me)
 samples=[sum(counts[i:i+60]) for i in range(0,300,60)]
 total+=sum(counts)
 print('duo' if pair else 'solo',mode,sum(counts),samples,'steps',state[3]-start,'peak',peak,'fps',round(sum(counts)*hz/300,3),flush=True)
 assert peak<=96
assert len(samples_seen)>30 and (not pair or independent>0)
print('flips',total,'vblanks',1800,'fps',round(total*hz/1800,3),'sky/ridge positions',len(samples_seen),'different views',independent)
