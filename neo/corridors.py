"""Recompute the rivals' corridor from the owner's original disk data."""
import struct
import sys
from pathlib import Path
src = Path(sys.argv[1]).read_bytes()
courses = Path("data/courses.bin").read_bytes()
offsets = [68 + x for x in struct.unpack_from(">34H", courses)]
track = 0x2c00
out = bytearray()
# Widths in track units from the A500 calibration. A zero width denotes
# two posts. Oil and water use distinct response codes in the second byte.
width = (64,64,0,80,88,104,64,80,80,64,48,32,16,0,0,48,
         48,64,48,48,104,104,136,64,104,80,64,128,112,40,32,64,
         48,48,64,64,0,64,64,48,48,112,120,104)
roadside = bytearray()
def contact(kind, x):
    if not kind or abs(x)>30:
        return bytes(2)
    w = width[kind-128]
    response = kind if kind in (128,129,131,162,163) else (64+w)//2 if w else 1
    return struct.pack('bB',x,response)

for num, (a, b) in enumerate(zip(offsets, offsets[1:]), 1):
    size = int.from_bytes(src[track:track+2], "big")
    track += 164
    blocks = [src[track+12*j:track+12*j+12] for j in range(size)]
    if not size or b"".join(row[:2] for row in blocks) != courses[a+18:b]:
        raise ValueError(f"Different circuit data at track {num}")
    track += 12*size
    slots = b"".join(contact(k,x) for row in blocks
                     for k,x in struct.iter_unpack(">Bb",row[2:10]))
    # Skip up to eight empty slots at a time without crossing the lap.
    slots = bytearray(slots)
    run = 0
    for i in range(len(slots)-2, -1, -2):
        if slots[i+1]:
            run = 0
        else:
            run = min(run+1, 8)
            slots[i] = run
    roadside += slots.ljust(2048,b"\0")
    lo, hi = -10, 10
    pairs = []
    for row in reversed(blocks):
        obstacles = [offset for kind, offset in struct.iter_unpack(">Bb", row[2:10])
                     if kind not in (0, 130)]
        left = max([-18] + [x for x in obstacles if x < 0]) + 8
        right = min([18] + [x for x in obstacles if x >= 0]) - 8
        lo, hi = max(left, lo-1), min(right, hi+1)
        pairs.append(struct.pack("bb", lo, hi))
    print(num, size, sum(pair != b"\xf6\x0a" for pair in pairs))
    out += b"".join(reversed(pairs)).ljust(512, b"\0")
Path("data/corridors.bin").write_bytes(out)
Path("data/roadside.bin").write_bytes(roadside)
