<#
.SYNOPSIS
    End-to-end Windows 11 build script for SenKey Rust binaries and self-contained WinUI 3 UI.
#>
[CmdletBinding()]
param(
    [ValidateSet('x64', 'ARM64')]
    [string]$Arch = 'x64'
)

$ErrorActionPreference = 'Stop'
$root = (Resolve-Path "$PSScriptRoot\..").Path
$rustTarget = if ($Arch -eq 'x64') { 'x86_64-pc-windows-msvc' } else { 'aarch64-pc-windows-msvc' }

Write-Host "[SenKey] Building Rust workspace for $rustTarget..."
cargo build --release --target $rustTarget -p senkey-settings -p senkey-tsf -p senkey-tray
if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }

Write-Host "[SenKey] Restoring & building WinUI 3 UI ($Arch)..."
$sln = Join-Path $root 'ui\SenKey.WinUI\SenKey.WinUI.sln'
msbuild $sln /restore /p:Configuration=Release /p:Platform=$Arch
if ($LASTEXITCODE -ne 0) { throw "MSBuild WinUI 3 failed" }

$dist = Join-Path $root "installer\dist\$Arch"
Remove-Item $dist -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path $dist | Out-Null

$rustDir = Join-Path $root "target\$rustTarget\release"
Copy-Item "$rustDir\senkey_tsf.dll" $dist -Force
Copy-Item "$rustDir\senkey_settings.dll" $dist -Force
Copy-Item "$rustDir\senkey-tray.exe" $dist -Force
Copy-Item "$PSScriptRoot\register-tsf.ps1" $dist -Force
Copy-Item "$PSScriptRoot\unregister-tsf.ps1" $dist -Force

$uiExe = Get-ChildItem -Path (Join-Path $root "ui\SenKey.WinUI") -Recurse -Filter "SenKey.WinUI.exe" |
    Where-Object { $_.FullName -match "\\$Arch\\Release\\" } |
    Select-Object -First 1
if (-not $uiExe) {
    throw "SenKey.WinUI.exe output not found for $Arch Release."
}

$uiOut = $uiExe.DirectoryName
Get-ChildItem -Path $uiOut -Force | ForEach-Object {
    if ($_.PSIsContainer) {
        Copy-Item $_.FullName (Join-Path $dist $_.Name) -Recurse -Force
    } elseif ($_.Extension -notin @('.pdb', '.lib', '.exp', '.ilk', '.iobj', '.ipdb', '.winmd', '.log', '.recipe', '.lastbuildstate')) {
        Copy-Item $_.FullName (Join-Path $dist $_.Name) -Force
    }
}

$sumLines = @(Get-ChildItem $dist -File | Where-Object { $_.Name -ne 'SHA256SUMS.txt' } | Sort-Object Name | ForEach-Object {
    $hash = (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  $($_.Name)"
})
Set-Content -Encoding utf8 -Path (Join-Path $dist "SHA256SUMS.txt") -Value $sumLines
Write-Host "[SenKey] Dist package ready at $dist"
