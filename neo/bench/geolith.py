"""Record real refreshes and memory for a deterministic 50 Hz input stream."""
from pathlib import Path
exec(Path("neo/meter.py").read_text().split("pair='duo'")[0])
prefix=sys.argv[1]
players=int(prefix[-1])
pads=Path(prefix+'.pad').read_bytes()
count=len(pads)//2
fleet=next(int(r.split()[1]) for r in Path('target/neo/debug').read_text().splitlines() if 'FLEET' in r)
if players==2:
    press(32)
press(16)
assert state[2]==players and state[1]==0
with open(prefix+'.bgra','wb') as raw,open(prefix+'.dat','w') as f:
    finished=0
    for i in range(count*2+500):
        t=min(count-1,max(0,state[3]-148))
        tick(pads[2*t] | (pads[2*t+1]<<8))
        if state[3]<140:continue
        raw.write(C.string_at(pic,320*224*4))
        busy=C.string_at(d.workram()+ram_base+336,2)[1]
        data=struct.unpack('>'+'iHHHhh'*20,C.string_at(d.workram()+fleet,280))
        print(i,state[3]-149,page(),busy,*data,file=f)
        if me[7] and (players==1 or peer[7]):
            finished+=1
            if finished>=10:break
        if state[3]>149+count+10:break
    else:raise ValueError('incomplete race capture')
print(prefix,'refreshes',i,'peak',peak)
