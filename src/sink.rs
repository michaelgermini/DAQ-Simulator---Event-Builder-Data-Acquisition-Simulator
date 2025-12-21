use crate::metrics::MetricsCollector;
use crate::model::{AssembledEvent, EventStatus};
use tokio::sync::mpsc;
use tracing::debug;

pub struct Sink {
    metrics: MetricsCollector,
}

impl Sink {
    pub fn new(metrics: MetricsCollector) -> Self {
        Self { metrics }
    }

    pub async fn run(self, mut rx: mpsc::UnboundedReceiver<AssembledEvent>) {
        debug!("Sink started");

        while let Some(event) = rx.recv().await {
            self.process_event(event);
        }

        debug!("Sink finished");
    }

    fn process_event(&self, event: AssembledEvent) {
        let status_str = match event.status {
            EventStatus::Complete => "complete",
            EventStatus::Timeout => "timeout",
            EventStatus::Dropped => "dropped",
            EventStatus::Partial => "partial",
        };

        self.metrics.record_event(
            event.latency_ns(),
            event.total_bytes,
            status_str,
        );

        // Log structuré optionnel pour debug
        debug!(
            event_id = event.event_id,
            status = ?event.status,
            n_fragments = event.n_fragments_received,
            bytes = event.total_bytes,
            latency_ms = event.latency_ms(),
            "Event processed"
        );
    }
}

