# Script de test pour vérifier que les métriques fonctionnent

Write-Host "=== Test des métriques Prometheus ===" -ForegroundColor Cyan
Write-Host ""

# Vérifier si le simulateur tourne
$process = Get-Process -Name daq-sim -ErrorAction SilentlyContinue
if (-not $process) {
    Write-Host "❌ Le simulateur n'est pas en cours d'exécution" -ForegroundColor Red
    Write-Host "   Lancez d'abord: .\run.ps1" -ForegroundColor Yellow
    exit 1
}

$uptime = [math]::Floor(((Get-Date) - $process.StartTime).TotalSeconds)
Write-Host "✅ Simulateur actif (PID: $($process.Id), uptime: $uptime secondes)" -ForegroundColor Green

if ($uptime -gt 60) {
    Write-Host "⚠️  Le simulateur tourne depuis plus d'1 minute" -ForegroundColor Yellow
    Write-Host "   La simulation (30s) est probablement terminée et en phase d'attente" -ForegroundColor Yellow
    Write-Host "   Les métriques sont figées. Relancez une nouvelle simulation." -ForegroundColor Yellow
    Write-Host ""
}

# Test direct du serveur Prometheus
Write-Host "Test du serveur Prometheus..." -ForegroundColor Cyan
try {
    $response = Invoke-WebRequest -Uri "http://localhost:9898/metrics" -UseBasicParsing -TimeoutSec 5
    Write-Host "✅ Serveur accessible" -ForegroundColor Green
    Write-Host "   Taille: $($response.Content.Length) bytes" -ForegroundColor $(if ($response.Content.Length -gt 0) { "Green" } else { "Yellow" })
    
    if ($response.Content.Length -gt 0) {
        Write-Host ""
        Write-Host "=== Métriques disponibles ===" -ForegroundColor Green
        $lines = $response.Content -split "`n" | Where-Object { $_ -match '^\w' -and $_ -notmatch '^#' }
        if ($lines.Count -gt 0) {
            $lines | Select-Object -First 15 | ForEach-Object {
                Write-Host "   $_" -ForegroundColor White
            }
            if ($lines.Count -gt 15) {
                Write-Host "   ... ($($lines.Count - 15) métriques supplémentaires)" -ForegroundColor Gray
            }
        } else {
            Write-Host "   (Format Prometheus détecté mais pas de métriques numériques)" -ForegroundColor Gray
            Write-Host "   Premières lignes:" -ForegroundColor Gray
            ($response.Content -split "`n") | Select-Object -First 10 | ForEach-Object {
                Write-Host "   $_" -ForegroundColor DarkGray
            }
        }
    } else {
        Write-Host "⚠️  Réponse vide" -ForegroundColor Yellow
        if ($uptime -lt 10) {
            Write-Host "   Normal si le simulateur vient de démarrer (< 10s)" -ForegroundColor Gray
            Write-Host "   Attendez 5-10 secondes que les premiers événements soient traités" -ForegroundColor Gray
        } else {
            Write-Host "   Problème: Les métriques devraient être disponibles après 10 secondes" -ForegroundColor Red
        }
    }
} catch {
    Write-Host "❌ Erreur: $_" -ForegroundColor Red
}

Write-Host ""
Write-Host "=== Recommandation ===" -ForegroundColor Cyan
if ($uptime -gt 60) {
    Write-Host "1. Arrêtez le simulateur actuel (Ctrl+C)" -ForegroundColor White
    Write-Host "2. Relancez: .\start-all.ps1" -ForegroundColor White
    Write-Host "3. Ouvrez http://localhost:8080/view-metrics.html dans les 30 premières secondes" -ForegroundColor White
} elseif ($response.Content.Length -eq 0) {
    Write-Host "1. Attendez encore 5-10 secondes" -ForegroundColor White
    Write-Host "2. Les métriques apparaîtront quand les événements seront traités" -ForegroundColor White
} else {
    Write-Host "✅ Tout fonctionne correctement !" -ForegroundColor Green
    Write-Host "   Ouvrez: http://localhost:8080/view-metrics.html" -ForegroundColor Cyan
}

