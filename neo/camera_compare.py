from pathlib import Path
import sys
a,b=map(Path,sys.argv[1:3])
size=320*224*4
for tag in ['arcade-solo','night-solo','arcade-duo','night-duo']:
    left=a/'target/neo'/tag
    right=b/'target/neo'/tag
    assert left.with_suffix('.txt').read_bytes()==right.with_suffix('.txt').read_bytes()
    mode='duo' in tag
    mask=bytearray(size)
    if mode:
        for y in [68,180]:
            for dy in range(39):
                at=((y+dy)*320+124)*4
                mask[at:at+72*4]=bytes([255])*72*4
    outside=((1<<(8*size))-1)^int.from_bytes(mask,'little')
    errors=changed=0
    with left.with_suffix('.bgra').open('rb') as old, right.with_suffix('.bgra').open('rb') as new:
        for t in range(900):
            v=old.read(size)
            w=new.read(size)
            assert len(v)==len(w)==size
            if v==w:continue
            changed+=1
            delta=(int.from_bytes(v,'little')^int.from_bytes(w,'little'))&outside
            if delta:
                if errors<2:
                    first=((delta&-delta).bit_length()-1)//32
                    print('unexpected change',tag,t,first%320,first//320)
                errors+=1
    print(tag,'changed',changed,'outside',errors)
    assert errors==0
    assert changed==(900 if tag=='arcade-duo' else 466 if tag=='night-duo' else 0)
