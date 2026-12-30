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
 if state[0]==1 and (n%6==0 or 'dense' in sys.argv):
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
def snap(name):
 b=C.string_at(pic,320*224*4)
 def chunk(n,v):return struct.pack('>I',len(v))+n+v+struct.pack('>I',zlib.crc32(n+v))
 u=bytearray(320*224*3);u[::3]=b[2::4];u[1::3]=b[1::4];u[2::3]=b[0::4]
 s=b''.join(b'\0'+u[y:y+960]for y in range(0,len(u),960))
 z=b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',320,224,8,2,0,0,0))+chunk(b'IDAT',zlib.compress(s,9))+chunk(b'IEND',b'')
 Path('target/neo',name+'.png').write_bytes(z)
 print(n,name,state,me,d.errors25(),flush=True)
def go(n,cmd=0,start=0):
 for _ in range(n):tick(cmd,start)
for i in range(800):
 tick(0,2 if i%139<5 and i<640 else 1 if 410<i<650 and i%109<5 else 0)
 if state[2]==1 and state[0]==0 and i>10:break
go(14);snap("title")
def press(k):
 go(6,k);go(6)
def active():
 return bool(C.c_uint16.from_address(d.vram()+0x10402).value)
def bot(p,x):
 return 16|(4 if p[1]>x+7 else 8 if p[1]<x-7 else 0)
if 'capture' in sys.argv:
 with open('target/neo/demo.bgra','wb') as record:
  go(80)
  press(16)
  for t in range(1070):
   tick(bot(me,-8)|(64 if t in (540,541,542,690,691,692,820,821,822,950,951,952) else 0))
  record=None
  press(128);press(32);press(32)
  for _ in range(3):press(8)
  press(16);go(65,0x1010)
  assert state[:3]==(1,3,2)
 with open('target/neo/demo.bgra','ab') as record:
  for t in range(950):tick(bot(me,-45)|((bot(peer,44)|(64 if 615<=t<620 else 0))<<8))
 sys.exit(0)
pair='duo' in sys.argv
if pair:press(32)
press(64);assert state[0]==2
snap('credits')
press(16);assert state[0]==0
press(128);assert state[0]==3
press(16);assert state[0]==0
press(4);assert state[1]==32
press(8);assert state[1]==0
if pair and 'full' not in sys.argv:
 for _ in range(3):press(8)
press(16)
assert state[0]==1 and state[2]==1+int(pair)
snap('twins' if pair else 'grid')
assert (me[:2],peer[:2])==((0,-41),(1,41)),(me,peer)
for trial in range(33 if 'full' in sys.argv else 1):
 assert state[1]==(3 if pair and 'full' not in sys.argv else trial)
 if trial==0:
  go(240,16)
  press(128);saved=me
  go(17,16);assert me==saved and state[7]==1
  press(128);assert state[7]==0
  for i,name in enumerate(['chase','high','hood','cockpit','retro']):
   go(14,bot(me,0));snap(('two-' if pair else 'solo-')+name)
   assert me[4]==i
   go(6,80);go(6,16)
  assert me[4]==0
  go(10,32)
  assert me[6]==20
 pages=[]
 prev=active()
 for frame in range(4500):
  if me[7] and (not pair or peer[7]):break
  tick(bot(me,-44 if pair else -5)|(64 if pair and frame%450<5 else 0)|((bot(peer,44)|(64 if frame%340<6 else 0))<<8 if pair else 0))
  now=active();pages.append(int(now!=prev));prev=now
  assert state[0]==1 and me[2]<=230 and abs(me[1])<=130,(state,me,n)
  if frame==195 and trial in [0,3,7,24,32]:snap(('duel' if pair else 'race')+str(state[1]+1))
 else:raise AssertionError((state,me,peer))
 go(14)
 assert 1<=me[7]<=20 and me[0]>=16384 and (not pair or peer[0]>=16384)
 fps=12000000/202752
 rate=round(fps*sum(pages)/len(pages),3)
 low=min(sum(pages[i:i+60]) for i in range(0,len(pages)-59,60))
 print('OK',state[1]+1,frame,'place',me[7],'peak',peak,'flips',sum(pages),'fps',rate,'min60',low,flush=True)
 if trial==0:snap('finish2' if pair else 'finish')
 assert peak<=96,peak
 if pair and ('full' not in sys.argv or trial==32):press(32);assert state[0]==0
 else:press(16);assert state[1]==(trial+1)%33 and state[0]==1
print('SUCCESS',n,peak)
