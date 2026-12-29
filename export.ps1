param([Parameter(Mandatory=$true)][string]$IR68)
$ErrorActionPreference='Stop'
$i=(Resolve-Path $IR68).Path
Push-Location $PSScriptRoot
try {
$m="Cargo.toml"
$build=(cargo metadata --format-version 1 --no-deps | ConvertFrom-Json).target_directory
cargo +nightly rustc --manifest-path $m -Zbuild-std=core --release --lib --target m68k-unknown-none-elf -- -Ctarget-cpu=M68000 --emit=llvm-ir
if($LASTEXITCODE){throw "rustc"}
$ll=Get-ChildItem "$build/m68k-unknown-none-elf/release/deps/lotus_arcade*.ll" | Sort-Object LastWriteTime -Descending | Select-Object -First 1
py -B "$i/ir23c.py" $ll.FullName --entry cursor_fix --entry label_fix --entry next_column --entry view_height --entry view_top --entry points --entry pattern_offset --entry width_offset --entry scene_offset --entry lane_center --entry gear_limit --entry grade_delta --entry base_y_offset --entry sign_offset --entry pitch_origin --entry pit_offset --entry horizon_column --entry car_stage_offset --asm-only --out export
if($LASTEXITCODE){throw "IR68"}
} finally {Pop-Location}
