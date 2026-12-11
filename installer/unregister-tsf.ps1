<#
.SYNOPSIS
    Safely stops SenKey processes and unregisters senkey_tsf.dll cleanly with UAC elevation if needed.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory = $false)]
    [string]$DllPath = "$PSScriptRoot\senkey_tsf.dll"
)

$ErrorActionPreference = 'Stop'
Get-Process -Name 'SenKey.WinUI' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Get-Process -Name 'senkey-tray' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue

if (Test-Path -LiteralPath $DllPath) {
    $resolved = (Resolve-Path -LiteralPath $DllPath).Path
    Write-Host "[SenKey] Unregistering TSF Text Input Processor: $resolved"
    $principal = [Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()
    $isAdmin = $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
    if ($isAdmin) {
        $proc = Start-Process -FilePath "$env:SystemRoot\System32\regsvr32.exe" -ArgumentList @('/s', '/u', "`"$resolved`"") -Wait -PassThru
    } else {
        $proc = Start-Process -FilePath "$env:SystemRoot\System32\regsvr32.exe" -ArgumentList @('/s', '/u', "`"$resolved`"") -Verb RunAs -Wait -PassThru
    }
    if ($proc.ExitCode -ne 0) {
        Write-Warning "regsvr32 /u returned exit code $($proc.ExitCode)."
    }
}
Write-Host "[SenKey] Unregistration completed cleanly."
