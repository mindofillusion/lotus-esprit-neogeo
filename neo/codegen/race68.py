"""Local IR68 lowering for the 20-car layout and sprites68 columns.

Only select a kernel for the exact lowered Rust routines it implements.
A compiler change may invalidate one kernel independently of the other.
"""
import hashlib
import os
from pathlib import Path
import re
import runpy

from flags68 import assemble_prepared
from garde68 import check


# SHA-256 of the generic assembly, including symbol references. Revalidate
# against the generic build with replay.py before updating any fingerprint.
EXPECTED = {
    "resolve": "e75d67dd2b1cf77290e7f7d4b6c29b194385825f2a6d457ebc518c01040e257c",
    "rival": "bb4d81992ffd89f5c1771f9884f73702380a11953e59ec422b940dc7a62f2f31",
    "vehicle": "f168e103dffea8f780470e7f098cb49d8430a090148985bcb2d244264704c833",
}


def symbol(key):
    return r"^(_ZN4cart\d+" + key + r"17h\w+E(?:\.0)?):$"


def canonical(body):
    # IR68 generates local names from absolute line numbers. Rename only
    # labels defined here. Every reference keeps the same target.
    labels = re.findall(r"^(\.L(?:ir68_ccr_\d+(?:_end)?|BB\d+_\d+)):$", body, re.M)
    names = {label: f".Llocal{i}" for i, label in enumerate(labels)}
    return re.sub(r"\.L\w+", lambda match: names.get(match[0], match[0]), body)


def verified(original, key):
    # The table is one .ascii directive. The kernel sign-extends each byte.
    body = r"([^\n]+)" if key == "WIDTHS" else r"(.*?)^\.Lfunc_end"
    match = re.search(symbol(key) + r"\n" + body, original, re.M | re.S)
    if match and hashlib.sha256(canonical(match[2]).encode()).hexdigest() == EXPECTED[key]:
        return match[2]


# Static specializations for the exact register conventions rustc selected.
STREAMS = {
    ("show_view", 54): "6e934433eaf1181b2e3816ae391fede78b098fec92b5cdf7fffd80bb3006fa9e",
    ("cockpit_section", 1): "6d23e2a05726011c9cc0600375047b5fce964847e520a54cffaabb607c713e3b",
    ("mapped", 9): "07018c3b69cc784494fb17f5c9cc778a81ec8e81de3e584f4d2581f7931297c9",
    ("mapped", 3): "909717e13498a9eec96823200a37c6dd01697e7d5948ada1e88ef6fd73f031cb",
    ("mapped", 2): "f69c5d9225b4768cbf794d914e3a6898556984832521e6cbb5741088b48b7bf1",
    ("upload", 1): "564eb57cc88b7cf0bbcf5bc01d962bbb6c4767d70cc7539b1a067383138620cb",
    ("upload", 3): "6162acb361af0359ba724720811c9a7e04502fff0ad7922996f3fd1b1dcba5f1",
    ("upload", 6): "5e586a9a73481019e6bc6176d2ff3ce151f97499f413d7abcbd64927f11f1e8f",
    ("upload", 5): "69fb07d6c6625201f3459a59a008d5edbec2c695c6ba528ef7ecc94f3b675778",
    ("upload", 7): "59fc76badd91ba6011dfa043bbc2dcdd3e13d0241e993078d3d66923a0cceda7",
    ("upload", 9): "03823ee111761e197bd90a33920cfed3dcf858c06068e1204fb40b7f617626a6",
    ("upload", 10): "c61d5a7849f87e57c426f1e2248c671692938700a3bb543d9aa02f18a1d44757",
    ("upload", 2): "34573b62c7b7f2cde816b4d31487755707e31b382e7892f9d24d8f2a3a65d3cc",
}


def streams(text, selected):
    from .tile_stream68 import emit, emit_runs

    def replace(match):
        name, kind, body = match.groups()
        rows = body.count('$3c0002') // (1 if kind == 'show_view' else 2)
        normalized = re.sub(r'\.LBB\d+_', '.LBB_', body)
        if STREAMS.get((kind, rows)) != hashlib.sha256(normalized.encode()).hexdigest():
            return match[0]
        label = kind + str(rows)
        if label in selected:
            return match[0]
        selected.append(label)
        if kind == "show_view":
            code = emit_runs(0x8200, [(0,1),(21,22),(63,31)])
        elif kind == "cockpit_section":
            # 45 tile words per section. The 16-bit index fits MULU.W.
            table = re.search(r"_ZN4cart7COCKPIT17h\w+E", body)[0]
            code = (f"mulu.w #90,%d0\nlea {table},%a0\nadda.l %d0,%a0\nmove.w %d1,%d0\n"
                    + emit(9, label, columns=5, attribute=0x600))
        elif kind == "mapped":
            code = emit(rows, label, columns=21, attribute=0xe810 if rows == 2 else None)
        else:
            code = emit(rows, label, pitch=7 if rows == 5 else rows,
                        palette_step=(164, 197, 33) if rows == 2 else None)
        return name + code

    return re.sub(r'^(_ZN4cart\d+(upload|mapped|show_view|cockpit_section)17h\w+E:\n)(.*?)(?=^\.Lfunc_end)',
                  replace, text, flags=re.M | re.S)


def lower(folder):
    asm = folder / "lotus.s"
    obj = folder / "lotus.o"
    raw = folder / "lotus.rust.o"
    if os.environ.get("IR68_GENERIC") == "1":
        return
    if not asm.exists() or not raw.exists() or raw.read_bytes() != obj.read_bytes():
        print("IR68: keeping existing compiler output")
        return
    original = asm.read_text()
    result = original
    selected = []

    def slot(match):
        if match[1] == "TRANSVERSE":
            def pixel(x):
                m = abs(x)
                a = (m * 133 + 128) >> 8 if m <= 208 else 108 + ((m - 208) >> 3)
                return str(-a if x < 0 else a)
            return "\n".join(".byte " + ",".join(pixel(x) for x in range(i,i+16))
                             for i in range(-256,256,16))
        if match[1] == "BOUNDS":
            return re.search(r"\.Lalloc_\w+", source)[0]
        name = re.search(symbol(match[1]), original, re.M)
        if not name:
            raise ValueError("Missing symbol " + match[1])
        return name[1]

    for kernel, key, dependencies in (
        ("rivals68", "rival", ()),
        ("order68", "resolve", ()),
        ("columns68", "vehicle", ()),
    ):
        source = verified(original, key)
        if not source or not all(verified(original, dep) for dep in dependencies):
            print("IR68: generic", key)
            continue
        template = Path(__file__).with_name(kernel + ".s").read_text()
        result = result.replace(source, re.sub("@([A-Z_]+)", slot, template), 1)
        selected.append(kernel)

    if not os.environ.get("LOTUS_GENERIC_UPLOAD"):
        result = streams(result, selected)
    if not selected:
        return
    guard = Path(os.environ.get("IR68_SOURCE") or os.environ["IR68_KIT"]) / "port/ir68_3d/tools/ccr.py"
    runpy.run_path(str(guard))["check_assembly"](result)
    optimized = assemble_prepared(result, raw.read_bytes(), folder)
    asm.write_text(result)
    if check(asm):
        raise ValueError("invalid MC68000 register")
    obj.write_bytes(optimized)
    print("IR68", selected)
