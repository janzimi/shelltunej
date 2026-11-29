$ErrorActionPreference = "Stop"
cargo test --workspace
cargo build --release -p shelltune-app

$targetDir = (cargo metadata --format-version 1 --no-deps | ConvertFrom-Json).target_directory
$src = Join-Path $targetDir "release\ShellTuneJ.exe"
$dist = Join-Path $PSScriptRoot "dist"

New-Item -ItemType Directory -Force -Path $dist | Out-Null
Copy-Item $src (Join-Path $dist "ShellTuneJ.exe") -Force

Get-Item (Join-Path $dist "ShellTuneJ.exe") | Select-Object FullName,
    @{N = "SizeMB"; E = { [math]::Round($_.Length / 1MB, 2) }},
    @{N = "Version"; E = { $_.VersionInfo.FileVersion }}