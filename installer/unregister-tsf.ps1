<#
.SYNOPSIS
    Safely stops senkey-tray and unregisters senkey_tsf.dll cleanly.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory = $false)]
    [string]$DllPath = "$PSScriptRoot\senkey_tsf.dll"
)

$ErrorActionPreference = 'Stop'
Get-Process -Name 'senkey-tray' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Get-Process -Name 'SenKey.WinUI' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue

if (Test-Path -LiteralPath $DllPath) {
    $resolved = (Resolve-Path -LiteralPath $DllPath).Path
    Write-Host "[SenKey] Unregistering TSF Text Input Processor: $resolved"
    $proc = Start-Process -FilePath "$env:SystemRoot\System32\regsvr32.exe" -ArgumentList @('/s', '/u', "`"$resolved`"") -Wait -PassThru
    if ($proc.ExitCode -ne 0) {
        Write-Warning "regsvr32 /u returned exit code $($proc.ExitCode)."
    }
}
Write-Host "[SenKey] Unregistration completed cleanly."
