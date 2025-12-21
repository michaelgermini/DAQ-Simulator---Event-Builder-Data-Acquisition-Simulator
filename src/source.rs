use crate::config::{Config, PayloadConfig};
use crate::model::Fragment;
use rand::Rng;
use tokio::sync::mpsc;
use tokio::time::Duration;
use tracing::{debug, trace};

pub struct Source {
    source_id: u16,
    rate_hz: u64,
    payload_config: PayloadConfig,
    rng: rand::rngs::StdRng,
    tx: mpsc::UnboundedSender<Fragment>,
}

impl Source {
    pub fn new(
        source_id: u16,
        config: &Config,
        rng_seed: u64,
        tx: mpsc::UnboundedSender<Fragment>,
    ) -> Self {
        use rand::SeedableRng;
        
        let rng = rand::rngs::StdRng::seed_from_u64(rng_seed.wrapping_add(source_id as u64));
        
        Self {
            source_id,
            rate_hz: config.sources.rate_hz_per_source,
            payload_config: config.sources.payload_bytes.clone(),
            rng,
            tx,
        }
    }

    pub async fn run(&mut self, duration: Duration) {
        let interval_ns = 1_000_000_000 / self.rate_hz;
        let start = tokio::time::Instant::now();
        let mut event_id = 0u64;
        let mut seq = 0u64;

        debug!(
            source_id = self.source_id,
            rate_hz = self.rate_hz,
            "Source started"
        );

        while start.elapsed() < duration {
            let t_gen_ns = start.elapsed().as_nanos() as u64;
            
            // Générer un fragment
            let payload_bytes = match &self.payload_config {
                PayloadConfig::Uniform { min, max } => {
                    self.rng.gen_range(*min..=*max)
                }
                PayloadConfig::Fixed { size } => *size,
            };

            let fragment = Fragment::new(
                event_id,
                self.source_id,
                seq,
                payload_bytes,
                t_gen_ns,
            );

            trace!(
                source_id = self.source_id,
                event_id = event_id,
                seq = seq,
                payload_bytes = payload_bytes,
                "Fragment generated"
            );

            if self.tx.send(fragment).is_err() {
                debug!(source_id = self.source_id, "Receiver dropped, stopping source");
                break;
            }

            // Incrémenter event_id de manière plus cohérente
            // Chaque source génère un event_id toutes les secondes environ
            event_id = seq / self.rate_hz;
            seq += 1;

            // Attendre l'intervalle suivant (approximatif avec Poisson serait mieux mais on reste simple)
            let next_interval = Duration::from_nanos(interval_ns);
            tokio::time::sleep(next_interval).await;
        }

        debug!(source_id = self.source_id, "Source finished");
    }
}

pub async fn spawn_sources(
    config: &Config,
    seed: u64,
    tx: mpsc::UnboundedSender<Fragment>,
) -> Vec<tokio::task::JoinHandle<()>> {
    let mut handles = Vec::new();
    let duration = Duration::from_secs(config.run_seconds);

    for source_id in 0..config.sources.count {
        let mut source = Source::new(source_id, config, seed, tx.clone());
        let handle = tokio::spawn(async move {
            source.run(duration).await;
        });
        handles.push(handle);
    }

    handles
}

