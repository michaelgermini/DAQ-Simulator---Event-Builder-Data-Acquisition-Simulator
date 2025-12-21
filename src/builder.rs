use crate::config::{BuilderConfig, DropPolicy};
use crate::model::{AssembledEvent, EventStatus, Fragment, PartialEvent};
use rand::Rng;
use std::collections::HashMap;
use tokio::sync::mpsc;
use tokio::time::Duration;
use tokio::time::Instant;
use tracing::{debug, warn};

pub struct EventBuilder {
    config: BuilderConfig,
    events: HashMap<u64, PartialEvent>,
    rng: rand::rngs::StdRng,
    tx: mpsc::UnboundedSender<AssembledEvent>,
    metrics: Option<crate::metrics::MetricsCollector>,
}

impl EventBuilder {
    pub fn new(config: BuilderConfig, seed: u64, tx: mpsc::UnboundedSender<AssembledEvent>) -> Self {
        use rand::SeedableRng;
        let rng = rand::rngs::StdRng::seed_from_u64(seed.wrapping_add(2000));
        
        Self {
            config,
            events: HashMap::new(),
            rng,
            tx,
            metrics: None,
        }
    }

    pub fn with_metrics(mut self, metrics: crate::metrics::MetricsCollector) -> Self {
        self.metrics = Some(metrics);
        self
    }

    pub async fn run(
        mut self,
        mut rx: mpsc::UnboundedReceiver<Fragment>,
        start_time: Instant,
    ) {
        let _timeout_duration = Duration::from_millis(self.config.event_timeout_ms);
        let mut timeout_check_interval = tokio::time::interval(Duration::from_millis(100));
        timeout_check_interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

        loop {
            tokio::select! {
                // Recevoir un fragment
                fragment_opt = rx.recv() => {
                    match fragment_opt {
                        Some(fragment) => {
                            self.handle_fragment(fragment, start_time).await;
                        }
                        None => {
                            debug!("Fragment channel closed, finishing builder");
                            break;
                        }
                    }
                }

                // Vérifier les timeouts périodiquement
                _ = timeout_check_interval.tick() => {
                    self.check_timeouts(start_time).await;
                }
            }
        }

        // Nettoyer les événements restants
        self.cleanup_remaining(start_time).await;
    }

    async fn handle_fragment(&mut self, fragment: Fragment, start_time: Instant) {
        let t_now_ns = start_time.elapsed().as_nanos() as u64;

        // Vérifier si on doit appliquer backpressure
        if self.events.len() >= self.config.max_inflight_events {
            match self.config.drop_policy {
                DropPolicy::RejectNew => {
                    warn!(
                        event_id = fragment.event_id,
                        "Rejecting new fragment due to buffer full"
                    );
                    return;
                }
                DropPolicy::Oldest => {
                    if let Some(oldest_event_id) = self.events.keys().next().copied() {
                        let partial = self.events.remove(&oldest_event_id).unwrap();
                        self.emit_event(
                            AssembledEvent::from_partial(
                                partial,
                                t_now_ns,
                                EventStatus::Dropped,
                            ),
                            start_time,
                        );
                    }
                }
                DropPolicy::Random => {
                    let keys: Vec<u64> = self.events.keys().copied().collect();
                    if let Some(&random_id) = keys.get(self.rng.gen_range(0..keys.len())) {
                        let partial = self.events.remove(&random_id).unwrap();
                        self.emit_event(
                            AssembledEvent::from_partial(
                                partial,
                                t_now_ns,
                                EventStatus::Dropped,
                            ),
                            start_time,
                        );
                    }
                }
            }
        }

        // Récupérer ou créer l'événement partiel
        let partial = self.events.entry(fragment.event_id).or_insert_with(|| {
            PartialEvent::new(fragment.event_id, self.config.expected_sources)
        });

        // Ajouter le fragment
        partial.add_fragment(fragment.source_id, fragment.payload_bytes, t_now_ns);

        // Vérifier si l'événement est complet
        if partial.is_complete() {
            let partial = self.events.remove(&fragment.event_id).unwrap();
            self.emit_event(
                AssembledEvent::from_partial(partial, t_now_ns, EventStatus::Complete),
                start_time,
            );
        }
    }

    async fn check_timeouts(&mut self, start_time: Instant) {
        let t_now_ns = start_time.elapsed().as_nanos() as u64;
        let timeout_ns = (self.config.event_timeout_ms as u64) * 1_000_000;

        let mut timed_out: Vec<u64> = Vec::new();

        for (&event_id, partial) in &self.events {
            let age_ns = t_now_ns.saturating_sub(partial.t_first_fragment_ns);
            if age_ns > timeout_ns {
                timed_out.push(event_id);
            }
        }

        for event_id in timed_out {
            if let Some(partial) = self.events.remove(&event_id) {
                let status = if partial.n_fragments_received == 0 {
                    EventStatus::Dropped
                } else if partial.n_fragments_received < self.config.expected_sources as usize {
                    EventStatus::Partial
                } else {
                    EventStatus::Timeout // Cas étrange mais possible
                };

                // Mettre à jour les métriques
                if let Some(ref metrics) = self.metrics {
                    metrics.update_inflight_events(self.events.len());
                }

                self.emit_event(
                    AssembledEvent::from_partial(partial, t_now_ns, status),
                    start_time,
                );
            }
        }
    }

    async fn cleanup_remaining(&mut self, start_time: Instant) {
        let t_now_ns = start_time.elapsed().as_nanos() as u64;
        let events: Vec<(u64, PartialEvent)> = self.events.drain().collect();

        for (_, partial) in events {
            let status = if partial.n_fragments_received == 0 {
                EventStatus::Dropped
            } else {
                EventStatus::Partial
            };

            self.emit_event(
                AssembledEvent::from_partial(partial, t_now_ns, status),
                start_time,
            );
        }
    }

    fn emit_event(&self, event: AssembledEvent, _start_time: Instant) {
        if self.tx.send(event).is_err() {
            warn!("Event receiver dropped");
        }
    }
}

