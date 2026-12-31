"""Recompute the rivals' corridor from the owner's original disk data."""
import struct
import sys
from pathlib import Path
src = Path(sys.argv[1]).read_bytes()
courses = Path("data/courses.bin").read_bytes()
offsets = [68 + x for x in struct.unpack_from(">34H", courses)]
track = 0x2c00
out = bytearray()
for num, (a, b) in enumerate(zip(offsets, offsets[1:]), 1):
    size = int.from_bytes(src[track:track+2], "big")
    track += 164
    blocks = [src[track+12*j:track+12*j+12] for j in range(size)]
    if not size or b"".join(row[:2] for row in blocks) != courses[a+18:b]:
        raise ValueError(f"Different circuit data at track {num}")
    track += 12*size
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
