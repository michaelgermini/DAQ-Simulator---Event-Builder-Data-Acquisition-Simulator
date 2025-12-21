# Script pour lancer le DAQ Simulator avec MSYS2
# Ajoute MSYS2 au PATH pour cette session
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$OutputEncoding = [System.Text.Encoding]::UTF8

# Arreter les processus existants
Write-Host "Verification des processus existants..." -ForegroundColor Yellow
Get-Process -Name daq-sim -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Get-NetTCPConnection -LocalPort 9898 -ErrorAction SilentlyContinue | ForEach-Object { 
    Stop-Process -Id $_.OwningProcess -Force -ErrorAction SilentlyContinue 
}
Start-Sleep -Seconds 1

$msysPaths = @(
    "C:\msys64\mingw64\bin",
    "C:\msys64\ucrt64\bin"
)

foreach ($path in $msysPaths) {
    if (Test-Path $path) {
        if ($env:Path -notlike "*$path*") {
            $env:Path = "$path;$env:Path"
            Write-Host "Ajoute au PATH: $path" -ForegroundColor Green
        }
    }
}

Write-Host "`nLancement du DAQ Simulator..." -ForegroundColor Cyan
Write-Host "Metriques disponibles sur: http://localhost:9898/metrics" -ForegroundColor Yellow
Write-Host "Ouvrez view-metrics.html pour une visualisation interactive`n" -ForegroundColor Cyan
cargo run
