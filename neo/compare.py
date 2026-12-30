from pathlib import Path
import sys
# Compare real Geolith captures at identical input ticks. Never resample.
old, new = (Path(arg)/'target/neo' for arg in sys.argv[1:3])
for mode in ('solo','duo'):
    name = 'arcade-' + mode
    assert (old/(name+'.txt')).read_bytes()==(new/(name+'.txt')).read_bytes()
    size=320*224*4
    top=[171] if mode=='solo' else [59,171]
    mask=bytearray(size)
    for y0 in top:
        for y in range(y0,y0+48):
            i=(320*y+112)*4
            mask[i:i+96*4]=bytes([255])*96*4
    # Each player originally occupied a 96 x 48 tile rectangle including
    # shadow. Allow the changed panorama above the highest road boundary.
    for top_row in ([16] if mode=='solo' else [8,120]):
        end=104 if mode=='solo' else top_row+64
        mask[top_row*1280:end*1280]=bytes([255])*((end-top_row)*1280)
    outside=((1<<(8*size))-1)^int.from_bytes(mask,'little')
    with (old/(name+'.bgra')).open('rb') as a, (new/(name+'.bgra')).open('rb') as b:
        n=0
        for t in range(900):
            v=a.read(size)
            w=b.read(size)
            assert len(v)==len(w)==size
            diff=int.from_bytes(v,'little')^int.from_bytes(w,'little')
            if diff & outside:
                n+=1
                if n<=2:
                    first=((diff&outside)&-(diff&outside)).bit_length()-1
                    print('different outside',mode,t,first//32%320,first//32//320)
            assert diff
    print(mode, '900 identical state records, frames with outside changes',n)
    assert n==0
