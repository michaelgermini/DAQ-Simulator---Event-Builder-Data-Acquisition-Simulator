# Script pour demarrer le simulateur ET le serveur proxy pour les metriques
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$OutputEncoding = [System.Text.Encoding]::UTF8

Write-Host "=== Demarrage du DAQ Simulator avec serveur de metriques ===" -ForegroundColor Cyan
Write-Host ""

# Arreter les processus existants
Write-Host "Nettoyage des processus existants..." -ForegroundColor Yellow
Get-Process -Name daq-sim -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Get-NetTCPConnection -LocalPort 9898 -ErrorAction SilentlyContinue | ForEach-Object { 
    Stop-Process -Id $_.OwningProcess -Force -ErrorAction SilentlyContinue 
}
# Liberer le port 8080 si utilise
$port8080 = Get-NetTCPConnection -LocalPort 8080 -ErrorAction SilentlyContinue
if ($port8080) {
    Write-Host "Liberation du port 8080..." -ForegroundColor Yellow
    $port8080 | ForEach-Object { 
        Stop-Process -Id $_.OwningProcess -Force -ErrorAction SilentlyContinue 
    }
    Start-Sleep -Seconds 1
}
Start-Sleep -Seconds 1

# Ajouter MSYS2 au PATH
$msysPaths = @(
    "C:\msys64\mingw64\bin",
    "C:\msys64\ucrt64\bin"
)

foreach ($path in $msysPaths) {
    if (Test-Path $path) {
        if ($env:Path -notlike "*$path*") {
            $env:Path = "$path;$env:Path"
        }
    }
}

Write-Host "Demarrage du serveur proxy de metriques sur le port 8080..." -ForegroundColor Green
Start-Process powershell -ArgumentList "-NoExit", "-Command", "cd '$PWD'; .\serve-metrics.ps1" -WindowStyle Normal

Start-Sleep -Seconds 2

Write-Host "Demarrage du simulateur..." -ForegroundColor Green
Write-Host ""
Write-Host "=== Instructions ===" -ForegroundColor Cyan
Write-Host "1. Le simulateur demarre dans cette fenetre" -ForegroundColor White
Write-Host "2. Le serveur de metriques tourne dans une autre fenetre (port 8080)" -ForegroundColor White
Write-Host "3. Ouvrez dans votre navigateur: http://localhost:8080/view-metrics.html" -ForegroundColor Yellow
Write-Host "4. Les metriques seront visibles sans probleme CORS !" -ForegroundColor Green
Write-Host ""

cargo run
