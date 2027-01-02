from pathlib import Path
import struct,os,subprocess
from elf68 import link
from garde68 import check
from packneo import fixed
from compiler import optimize
from codegen.race68 import lower
# Never specialize stale output from a previous build.
for generated in ('lotus.s','lotus.rust.o'):
    Path(generated).unlink(missing_ok=True)
optimize(Path('cart.ll'),Path('cart.o'),Path('lotus.o'),uses_2d=True)
lower(Path.cwd())
assert check(Path('lotus.s') if Path('lotus.s').exists() else Path('cart.s'))==0
program,meta=link(Path('lotus.o').read_bytes())
Path('rust.bin').write_bytes(program)
symbols=meta['symboles']
Path("debug").write_text("\n".join(f"{k} {v-0x100000}" for k,v in symbols.items() if "PADS" in k or "FLEET" in k or "PERIOD" in k))
Path('symbols.inc').write_text('INIT_RUST equ $%x\nFRAME_RUST equ $%x\nRAM_BYTES equ %d\nDATA_ROM equ $%x\nIR68_ARITH equ 1\n'%(symbols['ir68_init'],symbols['ir68_frame'],meta['ram'],meta['initial']))
Path('state.txt').write_text(str(symbols['LOTUS']-0x100000))
print('ROM',len(program),'RAM',meta['ram'],'STATE',hex(symbols['LOTUS']))
Path('startup.s').write_text(Path('startup.s').read_text().replace('IR68 AUDIO LAB  ','LOTUS TRIBUTE   '))
subprocess.run([os.environ['IR68_VASM'],'-quiet','-m68000','-Fbin','-o','program.bin','startup.s'],check=True)
p=bytearray(Path('program.bin').read_bytes().ljust(1048576,b'\0'))
assert len(p)==1048576 and p[4096:4096+len(program)]==program
p[::2],p[1::2]=p[1::2],p[::2]
c=Path('video.bin').read_bytes()
assert len(c)<=16777216
s=bytearray(fixed())
s[60*32:61*32]=s[62*32:63*32]
for y in range(7):
    for x in range(8):
        def idx(x):return [16,24,0,8][x//2]+y
        s[60*32+idx(x)] &= ~(15 << (4*(x&1)))
        s[60*32+idx(x)] |= ((s[62*32+idx(7-x)] >> (4*((7-x)&1))) & 15)<<(4*(x&1))
for i in range(32,91):
    for j in range(32):
        v=s[i*32+j]
        s[i*32+j]=(v&15 or 2)|(v&240 or 32)
# Only the fixed Z80 region is executable. V1 contains the two instrument banks.
driver = Path('engine.bin').read_bytes()
assert 0x66 < len(driver) <= 0x8000
m = driver.ljust(131072, b'\0')
v=Path('music.v1').read_bytes()
assert 0<len(v)<=1048576
parts=[p,s,m,v.ljust(1048576,b'\0'),b'',c.ljust(16777216,b'\0')]
header=bytearray(4096)
struct.pack_into('<4s10I',header,0,b'NEO\1',*map(len,parts),2026,1,0,0x729)
title=b'LOTUS THE TRIBUTE 0.8.22'
header[44:44+len(title)]=title
header[77:81]=b'IR68'
with open('Lotus-the-tribute.neo','wb') as out:
    out.write(header)
    for part in parts:out.write(part)
