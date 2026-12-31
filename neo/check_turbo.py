"""Coast-down under real pad control. Solo the FM/SSG bus on a private copy."""
from pathlib import Path
import numpy as np,re,sys
# Suppress music timer calls in the in-memory test copy only.
stub=Path('neo/meter.py').read_text().split("pair='duo'")[0]
symbols=Path('target/neo/engine.sym').read_text()
at=int(re.search(r'music_tick\s+EQU\s+([0-9A-F]+)H',symbols)[1],16)
exec(stub.replace('d=C.CDLL', 'cart[4096+1048576+131072+at]=0xc9\nd=C.CDLL'))
for name in ['audio25','geo_z80_ram_ptr']:getattr(d,name).restype=C.c_void_p
duo='duo' in sys.argv
if duo:press(32)
press(16)
audio=[]
for t in range(604):
 a=bot(me,-44 if duo else -6) if t<406 else 0
 b=bot(peer,44) if duo and t<435 else 0
 tick(a|(b<<8))
 audio.append(C.string_at(d.audio25(),d.count25()*2))
 if t in (400,603):
  z=C.string_at(d.geo_z80_ram_ptr(),0x120)
  print(t,me[2],list(z[256:261]),list(z[272:277]))
  if t==603:
   assert z[259]==0 and z[260] and (not duo or (z[275]==0 and z[276]))
Path('target/neo/lift-'+('duo' if duo else 'solo')+'.s16').write_bytes(b''.join(audio))
pcm=np.frombuffer(b''.join(audio[-100:]),'<i2').reshape(-1,2).astype(float)
for channel in pcm.T:
 power=abs(np.fft.rfft(channel*np.hanning(len(channel))))*4/len(channel)
 f=np.fft.rfftfreq(len(channel),1/55556)
 wh=(f>750)&(f<2400)
 peak=power[wh].max()
 print('peak 750-2400 Hz',round(peak,2),'at',round(f[wh][power[wh].argmax()],2),'Hz, rms',round(np.mean(channel**2)**.5,2))
 if 'check' in sys.argv:assert peak<40
