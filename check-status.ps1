# Script pour verifier l'etat du simulateur DAQ
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$OutputEncoding = [System.Text.Encoding]::UTF8

Write-Host "=== Verification de l'etat du DAQ Simulator ===" -ForegroundColor Cyan
Write-Host ""

# Verifier si le processus est actif
$process = Get-Process -Name daq-sim -ErrorAction SilentlyContinue
if ($process) {
    Write-Host "[OK] Processus actif (PID: $($process.Id))" -ForegroundColor Green
    $uptime = (Get-Date) - $process.StartTime
    Write-Host "   Temps d'execution: $([math]::Floor($uptime.TotalSeconds)) secondes" -ForegroundColor Gray
    Write-Host "   Memoire utilisee: $([math]::Round($process.WS/1MB, 2)) MB" -ForegroundColor Gray
} else {
    Write-Host "[X] Processus non trouve - le simulateur n'est pas en cours d'execution" -ForegroundColor Red
    Write-Host "   Lancez avec: .\run.ps1" -ForegroundColor Yellow
    exit 1
}

Write-Host ""

# Verifier le port Prometheus
$conn = Get-NetTCPConnection -LocalPort 9898 -State Listen -ErrorAction SilentlyContinue
if ($conn) {
    Write-Host "[OK] Serveur Prometheus actif sur le port 9898" -ForegroundColor Green
} else {
    Write-Host "[!] Port 9898 non actif" -ForegroundColor Yellow
}

Write-Host ""

# Verifier les metriques
try {
    $response = Invoke-WebRequest -Uri "http://localhost:9898/metrics" -UseBasicParsing -TimeoutSec 2
    Write-Host "[OK] Serveur HTTP accessible" -ForegroundColor Green
    Write-Host "   Taille de la reponse: $($response.Content.Length) bytes" -ForegroundColor $(if ($response.Content.Length -gt 0) { "Green" } else { "Yellow" })
    
    if ($response.Content.Length -gt 0) {
        Write-Host ""
        Write-Host "=== Metriques disponibles ===" -ForegroundColor Cyan
        $lines = $response.Content -split "`n" | Where-Object { $_ -match '^\w' }
        $lines | Select-Object -First 10 | ForEach-Object {
            Write-Host "   $_" -ForegroundColor White
        }
        if ($lines.Count -gt 10) {
            Write-Host "   ... ($($lines.Count - 10) metriques supplementaires)" -ForegroundColor Gray
        }
    } else {
        Write-Host ""
        Write-Host "[...] Aucune metrique collectee pour le moment" -ForegroundColor Yellow
        Write-Host "   Le simulateur traite les evenements..." -ForegroundColor Gray
        Write-Host "   Attendez 5-10 secondes et reessayez" -ForegroundColor Gray
    }
} catch {
    Write-Host "[X] Erreur lors de l'acces aux metriques: $_" -ForegroundColor Red
}

Write-Host ""
Write-Host "=== Actions recommandees ===" -ForegroundColor Cyan
if ($process -and $response.Content.Length -eq 0) {
    Write-Host "1. Attendez quelques secondes que le simulateur collecte des metriques" -ForegroundColor White
    Write-Host "2. Ouvrez http://localhost:9898/metrics dans votre navigateur" -ForegroundColor White
    Write-Host "3. Ou utilisez: .\get-metrics.ps1 -Format" -ForegroundColor White
} elseif ($process) {
    Write-Host "1. Ouvrez view-metrics.html pour une visualisation interactive" -ForegroundColor White
    Write-Host "2. Ou consultez: http://localhost:9898/metrics" -ForegroundColor White
}
