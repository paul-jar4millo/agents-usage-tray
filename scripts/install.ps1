# Builds the app from source and installs it for the current user, in the same
# folder as the released installer. Run it again to update.
$ErrorActionPreference = 'Stop'
$name = 'agents-usage-tray'
$root = Split-Path $PSScriptRoot -Parent
$target = Join-Path $env:LOCALAPPDATA "Programs\$name"
$exe = Join-Path $target "$name.exe"

cargo build --release --locked --manifest-path (Join-Path $root 'Cargo.toml')
if ($LASTEXITCODE -ne 0) { throw 'The build failed' }

$running = Get-Process $name -ErrorAction SilentlyContinue
if ($running) { $running | Stop-Process -PassThru | Wait-Process }
New-Item -ItemType Directory -Force $target | Out-Null
Copy-Item (Join-Path $root "target\release\$name.exe") $target -Force
Start-Process $exe
"Installed in $target"
