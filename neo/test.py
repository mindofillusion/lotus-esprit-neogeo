import ctypes as C,struct,zlib,os,sys
from pathlib import Path
cart=bytearray(Path("target/neo/Lotus-the-tribute.neo").read_bytes())
# A dynamometer has no bends. Replace only the physics track on the in-memory
# test cartridge, before boot. Campaign tests and captures keep the real ROM.
if 'dyno' in sys.argv:
 table=Path("target/neo/physics.bin").read_bytes()
 wire=bytearray(table)
 wire[::2],wire[1::2]=table[1::2],table[::2]
 assert cart.count(wire)==1
 at=cart.index(wire)
 cart[at+2:at+514]=bytes(512)
d=C.CDLL(os.environ.get("GEO_CORE","./core.so"))
bios=Path(os.environ["IR68_KIT"],"bios","neogeo.zip").read_bytes()
d.boot.argtypes=[C.c_void_p,C.c_size_t,C.c_char_p,C.c_size_t,C.c_int]
for name in ['step','workram','vram']:getattr(d,name).restype=C.c_void_p
d.set_region25(0)
assert d.boot((C.c_uint8*len(cart)).from_buffer(cart),len(cart),bios,len(bios),1)==1
d.board(0)
record=None
fleet=open('target/neo/'+os.environ['FLEET']+'.bin','wb') if 'FLEET' in os.environ else None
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
 if record is not None:
  record.write(C.string_at(pic,320*224*4))
 # The MC68000 can be partway through a tick when the video interrupt arrives.
 if fleet and state[0]==1 and state[3]>=150 and not C.string_at(d.workram()+ram_base+336,2)[1]:
  fleet.write(C.string_at(d.workram()+ram_base+16,20*16))
def snap(name):
 if "LOTUS_TRIAL" in os.environ:return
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
if 'steering' in sys.argv:
 # Fix only the starting grid and cameras. From the countdown on, drive
 # through the pads. Compare all cars when the sampled tick is complete.
 duo='duo' in sys.argv
 if duo:press(32)
 root=Path('target/neo')
 inputs={'edges':(0,128,0,0),'rear':(0,184,153,92),
         'side':(-104,118,8,118)}
 for case,(start_x,speed,lead,other_speed) in inputs.items():
  expected={}
  for view in (0,2):
   press(16)
   assert state[0]==1 and state[2]==1+int(duo)
   grid=bytearray()
   for i in range(20):
    z,x,v,finished=(0,start_x,speed,0) if i==0 else (
       (lead,0,other_speed,0) if i==1 and lead else (3000+i*110,0,0,1))
    if i==1 and duo and not lead:z,x,v,finished=600,0,128,0
    grid.extend(struct.pack('>Hhhh4H',z,x,v,0,view if i<=1 else 0,0,0,finished))
   C.memmove(d.workram()+ram_base+16,bytes(grid),len(grid))
   while state[3]<148:tick()
   trace={}
   steering=set()
   stem=case+('-duo' if duo else '-solo')+str(view)
   with (root/(stem+'.bgra')).open('wb') if 'video' in sys.argv else open(os.devnull,'wb') as stream:
    if 'video' in sys.argv:record=stream
    for frame in range(450 if case=='edges' else 90):
     direction=0
     if case=='edges':
      if frame<66 or 392<=frame<440:direction=4
      elif 80<=frame<380:direction=8
     if case=='side' and 4<=frame<34:direction=8
     opposite={0:0,4:8,8:4}[direction]
     key2=16|opposite if duo else 0
     tick(16|direction|(key2<<8))
     assert state[0]==1 and me[4]==view and abs(me[1])<=130
     steering.add(me[3])
     if view==2 and case=='edges' and frame in (18,44,51,78,120,133,182):snap(stem+'-'+str(frame))
     if C.string_at(d.workram()+ram_base+336,2)[1]:continue
     cars=list(struct.iter_unpack('>Hhhh4H',C.string_at(d.workram()+ram_base+16,320)))
     key=state[3]
     physical=[c[:4]+c[5:] for c in cars]
     if view==0:expected[key]=physical
     else:assert expected[key]==physical,(case,key,expected[key][:2],physical[:2])
     trace[key]=(me,peer)
    record=None
   if view==2:assert trace.keys()==expected.keys()
   rows=list(trace.values())
   if case=='edges':
    assert steering==set(range(-4,5))
    assert min(p[1] for p,_ in rows)==-130 and max(p[1] for p,_ in rows)==130
    for sign in (-1,1):
     crossing=next(i for i,(p,_) in enumerate(rows) if p[1]*sign>108)
     assert rows[crossing+1][0][2]<rows[crossing][0][2]
    print(stem,len(trace),'snapshots, both verges',flush=True)
   else:
    hit=next((k for k,(p,q) in trace.items() if p[5]),None)
    assert hit,(stem,rows[:18])
    p,q=trace[hit]
    print(stem,len(trace),'snapshots, contact',hit,p,q,flush=True)
    if case=='rear':assert q[0]-p[0]==48
    else:assert abs(q[0]-p[0])<48
   press(128);press(32)
   assert state[0]==0
 print('PASS: identical trajectories, speeds, steering and contacts',peak)
 sys.exit(0)
if 'windscreen' in sys.argv:
 d.audio25.restype=C.c_void_p
 duo='duo' in sys.argv
 if duo:press(32)
 if 'dark' in sys.argv:
  for _ in range(9):press(4)
 press(16)
 for _ in range(1):press(0x4040 if duo else 64)
 if duo:press(0x4000)
 while state[3]<170:tick(0x1010 if duo else 16)
 prefix=('night' if 'dark' in sys.argv else 'day')+('-duo' if duo else '-solo')
 path=Path('target/neo',prefix)
 with path.with_suffix('.bgra').open('wb') as stream,path.with_suffix('.s16').open('wb') as sound:
  record=stream
  for t in range(600 if duo else 840):
   a=bot(me,-44 if duo else -6)
   b=bot(peer,44) if duo else 0
   if t==420 and not duo:a|=64
   if t==300 and duo:a|=64;b|=64
   tick(a|b<<8)
   sound.write(C.string_at(d.audio25(),d.count25()*2))
   if t in (40,120,190,265,330,401,490,546,630,760,820):
    snap(prefix+'-'+str(t))
  record=None
 assert peak<=96
 print('peak',peak)
 sys.exit(0)
if 'forward' in sys.argv:
 # Hold the same grid through the countdown to compare J1 and solo.
 pair='duo' in sys.argv
 if pair:press(32)
 if 'dark' in sys.argv:
  for _ in range(9):press(4)
 press(16)
 profiles=Path('target/neo/profile.bin').read_bytes()
 for view,name in ((1,'bonnet'),(2,'panel')):
  for case,grade in enumerate((0,-8,8)):
   course=profiles[state[1]*4096:][:4096]
   z=min(range(1024),key=lambda j:abs(struct.unpack_from('b',course,j*4+1)[0]-grade))*8
   grid=bytearray()
   for i in range(20):
    dz,x={0:(0,0),1:(65,76),2:(145,-64),3:(282,15)}.get(i,(1100+80*i,0))
    grid.extend(struct.pack('>Hhhh4H',z+dz,x,[138,68,181][case],0,view,0,0,0))
   C.memmove(d.workram()+ram_base+16,bytes(grid),len(grid))
   go(7)
   assert me[4]==view and state[3]<150
   key=name+('-night' if 'dark' in sys.argv else '-day')+str(case)
   snap(key+('-duo' if pair else '-solo'))
   # Exclude HUD and countdown lettering. Compare raw BGRA before PNG encoding.
   visible=C.string_at(pic+16*1280,24*1280)+C.string_at(pic+48*1280,32*1280)
   path=Path('target/neo',key+'.raw')
   if pair:assert path.read_bytes()==visible,key
   else:path.write_bytes(visible)
 if 'dark' in sys.argv:
  def constant(file,key):
   return int(Path('target/neo',file).read_text().split('const '+key+':u32=')[1].split(';')[0])
  start=constant('tiles.rs','DASH_LIGHTS')-constant('layout.rs','SAVED')
  def word(at):
   return C.c_uint16.from_address(d.vram()+at*2).value
  for pose in range(9):
   C.memmove(d.workram()+ram_base+16+6,struct.pack('>hH',pose-4,2),4)
   go(5)
   assert state[3]<150
   ridge=(1 if active() else 189)+42
   for col in range(21):
    at=(ridge+col)*64+4
    code=word(at)+((word(at+1)&0xf0)<<12)
    phase,offset=divmod(code-start,42)
    assert 0<=phase<432 and phase//16%9==pose and offset==col*2
    assert word(at+1)>>8==232 and word(at+2)==word(at)+1
  print('Verified 9 steering angles across all 21 columns')
 sys.exit(0)
if 'dyno' in sys.argv:
 # Clear the road before the start. Only normal pad input after the countdown.
 press(16)
 for i in range(1,20):
  C.memmove(d.workram()+ram_base+16+16*i+14,b'\0\1',2)
 targets=[66,100,104,142,180,200,230]
 for _ in range(2100):
  tick(16)
  assert state[0]==1 and abs(me[1])<=108 and not me[7],(state,me)
  if me[2]>=targets[0]:
   target=targets.pop(0)
   ticks=state[3]-149
   print(target,ticks,ticks/50,me)

   if not targets:break
 assert not targets
 coast=me[2]
 go(24)
 assert 220<me[2]<coast
 coast=me[2]
 go(24,32)
 assert me[2]<coast-10
 print('Coast then brake',coast,me[2])
 sys.exit(0)
if 'motor' in sys.argv:
 # Raw Geolith audio: count25 is the number of interleaved signed words.
 import array
 d.audio25.restype=C.c_void_p
 duo='duo' in sys.argv
 path=Path('target/neo', 'motor-duo' if duo else 'motor-solo')
 if duo:press(32)
 assert state[2]==1+int(duo)
 data=array.array('h')
 speeds=[]
 def step_sound(j=0,k=0):
  # Geolith packs the two pads in the low/high byte of its first argument.
  tick(j | (k << 8))
  n=d.count25()
  assert n>0 and not n%2
  data.frombytes(C.string_at(d.audio25(),n*2))
  speeds.append((state[0],state[3],state[7],me[2],peer[2],j,k,n))
 def window(frames,keys=0):
  start=len(data)
  for _ in range(frames):step_sound(keys)
  return max(map(abs,data[start+(len(data)-start)//2:]))
 with path.with_suffix('.bgra').open('wb') if 'video' in sys.argv else open(os.devnull,'wb') as stream:
  if 'video' in sys.argv:record=stream
  menu=window(22)
  step_sound(16)
  for t in range(1680):
   a=bot(me,-44 if duo else -6)
   b=bot(peer,44) if duo else 0
   if t<66 or 115<=t<156:a=0
   if 60<=t<131 and duo:b=0
   if 900<=t<963:a=32
   if 660<=t<715:a=0
   if 1340<=t<1390:a=32
   if duo and 1080<=t<1140:b=32
   if t in (316,685,1090,1400):a|=64
   step_sound(a,b)
  step_sound(128)
  pause=window(35)
  assert state[7]==1
  step_sound(32)
  back=window(25)
  assert state[0]==0
  record=None
 path.with_suffix('.s16').write_bytes(data.tobytes())
 path.with_suffix('.csv').write_text('page,time,pause,speed1,speed2,key1,key2,words\n'+''.join(','.join(map(str,s))+'\n' for s in speeds))
 peak=max(map(abs,data))
 spread=max(abs(l-r) for l,r in zip(data[::2],data[1::2]))
 print(path,'frames',len(speeds),'samples',len(data)//2,'peak',peak,'L-R',spread,'silence',menu,pause,back,'max km/h',max(x[3] for x in speeds))
 assert menu<=2 and pause<=2 and back<=2
 assert 500<peak<32767 and spread>0  # music is stereo in both modes
 assert max(x[3] for x in speeds)>=140
 if duo:assert max(x[4] for x in speeds)>=140
 sys.exit(0)
def check_lamps():
 # Decode the displayed player strip and the lamp strip independently.
 # Comparing against LOTUS.cars here would be one back page too early.
 def constant(file,key):
  return int(Path('target/neo',file).read_text().split('const '+key+':u32=')[1].split(';')[0])
 base=constant('tiles.rs','BEAMS')-constant('layout.rs','SAVED')
 dashboard=constant('tiles.rs','DASH_LIGHTS')-constant('layout.rs','SAVED')
 records=Path('target/neo/columns.bin').read_bytes()
 seen=[set(),set()]
 def word(at):
  return C.c_uint16.from_address(d.vram()+at*2).value
 def inspect():
  for player in range(1+int(pair)):
   page=(1 if active() else 189)+94*player
   head=page+63
   code=word(head*64)+((word(head*64+1)&0xf0)<<12)
   ridge=page+42
   if word(0x8200+ridge)&63==4:
    row=ridge*64+4
    code=word(row)+((word(row+1)&0xf0)<<12)
    phase,rem=divmod(code-dashboard,42)
    assert rem==0 and 0<=phase<432 and word(row+1)>>8==232,(n,code,phase)
    assert phase%16==(-(word(0x8400+ridge)>>7))%16
    continue
   step,rem=divmod(code-base-(432 if pair else 0),16 if pair else 48)
   assert rem==0 and 0<=step<9,(n,code,step)
   x=word(0x8400+head)>>7
   offset=([-16,-12,-8,-4,0,4,8,12,16])[step]
   assert x==96+offset,(n,x,step)
   seen[player].add(step)
 return seen,inspect

if 'contacts' in sys.argv:
 # Isolate side contact during the countdown. No writes after the start.
 press(32)
 for _ in range(9): press(4)
 press(16)
 assert state[1:3] == (24, 2) and state[3] < 130 and me[4] == peer[4] == 0
 # Driver 4 (green) and 8 (mauve) both aim at the original 55 lane.
 # Start them on opposite sides, with the player slightly behind to the left.
 grid = bytearray()
 for i in range(20):
     z, x, speed = {
         0: (2168, -36, 168),
         4: (2226, -5, 168),
         8: (2221, 113, 156),
     }.get(i, (3300 + i*90, (i%3-1)*60, 160))
     grid.extend(struct.pack('>Hhhh4H', z,x,speed,0,0,0,0,0))
 C.memmove(d.workram()+ram_base+16, bytes(grid), len(grid))
 while state[3]<147: tick()
 assert me[:3]==(2168,-36,168)
 with open('target/neo/contact.bgra','wb') as record,open('target/neo/contact.txt','w') as log:
     for frame in range(90):
         tick(0x1010 if frame%2==0 else 0)
         cars=list(struct.iter_unpack('>Hhhh4H',C.string_at(d.workram()+ram_base+16,320)))
         print(frame,state[3],*me[:2],*cars[4][:4],*cars[8][:4],file=log)
         if frame in (0,10,20,25,30,40,50,60): snap('contact-'+str(frame))
     record=None
 sys.exit(0)

if 'arcade' in sys.argv or 'night' in sys.argv:
 # Record both releases with the same inputs, starting on the same grid.
 pair='duo' in sys.argv
 night='night' in sys.argv
 if pair:press(32)
 if night:
  for _ in range(9):press(4)
  assert state[1]==24
 elif pair:
  for _ in range(3):press(8)
 press(16)
 assert me[4]==0 and (not pair or peer[4]==0)
 label='duo' if pair else 'solo'
 prefix='night-' if night else 'arcade-'
 snap(prefix+label+'-grid')
 go(130,0x1010 if pair else 16)
 raw='target/neo/'+prefix+label
 prev=active()
 flips=0
 seen=set()
 if night and 'aim' in sys.argv:poses,inspect=check_lamps()
 with open(raw+'.bgra','wb') as record,open(raw+'.txt','w') as traces:
  for t in range(900):
   a=bot(me,-44 if pair else -6)
   b=bot(peer,44) if pair else 0
   if 222<=t<240 or 603<=t<616:a=32
   if pair and 310<=t<328:b=32
   if 374<=t<388:a=24
   if 388<=t<409:a=20
   if night and pair:
    if 374<=t<388:b=20
    if 388<=t<409:b=24
   if night and t in (464,465,466,642,643,644,755,756,757,830,831,832):
    a|=64
    if pair:b|=64
   tick(a|b<<8)
   current=active()
   if prev!=current and night and 'aim' in sys.argv:inspect()
   flips+=int(prev!=current)
   prev=current
   seen.add(me[3])
   print(t,*state,*me,*peer,file=traces)
   if t in (116,231,318,352,384,403,508,703,794,863):snap(prefix+label+'-'+str(t))
  record=None
 assert seen==set(range(-4,5)) and peak<=96,(seen,peak)
 if night and 'aim' in sys.argv:
  print('Verified chase lamp poses',poses)
  assert all(len(p)==9 for p in poses[:1+int(pair)])
 print(label,'flips',flips,'fps',round(flips*12000000/202752/900,3),'peak',peak,flush=True)
 sys.exit(0)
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
if 'hashes' in sys.argv:
 import hashlib
 hashes=Path('target/neo/race.sha256').open('w')
d.geo_z80_ram_ptr.restype=C.c_void_p
pair='duo' in sys.argv
if pair:press(32)
press(64);assert state[0]==2
snap('credits')
press(16);assert state[0]==0
press(128);assert state[0]==3
press(16);assert state[0]==0
press(4);assert state[1]==32
press(8);assert state[1]==0
trial_only = os.environ.get("LOTUS_TRIAL")
if trial_only is not None:
 assert 0<=int(trial_only)<33
 for _ in range(int(trial_only)):press(8)
elif pair and 'full' not in sys.argv:
 for _ in range(3):press(8)
press(16)
assert state[0]==1 and state[2]==1+int(pair)
snap('twins' if pair else 'grid')
assert (me[:2],peer[:2])==((0,-33),(16384//(8*Path("target/neo/physics.bin").read_bytes()[514*state[1]]),33)),(me,peer)
for trial in ([int(trial_only)] if trial_only is not None else range(33 if 'full' in sys.argv else 1)):
 assert state[1]==(3 if trial_only is None and pair and 'full' not in sys.argv else trial)
 if trial==0:
  go(240,16)
  press(128);saved=me
  go(17,16);assert me==saved and state[7]==1
  press(128);assert state[7]==0
  for i,name in enumerate(['chase','hood','cockpit']):
   go(14,bot(me,0));snap(('two-' if pair else 'solo-')+name)
   assert me[4]==i
   go(6,80);go(6,16)
  assert me[4]==0
  go(10,32)
  assert me[6]==20
 locked='duo-cockpit' in sys.argv
 if locked:
  assert pair
  for _ in range(2):press(0x4040)
  assert me[4]==peer[4]==2,(me,peer)
 pages=[]
 prev=active()
 for frame in range(26000):
  if me[7] and (not pair or peer[7]):break
  if locked:
   tick(bot(me,-44)|(bot(peer,44)<<8))
   assert me[4]==peer[4]==2,(trial,frame,me,peer)
  else:
   tick(bot(me,-44 if pair else -5)|(64 if pair and frame%450<5 else 0)|((bot(peer,44)|(64 if frame%340<6 else 0))<<8 if pair else 0))
  # The first driver might finish earlier, but the other must keep running.
  if frame>=24 and state[0]==1 and me[7]==0 and (not pair or peer[7]==0):
   z=C.string_at(d.geo_z80_ram_ptr(),0x121)
   assert z[1]==1 and (z[3]>=120)==(state[1]==24),(trial,frame,z[:5])
   assert z[260] and bool(z[276])==pair,(trial,frame,z[256:288])
  now=active();pages.append(int(now!=prev));prev=now
  if 'hashes' in sys.argv:
   digest=hashlib.sha256(C.string_at(pic,320*224*4)).hexdigest()
   print(trial+1,frame,state[3],digest,file=hashes)
  assert state[0]==1 and me[2]<=300 and abs(me[1])<=130,(state,me,n)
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
