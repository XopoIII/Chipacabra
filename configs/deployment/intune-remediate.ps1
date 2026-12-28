# Intune remediation script: run Chipacabra unattended updates as SYSTEM.
#
# Run this template as a Windows platform script in 64-bit PowerShell with
# "Run this script using the logged-on credentials" set to No.
param(
    [string]$CpcPath = "$env:ProgramFiles\Chipacabra\cpc.exe",
    [string]$ProfilePath = "$env:ProgramData\Chipacabra\apps.toml",
    [string]$LogPath = "$env:ProgramData\Chipacabra\auto.log"
)

$ErrorActionPreference = 'Stop'

if (-not (Test-Path -LiteralPath $CpcPath)) {
    Write-Error "cpc.exe not found at $CpcPath"
    exit 1
}

& $CpcPath --profile $ProfilePath auto --mode auto --silent --log $LogPath
$code = $LASTEXITCODE
if ($code -eq 0 -or $code -eq 10) {
    exit 0
}
exit 1
