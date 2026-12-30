"""Adapt the IR68 strip descriptors to fixed-size 68000 records."""
from pathlib import Path
import struct
import sys
from compiler import compile_sprites

compile_sprites([sys.argv[1], 'cart.rs'], Path('cart.o'), Path('.'))
def part(name):
    return Path('cart.sprites.' + name).read_bytes()

rom = Path('c1.bin').read_bytes()
base = int.from_bytes(Path('cart.sprites').read_bytes()[6:10], 'big')
bank = part('bank')
desc = part('desc')
tiles = part('scb')
assert base + len(bank)//128 < 65536
records = bytearray()
for (offset,) in struct.iter_unpack('>I', part('idx')):
    columns = []
    while True:
        x, y, start, h = struct.unpack_from('>hhIH', desc, offset)
        if not h:
            break
        assert h <= 3 and (not columns or x == first + 16 * len(columns))
        if not columns:
            first = x
        ids = [struct.unpack_from('>HH', tiles, start+4*j) for j in range(h)]
        assert all(attr == 0 for _, attr in ids)
        words = [tile for tile, _ in ids] + [0]*(3-h)
        columns.append(struct.pack('>4H', ((-y << 7) | h) & 65535, *words))
        offset += 10
    assert 1 <= len(columns) <= 7
    records.extend((struct.pack('>Hh', len(columns), first) + b''.join(columns)).ljust(64,b'\0'))
poses = len(records) // 64
assert poses == 1428 + 18
Path('columns.bin').write_bytes(records)
# Keep all direct-address planes consecutive after the deduplicated poses.
end = base + poses*21
delta = end - base - len(bank)//128
assert delta > 0
Path('video.bin').write_bytes(rom[:128*base]+bank+rom[128*end:])
Path('layout.rs').write_text(f'const SAVED:u32={delta};\n')
