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
    "resolve": "1bd30b20986ab943017eac0550996298d9fb4df4234dc7ecafd5e39aa10e45b5",
    "fit": "c014a468c9db8b49fdbceeaf31762c3b6543d16b0f1648087188732dbb05a5bf",
    "WIDTHS": "7423454e338480f19e882949ed54a95cce45899a2684fc0040af910dfd3d7f4f",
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
        name = re.search(symbol(match[1]), original, re.M)
        if not name:
            raise ValueError("Missing symbol " + match[1])
        return name[1]

    for kernel, key, dependencies in (
        ("contacts68", "resolve", ("fit", "WIDTHS")),
        ("columns68", "vehicle", ()),
    ):
        source = verified(original, key)
        if not source or not all(verified(original, dep) for dep in dependencies):
            print("IR68: generic", key)
            continue
        template = Path(__file__).with_name(kernel + ".s").read_text()
        result = result.replace(source, re.sub("@([A-Z]+)", slot, template), 1)
        selected.append(kernel)

    if not selected:
        return
    guard = Path(os.environ["IR68_KIT"]) / "port/ir68_3d/tools/ccr.py"
    runpy.run_path(str(guard))["check_assembly"](result)
    optimized = assemble_prepared(result, raw.read_bytes(), folder)
    asm.write_text(result)
    if check(asm):
        raise ValueError("invalid MC68000 register")
    obj.write_bytes(optimized)
    print("IR68", selected)
