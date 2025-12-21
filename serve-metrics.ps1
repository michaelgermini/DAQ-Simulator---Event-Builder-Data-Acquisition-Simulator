# Serveur HTTP simple pour servir view-metrics.html et contourner le CORS
# Utilise un serveur HTTP local qui proxy les requetes vers Prometheus

param(
    [int]$Port = 8080
)

[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$OutputEncoding = [System.Text.Encoding]::UTF8

# Verifier et liberer le port si necessaire
$existingConn = Get-NetTCPConnection -LocalPort $Port -ErrorAction SilentlyContinue
if ($existingConn) {
    Write-Host "Port $Port deja utilise, liberation..." -ForegroundColor Yellow
    Stop-Process -Id $existingConn.OwningProcess -Force -ErrorAction SilentlyContinue
    Start-Sleep -Seconds 1
}

# Essayer de trouver un port disponible si 8080 est occupe
$maxAttempts = 5
$attempt = 0
$listener = $null

while ($attempt -lt $maxAttempts) {
    try {
        $listener = New-Object System.Net.HttpListener
        $listener.Prefixes.Add("http://localhost:$Port/")
        $listener.Start()
        break
    } catch {
        if ($attempt -lt $maxAttempts - 1) {
            Write-Host "Port $Port occupe, essai du port $($Port + 1)..." -ForegroundColor Yellow
            $Port++
            if ($listener) {
                try { $listener.Close() } catch {}
                $listener = $null
            }
        } else {
            Write-Host "Erreur: Impossible de demarrer le serveur sur un port disponible" -ForegroundColor Red
            exit 1
        }
    }
    $attempt++
}

Write-Host "=== Serveur HTTP local demarre ===" -ForegroundColor Green
Write-Host "Port: $Port" -ForegroundColor Cyan
Write-Host "Ouvrez dans votre navigateur: http://localhost:$Port/view-metrics.html" -ForegroundColor Yellow
Write-Host "Appuyez sur Ctrl+C pour arreter`n" -ForegroundColor Gray

$htmlContent = Get-Content "view-metrics.html" -Raw -Encoding UTF8

while ($listener.IsListening) {
    try {
        $context = $listener.GetContext()
        $request = $context.Request
        $response = $context.Response
        
        $localPath = $request.Url.LocalPath.TrimStart('/')
        
        if ($localPath -eq '' -or $localPath -eq 'view-metrics.html' -or $localPath -eq 'index.html') {
            # Servir la page HTML
            $buffer = [System.Text.Encoding]::UTF8.GetBytes($htmlContent)
            $response.ContentType = "text/html; charset=utf-8"
            $response.ContentLength64 = $buffer.Length
            $response.AddHeader("Access-Control-Allow-Origin", "*")
            $response.StatusCode = 200
            $response.OutputStream.Write($buffer, 0, $buffer.Length)
        }
        elseif ($localPath -eq 'metrics' -or $localPath -eq 'api/metrics') {
            # Proxy vers Prometheus
            try {
                $promResponse = Invoke-WebRequest -Uri "http://localhost:9898/metrics" -UseBasicParsing -ErrorAction Stop
                $buffer = [System.Text.Encoding]::UTF8.GetBytes($promResponse.Content)
                $response.ContentType = "text/plain; version=0.0.4"
                $response.ContentLength64 = $buffer.Length
                $response.AddHeader("Access-Control-Allow-Origin", "*")
                $response.StatusCode = 200
                $response.OutputStream.Write($buffer, 0, $buffer.Length)
            } catch {
                $errorMsg = "Erreur: Le simulateur n'est pas en cours d'execution ou le serveur Prometheus n'est pas accessible."
                $buffer = [System.Text.Encoding]::UTF8.GetBytes($errorMsg)
                $response.ContentType = "text/plain"
                $response.ContentLength64 = $buffer.Length
                $response.StatusCode = 503
                $response.OutputStream.Write($buffer, 0, $buffer.Length)
            }
        }
        else {
            $response.StatusCode = 404
            $buffer = [System.Text.Encoding]::UTF8.GetBytes("404 Not Found")
            $response.ContentLength64 = $buffer.Length
            $response.OutputStream.Write($buffer, 0, $buffer.Length)
        }
        
        $response.Close()
    } catch {
        if ($_.Exception.Message -notlike "*The I/O operation has been aborted*") {
            Write-Host "Erreur: $_" -ForegroundColor Red
        }
    }
}

if ($listener) {
    try {
        if ($listener.IsListening) {
            $listener.Stop()
        }
        $listener.Close()
    } catch {
        # Ignorer les erreurs de fermeture
    }
}
