# Parses every tracked PowerShell script to catch syntax errors before release.
$ErrorActionPreference = "Stop"

$paths = @(
    "scripts/install.ps1",
    "configs/deployment/intune-detect.ps1",
    "configs/deployment/intune-remediate.ps1"
)
$failed = $false
foreach ($path in $paths) {
    $tokens = $null
    $errors = $null
    [System.Management.Automation.Language.Parser]::ParseFile($path, [ref]$tokens, [ref]$errors) | Out-Null
    foreach ($parseError in $errors) {
        Write-Host "::error file=$path::$($parseError.Message)"
        $failed = $true
    }
}
if ($failed) {
    exit 1
}
Write-Host "check-powershell-syntax: all scripts parse cleanly"
