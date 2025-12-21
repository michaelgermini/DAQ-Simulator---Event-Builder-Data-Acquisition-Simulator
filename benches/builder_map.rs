use criterion::{black_box, criterion_group, criterion_main, Criterion};
use daq_sim::builder::EventBuilder;
use daq_sim::config::{BuilderConfig, DropPolicy};
use daq_sim::model::Fragment;
use std::time::Instant;
use tokio::sync::mpsc;
use tokio::runtime::Runtime;

fn bench_builder_insert(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();
    
    c.bench_function("builder_insert_fragment", |b| {
        b.to_async(&rt).iter(|| async {
            let (tx, mut rx) = mpsc::unbounded_channel();
            let (event_tx, _event_rx) = mpsc::unbounded_channel();
            
            let config = BuilderConfig {
                expected_sources: 8,
                event_timeout_ms: 1000,
                max_inflight_events: 10000,
                drop_policy: DropPolicy::Oldest,
            };
            
            let mut builder = EventBuilder::new(config, 12345, event_tx);
            let start_time = Instant::now();
            
            // Simuler l'ajout d'un fragment
            let fragment = Fragment::new(
                black_box(1000),
                black_box(0),
                black_box(0),
                black_box(1000),
                0,
            );
            
            builder.handle_fragment(fragment, start_time).await;
            
            // Consommer le channel pour éviter de bloquer
            while let Ok(_) = rx.try_recv() {}
        });
    });
}

criterion_group!(benches, bench_builder_insert);
criterion_main!(benches);

