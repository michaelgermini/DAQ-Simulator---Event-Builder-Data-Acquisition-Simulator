# Script PowerShell pour recuperer et afficher les metriques Prometheus
# Alternative a la page HTML en cas de probleme CORS

param(
    [switch]$Format,
    [switch]$Web
)

[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$OutputEncoding = [System.Text.Encoding]::UTF8

$metricsUrl = "http://localhost:9898/metrics"

Write-Host "=== DAQ Simulator - Metriques Prometheus ===" -ForegroundColor Cyan
Write-Host ""

try {
    $response = Invoke-WebRequest -Uri $metricsUrl -UseBasicParsing
    
    if ($Web) {
        # Ouvrir dans le navigateur
        Start-Process $metricsUrl
        Write-Host "Metriques ouvertes dans le navigateur" -ForegroundColor Green
        exit 0
    }
    
    if ($Format) {
        # Format lisible
        $lines = $response.Content -split "`n"
        $metrics = @{}
        
        foreach ($line in $lines) {
            if ($line -match '^(\w+)(?:\{([^}]+)\})?\s+([\d.]+)') {
                $name = $matches[1]
                $labels = if ($matches[2]) { $matches[2] } else { "" }
                $value = [double]$matches[3]
                
                $key = if ($labels) { "$name{$labels}" } else { $name }
                $metrics[$key] = $value
            }
        }
        
        Write-Host "=== Metriques principales ===" -ForegroundColor Yellow
        Write-Host ""
        
        $important = @(
            'events_total{status="complete"}',
            'events_total{status="timeout"}',
            'events_total{status="dropped"}',
            'events_total{status="partial"}',
            'throughput_bytes_total',
            'inflight_events',
            'builder_queue_depth'
        )
        
        foreach ($key in $important) {
            if ($metrics.ContainsKey($key)) {
                $val = $metrics[$key]
                $formatted = if ($key -like '*bytes*') {
                    if ($val -ge 1e9) { "{0:N2} GB" -f ($val / 1e9) }
                    elseif ($val -ge 1e6) { "{0:N2} MB" -f ($val / 1e6) }
                    elseif ($val -ge 1e3) { "{0:N2} KB" -f ($val / 1e3) }
                    else { "{0} B" -f $val }
                } else {
                    "{0:N0}" -f $val
                }
                Write-Host ("{0,-40} {1}" -f $key, $formatted) -ForegroundColor White
            }
        }
        
        Write-Host ""
        Write-Host "=== Toutes les metriques ===" -ForegroundColor Yellow
        Write-Host ""
    }
    
    # Afficher le contenu brut
    Write-Host $response.Content
    
} catch {
    Write-Host "Erreur: $_" -ForegroundColor Red
    Write-Host ""
    Write-Host "Assurez-vous que:" -ForegroundColor Yellow
    Write-Host "1. Le simulateur est en cours d'execution (.\run.ps1)" -ForegroundColor White
    Write-Host "2. Le port 9898 est accessible" -ForegroundColor White
    exit 1
}
