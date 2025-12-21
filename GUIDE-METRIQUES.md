# Guide : Comment voir les métriques

## ⚠️ Problème courant : "Aucune métrique collectée"

### Pourquoi cela arrive ?

Le simulateur fonctionne en **3 phases** :

1. **Phase de génération** (30 secondes par défaut)
   - Les sources génèrent des fragments
   - Les métriques sont collectées progressivement

2. **Phase de drainage** (quelques secondes)
   - Les événements restants sont finalisés
   - Les timeouts sont traités

3. **Phase d'attente** (indéfinie)
   - Le serveur Prometheus reste actif
   - Le programme attend Ctrl+C
   - **À ce stade, les métriques sont déjà collectées !**

### Solution : Relancer une nouvelle simulation

Si le simulateur tourne depuis longtemps et qu'il n'y a pas de métriques :

```powershell
# 1. Arrêter le simulateur actuel
Get-Process -Name daq-sim -ErrorAction SilentlyContinue | Stop-Process -Force

# 2. Relancer une nouvelle simulation
.\run.ps1
```

### Comment vérifier l'état

```powershell
# Vérifier l'état complet
.\check-status.ps1

# Ou vérifier manuellement
Get-Process -Name daq-sim
Invoke-WebRequest http://localhost:9898/metrics
```

## 📊 Visualiser les métriques

### Option 1 : Page HTML (recommandé)

```powershell
# Lancer le simulateur
.\run.ps1

# Dans un autre terminal, ouvrir la page
Start-Process view-metrics.html
```

**Important** : Ouvrez la page pendant que le simulateur tourne (pendant les 30 premières secondes).

### Option 2 : Format texte brut

Ouvrir directement dans le navigateur :
```
http://localhost:9898/metrics
```

### Option 3 : Script PowerShell

```powershell
# Format lisible
.\get-metrics.ps1 -Format

# Ou ouvrir dans le navigateur
.\get-metrics.ps1 -Web
```

## 🔄 Cycle de vie normal

```
Démarrage (0s)
    ↓
Génération des fragments (0-30s) ← Métriques collectées ICI
    ↓
Drainage du pipeline (30-35s) ← Encore des métriques ici
    ↓
Attente (35s+) ← Métriques figées, programme en attente
    ↓
Ctrl+C pour arrêter
```

## ⏱️ Quand voir les métriques ?

- **Pendant les 30 premières secondes** : Les métriques sont collectées en temps réel
- **Après 30-35 secondes** : Toutes les métriques sont collectées, elles ne changent plus
- **Après 35+ secondes** : Le programme attend, les métriques sont figées

**Recommandation** : Ouvrez la page de métriques **pendant** que le simulateur génère des événements (dans les 30 premières secondes).

## 🚀 Workflow recommandé

1. **Terminal 1** : Lancer le simulateur
   ```powershell
   .\run.ps1
   ```

2. **Terminal 2** (après 2-3 secondes) : Ouvrir les métriques
   ```powershell
   Start-Process view-metrics.html
   # Ou
   Start-Process "http://localhost:9898/metrics"
   ```

3. Observer les métriques qui s'accumulent pendant 30 secondes

4. Attendre le résumé final dans le Terminal 1

