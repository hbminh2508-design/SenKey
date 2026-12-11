<#
.SYNOPSIS
    Safely grants AppContainer read/execute ACLs and registers SenKey TSF COM server (`senkey_tsf.dll`) with UAC elevation.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory = $false)]
    [string]$DllPath = "$PSScriptRoot\senkey_tsf.dll"
)

$ErrorActionPreference = 'Stop'
if (-not (Test-Path -LiteralPath $DllPath)) {
    throw "senkey_tsf.dll not found at: $DllPath"
}

$resolved = (Resolve-Path -LiteralPath $DllPath).Path
$folder = Split-Path -Parent $resolved

$principal = [Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()
$isAdmin = $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)

if (-not $isAdmin) {
    Write-Host "[SenKey] Requesting Administrator permission for TSF HKLM registration..."
    $elevatedCmd = "/C icacls `"$folder`" /grant `"*S-1-15-2-1:(OI)(CI)(RX)`" /T >nul & regsvr32 /s `"$resolved`""
    $proc = Start-Process -FilePath "$env:SystemRoot\System32\cmd.exe" -ArgumentList @($elevatedCmd) -Verb RunAs -WindowStyle Hidden -Wait -PassThru
    if ($proc.ExitCode -ne 0) {
        throw "Elevated TSF registration failed with exit code $($proc.ExitCode)."
    }
    Write-Host "[SenKey] Registered successfully. Use Win + Space to select 'SenKey Vietnamese'."
    exit 0
}

Write-Host "[SenKey] Granting AppContainer RX ACL on $folder..."
& icacls $folder /grant "*S-1-15-2-1:(OI)(CI)(RX)" /T | Out-Null

Write-Host "[SenKey] Registering TSF Text Input Processor: $resolved"
$proc = Start-Process -FilePath "$env:SystemRoot\System32\regsvr32.exe" -ArgumentList @('/s', "`"$resolved`"") -Wait -PassThru
if ($proc.ExitCode -ne 0) {
    throw "regsvr32 failed with exit code $($proc.ExitCode). Ensure Microsoft Visual C++ runtime and binary architecture match OS."
}
Write-Host "[SenKey] Registered successfully. Use Win + Space to select 'SenKey Vietnamese'."
