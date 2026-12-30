#!/bin/bash
set -euo pipefail
src="$(cd "$(dirname "$0")" && pwd)"
dst="$(cd "$src/../target/neo" && pwd)"
cd "${IR68_KIT:?Set IR68_KIT to the installed IR68 workshop}"
root="$PWD"
source ./env.sh
cp "$src/cart.rs" "$src/link.py" console/{header.inc,startup.s} "$dst/"
export PYTHONPATH="$root/console:$PYTHONPATH" IR68_VASM="$root/vasmm68k_mot"
args=(--edition=2021 --target m68k-unknown-linux-gnu -Ctarget-cpu=M68000 -Crelocation-model=static -Copt-level=1 -Ccode-model=large -Cpanic=abort -Coverflow-checks=off -Ccodegen-units=1 --crate-type=rlib --extern core="$root/lab/IR68/libcore-m68k.rmeta" --extern compiler_builtins="$root/lab/IR68/libcompiler_builtins-m68k.rmeta" -L "dependency=$root/lab/IR68")
for crate in ir68_race ir68_traffic; do
    "$root/sysroot/usr/bin/rustc" "${args[@]}" -Zalways-encode-mir --emit=metadata --crate-name "$crate" "$root/port/$crate/lib.rs" -o "$dst/lib$crate.rmeta"
done
"$root/sysroot/usr/bin/rustc" "${args[@]}" --extern ir68_race="$dst/libir68_race.rmeta" --extern ir68_traffic="$dst/libir68_traffic.rmeta" --emit=llvm-ir,asm,obj "$dst/cart.rs" --out-dir "$dst"
cd "$dst"
export PYTHONPATH="$root/port/ir68_codegen:$PYTHONPATH"
python3 -B link.py