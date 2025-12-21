use crate::config::NetworkConfig;
use crate::model::Fragment;
use rand::Rng;
use tokio::sync::mpsc;
use tracing::trace;

pub struct NetworkLink {
    config: NetworkConfig,
    rng: rand::rngs::StdRng,
}

impl NetworkLink {
    pub fn new(config: NetworkConfig, seed: u64) -> Self {
        use rand::SeedableRng;
        let rng = rand::rngs::StdRng::seed_from_u64(seed.wrapping_add(1000));
        
        Self { config, rng }
    }

    pub async fn process(
        mut self,
        mut rx: mpsc::UnboundedReceiver<Fragment>,
        tx: mpsc::UnboundedSender<Fragment>,
    ) {
        use tokio::time::Duration;
        
        while let Some(mut fragment) = rx.recv().await {
            // Simuler perte de paquet
            if self.rng.gen::<f64>() < self.config.drop_prob {
                trace!(
                    event_id = fragment.event_id,
                    source_id = fragment.source_id,
                    "Fragment dropped by network"
                );
                continue;
            }

            // Simuler latence (moyenne + jitter normal)
            let latency_mean_ms = self.config.latency_ms_mean;
            let latency_jitter_ms = self.config.latency_ms_jitter;
            
            // Distribution normale approximée avec Box-Muller ou simple uniforme
            let jitter = self.rng.gen_range(-latency_jitter_ms..=latency_jitter_ms);
            let latency_ms = (latency_mean_ms + jitter).max(0.0);
            
            let latency = Duration::from_nanos((latency_ms * 1_000_000.0) as u64);

            // Mettre à jour le timestamp d'arrivée (utiliser le temps relatif depuis le début)
            fragment.t_arrival_ns = tokio::time::Instant::now().elapsed().as_nanos() as u64;

            // Attendre la latence simulée
            tokio::time::sleep(latency).await;

            // Envoyer le fragment
            if tx.send(fragment).is_err() {
                break;
            }
        }
    }
}

