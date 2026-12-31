"""Prepare a direct-address control build with only the new split cockpit."""
import argparse
from pathlib import Path
from shutil import copyfile, copytree


def prepare(previous, target):
    current = Path(__file__).resolve().parents[1]
    if not (previous / "data/graphics.bin").is_file():
        raise ValueError("Expected the unpacked 0.8.15 source tree")
    target.mkdir()  # Never rewrite an existing control build.
    for folder in ("neo", "src", "data"):
        copytree(previous / folder, target / folder)
    copyfile(current / "src/panel.rs", target / "src/panel.rs")
    for filename, old_start, new_start, end in (
        ("cart.rs", 'unsafe extern "C" fn panel(', 'unsafe extern "C" fn panel(',
         "unsafe fn render("),
        ("assets.rs", '        strip("LEFT_TRIM"', "        let margin = if duo",
         "        if !duo {\n            assert_eq!(mapping.len()"),
    ):
        path = target / "neo" / filename
        old = path.read_text(encoding="utf-8")
        new = (current / "neo" / filename).read_text(encoding="utf-8")
        a = old.index(old_start)
        b = new.index(new_start)
        text = old[:a] + new[b:new.index(end, b)] + old[old.index(end, a):]
        path.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("previous", type=Path)
    parser.add_argument("target", type=Path)
    args = parser.parse_args()
    prepare(args.previous, args.target)
