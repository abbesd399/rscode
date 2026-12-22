$ErrorActionPreference = 'Stop'

$SourceDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$TargetDir = Join-Path $env:USERPROFILE '.rscode\User'
$Timestamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$BackupDir = Join-Path $TargetDir "backups\$Timestamp"

New-Item -ItemType Directory -Force -Path $TargetDir | Out-Null

$Files = @('settings.json', 'keybindings.json')
$BackedUp = $false

foreach ($file in $Files) {
    $existing = Join-Path $TargetDir $file
    if (Test-Path $existing) {
        if (-not $BackedUp) {
            New-Item -ItemType Directory -Force -Path $BackupDir | Out-Null
            $BackedUp = $true
        }
        Copy-Item $existing (Join-Path $BackupDir $file) -Force
    }
}

foreach ($file in $Files) {
    $src = Join-Path $SourceDir $file
    if (Test-Path $src) {
        Copy-Item $src (Join-Path $TargetDir $file) -Force
        Write-Host "Installed $file -> $TargetDir\$file"
    }
}

if ($BackedUp) {
    Write-Host "Previous config backed up to $BackupDir"
}
Write-Host 'Done! Restart RSCode to load the updated configuration.'
