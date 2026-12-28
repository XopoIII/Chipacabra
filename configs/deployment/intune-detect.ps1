# Intune detection script paired with intune-remediate.ps1.
#
# Reports installed/compliant when the CLI and its unattended audit log exist.
# Adjust the paths or the last-run check to match your deployment policy.
param(
    [string]$CpcPath = "$env:ProgramFiles\Chipacabra\cpc.exe",
    [string]$LogPath = "$env:ProgramData\Chipacabra\auto.log"
)

if ((Test-Path -LiteralPath $CpcPath) -and (Test-Path -LiteralPath $LogPath)) {
    Write-Output "Installed"
    exit 0
}

Write-Output "Not installed"
exit 1
