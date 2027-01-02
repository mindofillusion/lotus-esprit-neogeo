#!/bin/bash
set -euo pipefail
src="$(cd "$(dirname "$0")" && pwd)"
mkdir -p "$src/../target/neo"
dst="$(cd "$src/../target/neo" && pwd)"
IR68_KIT="$(cd "${IR68_KIT:?Set IR68_KIT to the installed IR68 workshop}" && pwd)"
export IR68_KIT
cd "${IR68_SOURCE:-$IR68_KIT}"
root="$PWD"
export IR68_SOURCE="$root"
source ./env.sh
mkdir -p "$dst/codegen"
cp "$src"/codegen/*.py "$src"/codegen/*.s "$dst/codegen/"
cp "$src/../data/corridors.bin" "$src/../data/roadside.bin" "$src/../src/body.rs" "$src/cart.rs" "$src/motor.rs" "$src/pal.rs" "$src/engine.asm" "$src/bank.rs" "$src/pack.py" "$src/link.py" console/{header.inc,startup.s} "$dst/"
export PYTHONPATH="$root/console:$PYTHONPATH" IR68_VASM="${IR68_VASM:-$IR68_KIT/vasmm68k_mot}"
args=(--edition=2021 --target m68k-unknown-linux-gnu -Ctarget-cpu=M68000 -Crelocation-model=static -Copt-level=1 -Ccode-model=large -Cpanic=abort -Coverflow-checks=off -Ccodegen-units=1 --crate-type=rlib --extern core="$IR68_KIT/lab/IR68/libcore-m68k.rmeta" --extern compiler_builtins="$IR68_KIT/lab/IR68/libcompiler_builtins-m68k.rmeta" -L "dependency=$IR68_KIT/lab/IR68")
export PYTHONPATH="$root/port/ir68_codegen:$PYTHONPATH"
# Use the same host dependency order as ir68_2d/compiler.sh.
host="$dst/host"
mkdir -p "$host"
rust="$IR68_KIT/sysroot/usr/bin/rustc"
if [[ ! -x "$rust" ]]; then rust="$(command -v rustc)"; fi
# Compile all cartridge assets directly from the repository with the host compiler.
"$rust" --edition=2021 -O "$src/../src/main.rs" -o "$host/lotus-neo-assets"
"$host/lotus-neo-assets" "$dst"
host_port="${IR68_HOST_PORT:-$root/port}"
two_d="$host_port/ir68_2d/src"
stream="$host_port/ir68_codegen/tile_stream68.py"
if cmp -s "$stream" "$src/codegen/tile_stream68.py"; then
    cp "$stream" "$dst/codegen/"
    echo "IR68 tile_stream68"
fi
native=(--edition=2021 --crate-type=rlib -L "dependency=$host")
for name in ir68_3d ir68_portal pad68 audio68 ir68_fps ir68_2d; do
    file="$host_port/$name/lib.rs"
    case $name in pad68|audio68|ir68_2d) file="$host_port/$name/src/lib.rs";; esac
    "$rust" "${native[@]}" --crate-name "$name" "$file" -o "$host/lib$name.rlib"
    native+=(--extern "$name=$host/lib$name.rlib")
done
(
    cd "$dst"
    cp "$src/pages.rs" .
    page_args=()
    if cmp -s "$src/ir68/tile_pages.rs" "$two_d/tile_pages.rs" &&
       grep -q '^pub mod tile_pages;' "$two_d/assets.rs"; then
        page_args+=(--cfg kit_tile_pages)
        echo "IR68 ir68_2d::assets::tile_pages"
    else
        cp "$src/ir68/tile_pages.rs" .
    fi
    "$rust" "${page_args[@]}" --edition=2021 -Awarnings -L "dependency=$host" --extern "ir68_2d=$host/libir68_2d.rlib" bank.rs -o host/bank
    host/bank
    python3 -B pack.py "$rust"
    host/bank pages
)
# The pinned copy also supports workshops predating ground_light.
if cmp -s "$src/ir68/ground_light.rs" "$root/port/ir68_3d/ground_light.rs" &&
   grep -q '^pub mod ground_light;' "$root/port/ir68_3d/lib.rs"; then
    args+=(--cfg kit_ground_light)
    echo 'IR68 ir68_3d::ground_light'
else
    cp "$src/ir68/ground_light.rs" "$dst/"
    echo 'IR68 ground_light (local copy)'
fi
for crate in ir68_race ir68_traffic ir68_3d; do
    RUSTC_BOOTSTRAP=1 "$rust" "${args[@]}" -Zalways-encode-mir --emit=metadata --crate-name "$crate" "$root/port/$crate/lib.rs" -o "$dst/lib$crate.rmeta"
done
"$rust" "${args[@]}" --extern ir68_3d="$dst/libir68_3d.rmeta" --extern ir68_race="$dst/libir68_race.rmeta" --extern ir68_traffic="$dst/libir68_traffic.rmeta" --emit=llvm-ir,asm,obj "$dst/cart.rs" --out-dir "$dst"
cd "$dst"
export PYTHONPATH="$root/port/ir68_codegen:$PYTHONPATH"
pasmo="${PASMO:-$(command -v pasmo || true)}"
if [[ -z "$pasmo" ]]; then pasmo="$IR68_KIT/tmp/pasmo/usr/bin/pasmo"; fi
cp "$src/music"/{segments.bin,markers.bin,instruments.bin,music.v1,songs.inc,instruments-tail.asm,interactive.asm} .
cp engine.asm audio68.asm
"$pasmo" --bin interactive.asm engine.bin engine.sym
python3 -B link.py
