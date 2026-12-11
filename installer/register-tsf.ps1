<#
.SYNOPSIS
    Safely registers SenKey TSF COM server (`senkey_tsf.dll`) with pre-checks.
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
Write-Host "[SenKey] Registering TSF Text Input Processor: $resolved"
$proc = Start-Process -FilePath "$env:SystemRoot\System32\regsvr32.exe" -ArgumentList @('/s', "`"$resolved`"") -Wait -PassThru
if ($proc.ExitCode -ne 0) {
    throw "regsvr32 failed with exit code $($proc.ExitCode). Ensure Microsoft Visual C++ runtime and binary architecture match OS."
}
Write-Host "[SenKey] Registered successfully. Use Win + Space to select 'SenKey Vietnamese'."
