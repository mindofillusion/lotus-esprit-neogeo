param(
    [Parameter(Mandatory=$true)][string]$Adf,
    [string]$ArcadeData,
    [switch]$Test
)
$ErrorActionPreference = 'Stop'
function Assert-FileHash([string]$File, [string]$Expected) {
    if ((Get-FileHash -LiteralPath $File -Algorithm SHA256).Hash -ne $Expected) {
        throw "Unexpected SHA-256 for $File. Check the disk edition or Arcade data."
    }
}
$disk = (Resolve-Path -LiteralPath $Adf).Path
Assert-FileHash $disk '6a7c7cac2d122795c3e254348e4519f0838ed7e535ba10c60406c1adffe1c02d'
if ($ArcadeData) { $ArcadeData=(Resolve-Path -LiteralPath $ArcadeData).Path }
Push-Location $PSScriptRoot
try {
    $features = @()
    if ($ArcadeData) {
        $hashes = @(
            '47616f51191fe082257769d9f9ca4a45d5b8c9a9e21703a21e61822ef77f262f',
            '2e71985cbff3483c3f496cad8d4397bf3b0eb82237fc20a4c4d3d8ec75ae9800',
            '2b067109bc00fc1a8a767c3a6431bd0e56400f53a6be3bab95999d5d638df42e',
            '292f19590c3af39d04c8a9b71bdaac6f5d52ed498e58897ee6aa3267aef22462'
        )
        foreach ($n in 0..3) { Assert-FileHash "$ArcadeData/ui$n.rgb" $hashes[$n] }
        foreach ($n in 0..3) {
            $file = "$ArcadeData/ui$n.rgb"
            if ([IO.Path]::GetFullPath($file) -ne "$PWD\data\ui$n.rgb") {
                Copy-Item -LiteralPath $file -Destination data
            }
        }
        $features = @('--features','arcade-ui')
    }
    New-Item -ItemType Directory -Force dist | Out-Null
    rustc --edition 2021 extract.rs -o dist/extract.exe
    if ($LASTEXITCODE) { throw 'rustc extract' }
    & ./dist/extract.exe $disk
    if ($LASTEXITCODE) { throw 'ADF extraction' }
    Assert-FileHash 'data/graphics.bin' 'a7589d461f9beda0ab6cbaf5073a1a9e97867c0486994675c7a5f76f8aa85cdd'
    if ($Test) {
        cargo test --release --locked @features
        if ($LASTEXITCODE) { throw 'cargo test' }
    }
    cargo build --release --locked @features
    if ($LASTEXITCODE) { throw 'cargo build' }
    $target = (cargo metadata --no-deps --format-version 1 | ConvertFrom-Json).target_directory
    Copy-Item -LiteralPath "$target/release/lotus_arcade.exe" -Destination 'dist/Lotus Esprit Turbo Challenge - the tribute.exe'
} finally { Pop-Location }
