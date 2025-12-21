# Guide de démarrage rapide - DAQ Simulator

## 🚀 Démarrage simple en 3 étapes

### Étape 1 : Lancer le simulateur et le serveur de métriques

```powershell
.\start-all.ps1
```

Cela va :
- ✅ Arrêter les processus existants
- ✅ Compiler le code si nécessaire
- ✅ Démarrer le simulateur DAQ
- ✅ Démarrer le serveur proxy de métriques (port 8080)

### Étape 2 : Ouvrir la page de métriques

**Attendez 2-3 secondes** après le démarrage, puis ouvrez dans votre navigateur :

```
http://localhost:8080/view-metrics.html
```

### Étape 3 : Observer les métriques

- **0-5 secondes** : Les métriques apparaissent progressivement
- **5-30 secondes** : Les métriques se mettent à jour en temps réel ⭐
- **30+ secondes** : Phase d'attente (métriques figées)

## ⚠️ Si vous ne voyez rien

1. **Vérifiez que le simulateur tourne** :
   ```powershell
   Get-Process -Name daq-sim
   ```

2. **Vérifiez le serveur Prometheus** :
   Ouvrez directement : http://localhost:9898/metrics
   (Vous devriez voir du texte, même si c'est vide au début)

3. **Si rien ne fonctionne, redémarrez tout** :
   ```powershell
   # Arrêter tout
   Get-Process -Name daq-sim | Stop-Process -Force
   Get-NetTCPConnection -LocalPort 9898 | ForEach-Object { Stop-Process -Id $_.OwningProcess -Force }
   Get-NetTCPConnection -LocalPort 8080 | ForEach-Object { Stop-Process -Id $_.OwningProcess -Force }
   
   # Relancer
   .\start-all.ps1
   ```

## 📊 Format des métriques

Les métriques apparaissent au format Prometheus. Vous verrez :
- `events_total{status="complete"}` - Nombre d'événements complets
- `events_total{status="timeout"}` - Nombre de timeouts
- `inflight_events` - Événements en cours de traitement
- `throughput_bytes_total` - Débit total en bytes
- `event_latency_seconds` - Histogramme de latence

## 🔍 Scripts utiles

- `.\check-status.ps1` - Vérifier l'état du simulateur
- `.\test-metrics.ps1` - Tester les métriques
- `.\get-metrics.ps1 -Format` - Afficher les métriques formatées
- `.\get-metrics.ps1 -Web` - Ouvrir les métriques dans le navigateur

