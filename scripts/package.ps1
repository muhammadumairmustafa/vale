# Run from a Visual Studio x64 developer PowerShell with Python 3.11+ on PATH.
$ErrorActionPreference = "Stop"
Set-Location "$PSScriptRoot\.."
cargo build --locked --release --bin vale-browser
if ($LASTEXITCODE) {throw "Cargo build failed"}
New-Item -ItemType Directory -Force -Path dist\Vale | Out-Null
Copy-Item target\release\vale-browser.exe dist\Vale\Vale.exe
Copy-Item docs\licenses dist\Vale -Recurse -Force
Copy-Item README.md,NOTICE.md dist\Vale
Compress-Archive dist\Vale dist\Vale-Portable-x64.zip -Force
python scripts/build-setup.py
if ($LASTEXITCODE) {throw "Installer build failed"}
