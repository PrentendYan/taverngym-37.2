# Card BB regression gate, one command: build the bridge (offline) and run gate.py.
# usage: powershell -ExecutionPolicy Bypass -File bridge\gate.ps1 [gate.py args...]   (summary: bridge\gate-out\summary.json)
# Pass: Brier (all 1894) <= 0.2437 = integration baseline 0.2387 + 0.005 (card BC), deterministic rerun.
$ErrorActionPreference = 'Stop'
$env:TEMP='D:\user\tmp'; $env:TMP='D:\user\tmp'
$env:RUSTUP_HOME='D:\user\tools\rust\rustup'; $env:CARGO_HOME='D:\user\tools\rust\cargo'
$env:RUSTUP_TOOLCHAIN='stable-x86_64-pc-windows-gnu'
$env:Path='D:\user\tools\rust\cargo\bin;' + $env:Path
$env:PYTHONIOENCODING='utf-8'
Set-Location $PSScriptRoot
cmd /c "cargo build --release --offline -j 8 2>&1"
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
& 'D:\user\tools\envs\tavern\python.exe' -I "$PSScriptRoot\gate.py" @args
exit $LASTEXITCODE
