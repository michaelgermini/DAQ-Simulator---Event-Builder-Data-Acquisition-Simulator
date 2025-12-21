# Script pour compiler le DAQ Simulator avec MSYS2

$msysPaths = @(
    "C:\msys64\mingw64\bin",
    "C:\msys64\ucrt64\bin"
)

foreach ($path in $msysPaths) {
    if (Test-Path $path) {
        if ($env:Path -notlike "*$path*") {
            $env:Path = "$path;$env:Path"
            Write-Host "Ajouté au PATH: $path" -ForegroundColor Green
        }
    }
}

Write-Host "`nCompilation du DAQ Simulator..." -ForegroundColor Cyan
cargo build --release

if ($LASTEXITCODE -eq 0) {
    Write-Host "`nCompilation réussie !" -ForegroundColor Green
    Write-Host "Exécutable: target\release\daq-sim.exe" -ForegroundColor Yellow
}

