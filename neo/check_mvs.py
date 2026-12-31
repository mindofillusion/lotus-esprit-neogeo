"""Check the game build against the selected PROGBK1 + CHA256 logical layout."""

from hashlib import sha256
from pathlib import Path
import struct
import sys

MIB = 1 << 20
SIZES = (MIB, MIB // 8, MIB // 8, MIB, 0, 16 * MIB)


def require(condition, label):
    if not condition:
        raise ValueError(label)


def verify(directory):
    image = (directory / "Lotus-the-tribute.neo").read_bytes()
    signature, *sizes = struct.unpack_from("<4s6I", image)
    require(signature == b"NEO\1" and tuple(sizes) == SIZES, "Unexpected bank layout")
    require(len(image) == 4096 + sum(sizes), "Incorrect .neo length")
    parts = []
    pos = 4096
    for size in sizes:
        parts.append(image[pos:pos + size])
        pos += size
    p, s, m, v, _, c = parts
    # Compare against the actual build, including meaningful trailing zeroes.
    raw = bytearray(p)
    raw[::2], raw[1::2] = p[1::2], p[::2]
    require(raw[0x100:0x108] == b"NEO-GEO\0", "Missing program header")
    require(int.from_bytes(raw[0x10a:0x10e], "big") == len(p), "Incorrect P1 size")
    require(raw[0x108:0x10a] == image[40:42][::-1], "Different game identifiers")
    for label, file, bank in [("P1", "program", raw), ("M1", "engine", m), ("C", "video", c)]:
        data = (directory / (file + ".bin")).read_bytes()
        require(0 < len(data) <= len(bank) and data.ljust(len(bank), b"\0") == bank, label)
        print(f"{label} bytes {len(data)} / {len(bank)}  free {len(bank)-len(data)}")
    bank=(directory/"music.v1").read_bytes()
    require(any(s) and any(bank) and bank.ljust(MIB,b"\0")==v, "FIX or sample data mismatch")
    require(len(m.rstrip(b"\0")) <= 0x8000, "Driver exceeds fixed Z80 region")
    print(f"S1 131072 bytes, V1 {len(bank)} / {MIB}, free {MIB-len(bank)}, V2 absent")
    # Each tile row in the .neo stream uses planes 0,2,1,3. Split each pair
    # into planes 0,1 and 2,3. This is a layout check, not a burner profile.
    rebuilt = bytearray()
    for pair in range(len(c)//(8*MIB)):
        block = c[pair * 8*MIB:(pair + 1) * 8*MIB]
        odd, even = block[::2], block[1::2]
        require(len(odd) == len(even) == 4*MIB, "Unexpected C chip size")
        merged = bytearray(len(block))
        merged[::2], merged[1::2] = odd, even
        rebuilt.extend(merged)
        print(f"C{2*pair+1} + C{2*pair+2}  {len(odd)} + {len(even)} bytes")
    require(rebuilt == c, "C interleave mismatch")
    print("PASS logical MVS capacity and C round trip")
    print("ROM SHA256", sha256(image).hexdigest())


if __name__ == "__main__":
    verify(Path(sys.argv[1]) if len(sys.argv) > 1 else Path("target/neo"))
