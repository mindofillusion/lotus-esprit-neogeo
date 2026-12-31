from pathlib import Path
exec(Path('neo/meter.py').read_text().split("pair='duo'")[0])
def addr(name):return next(int(r.split()[1]) for r in Path('target/neo/debug').read_text().splitlines() if name in r)
fleet=addr('FLEET')
out=sys.argv[1]
press(16)
raw=open(out+'.bgra','wb') if 'movie' in sys.argv else None
prev=page()
with open(out+'.dat','w') as f:
 for i in range(1020):
    mode=int(sys.argv[2]) if sys.argv[2]!="old" else 0
    tick(16|((4 if mode<0 else 8) if state[3]-149<abs(mode) else 0))
    if state[3]<140:continue
    if raw:raw.write(C.string_at(pic,320*224*4))
    moving=C.string_at(d.workram()+ram_base+336,2)[1]
    cars=struct.unpack('>20H',b''.join(C.string_at(d.workram()+ram_base+16+j*16,2) for j in range(20)))
    if 'old' not in sys.argv:
        data=struct.unpack('>'+'iHHHhh'*20,C.string_at(d.workram()+fleet,280))
    else:data=()
    print(i,state[3]-149,page(),moving,*me,*cars,*data,file=f)
    if state[3]>830:break
print(i,state,me,peak)
