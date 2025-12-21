use hdrhistogram::Histogram;
use metrics::{counter, histogram, gauge, increment_counter};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct MetricsCollector {
    pub fragments_in_total: Arc<Mutex<u64>>,
    pub fragments_dropped_total: Arc<Mutex<u64>>,
    pub events_complete_total: Arc<Mutex<u64>>,
    pub events_timeout_total: Arc<Mutex<u64>>,
    pub events_dropped_total: Arc<Mutex<u64>>,
    pub events_partial_total: Arc<Mutex<u64>>,
    pub throughput_bytes_total: Arc<Mutex<u64>>,
    pub latency_histogram: Arc<Mutex<Histogram<u64>>>,
}

impl MetricsCollector {
    pub fn new() -> Self {
        let latency_histogram = Histogram::<u64>::new_with_max(60_000_000_000, 3) // 60s max, 3 sig digits
            .expect("Failed to create latency histogram");

        // Initialiser les gauges qui seront toujours visibles
        // (Les compteurs n'apparaîtront qu'après le premier événement, c'est normal pour Prometheus)
        gauge!("inflight_events", 0.0);
        gauge!("builder_queue_depth", 0.0);

        Self {
            fragments_in_total: Arc::new(Mutex::new(0)),
            fragments_dropped_total: Arc::new(Mutex::new(0)),
            events_complete_total: Arc::new(Mutex::new(0)),
            events_timeout_total: Arc::new(Mutex::new(0)),
            events_dropped_total: Arc::new(Mutex::new(0)),
            events_partial_total: Arc::new(Mutex::new(0)),
            throughput_bytes_total: Arc::new(Mutex::new(0)),
            latency_histogram: Arc::new(Mutex::new(latency_histogram)),
        }
    }

    #[allow(dead_code)] // Utilisée pour tracking détaillé des fragments (optionnel)
    pub fn record_fragment_in(&self) {
        let mut count = self.fragments_in_total.lock().unwrap();
        *count += 1;
        counter!("fragments_in_total", 1);
    }

    #[allow(dead_code)] // Utilisée pour tracking détaillé des fragments (optionnel)
    pub fn record_fragment_dropped(&self) {
        let mut count = self.fragments_dropped_total.lock().unwrap();
        *count += 1;
        counter!("fragments_dropped_total", 1);
    }

    pub fn record_event(&self, latency_ns: u64, bytes: usize, status: &str) {
        match status {
            "complete" => {
                let mut count = self.events_complete_total.lock().unwrap();
                *count += 1;
                increment_counter!("events_total", "status" => "complete");
            }
            "timeout" => {
                let mut count = self.events_timeout_total.lock().unwrap();
                *count += 1;
                increment_counter!("events_total", "status" => "timeout");
            }
            "dropped" => {
                let mut count = self.events_dropped_total.lock().unwrap();
                *count += 1;
                increment_counter!("events_total", "status" => "dropped");
            }
            "partial" => {
                let mut count = self.events_partial_total.lock().unwrap();
                *count += 1;
                increment_counter!("events_total", "status" => "partial");
            }
            _ => {}
        }

        // Enregistrer la latence
        let latency_sec = latency_ns as f64 / 1_000_000_000.0;
        histogram!("event_latency_seconds", latency_sec);
        
        if let Ok(mut hist) = self.latency_histogram.lock() {
            let _ = hist.record(latency_ns);
        }

        // Enregistrer le débit
        let mut total = self.throughput_bytes_total.lock().unwrap();
        *total += bytes as u64;
        counter!("throughput_bytes_total", bytes as u64);
    }

    pub fn update_inflight_events(&self, count: usize) {
        gauge!("inflight_events", count as f64);
    }

    #[allow(dead_code)] // Utilisée pour des métriques futures (profondeur de file)
    pub fn update_queue_depth(&self, depth: usize) {
        gauge!("builder_queue_depth", depth as f64);
    }

    pub fn get_latency_percentiles(&self) -> (f64, f64, f64) {
        if let Ok(hist) = self.latency_histogram.lock() {
            let p50 = hist.value_at_percentile(50.0) as f64 / 1_000_000.0; // ms
            let p95 = hist.value_at_percentile(95.0) as f64 / 1_000_000.0; // ms
            let p99 = hist.value_at_percentile(99.0) as f64 / 1_000_000.0; // ms
            (p50, p95, p99)
        } else {
            (0.0, 0.0, 0.0)
        }
    }

    pub fn print_summary(&self) {
        let fragments_in = *self.fragments_in_total.lock().unwrap();
        let fragments_dropped = *self.fragments_dropped_total.lock().unwrap();
        let events_complete = *self.events_complete_total.lock().unwrap();
        let events_timeout = *self.events_timeout_total.lock().unwrap();
        let events_dropped = *self.events_dropped_total.lock().unwrap();
        let events_partial = *self.events_partial_total.lock().unwrap();
        let throughput_bytes = *self.throughput_bytes_total.lock().unwrap();
        let (p50, p95, p99) = self.get_latency_percentiles();

        println!("\n=== Simulation Summary ===");
        println!("Fragments in: {}", fragments_in);
        println!("Fragments dropped: {} ({:.2}%)", 
            fragments_dropped,
            if fragments_in > 0 { 100.0 * fragments_dropped as f64 / fragments_in as f64 } else { 0.0 });
        println!("Events complete: {}", events_complete);
        println!("Events timeout: {}", events_timeout);
        println!("Events dropped: {}", events_dropped);
        println!("Events partial: {}", events_partial);
        println!("Throughput: {:.2} MB", throughput_bytes as f64 / 1_000_000.0);
        println!("Latency p50: {:.2} ms", p50);
        println!("Latency p95: {:.2} ms", p95);
        println!("Latency p99: {:.2} ms", p99);
    }
}

impl Default for MetricsCollector {
    fn default() -> Self {
        Self::new()
    }
}

