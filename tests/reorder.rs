use daq_sim::builder::EventBuilder;
use daq_sim::config::{BuilderConfig, DropPolicy, NetworkConfig};
use daq_sim::link::NetworkLink;
use daq_sim::model::{Fragment, EventStatus};
use tokio::sync::mpsc;
use tokio::time::{Duration, Instant};

#[tokio::test]
async fn test_reorder_handling() {
    // Créer les channels
    let (frag_tx, frag_rx) = mpsc::unbounded_channel();
    let (builder_tx, builder_rx) = mpsc::unbounded_channel();
    let (event_tx, mut event_rx) = mpsc::unbounded_channel();

    // Config réseau sans latence pour simplifier
    let network_config = NetworkConfig {
        latency_ms_mean: 0.0,
        latency_ms_jitter: 0.0,
        drop_prob: 0.0,
    };

    // Lancer le réseau
    let link = NetworkLink::new(network_config, 12345);
    let link_handle = tokio::spawn(async move {
        link.process(frag_rx, builder_tx).await;
    });

    // Config builder
    let builder_config = BuilderConfig {
        expected_sources: 3,
        event_timeout_ms: 1000,
        max_inflight_events: 1000,
        drop_policy: DropPolicy::Oldest,
    };

    // Lancer le builder
    let builder = EventBuilder::new(builder_config, 12345, event_tx);
    let start_time = Instant::now();
    let builder_handle = tokio::spawn(async move {
        builder.run(builder_rx, start_time).await;
    });

    // Envoyer des fragments dans un ordre différent (2, 0, 1)
    // pour event_id 1
    let frag2 = Fragment::new(1, 2, 0, 300, 2000000);
    let frag0 = Fragment::new(1, 0, 0, 100, 0);
    let frag1 = Fragment::new(1, 1, 0, 200, 1000000);

    frag_tx.send(frag2).unwrap();
    frag_tx.send(frag0).unwrap();
    frag_tx.send(frag1).unwrap();

    // Fermer le channel des fragments
    drop(frag_tx);

    // Attendre que tout se termine
    link_handle.await.unwrap();
    builder_handle.await.unwrap();

    // Vérifier que l'événement est complet malgré le réordonnancement
    let event = event_rx.recv().await.unwrap();
    assert_eq!(event.event_id, 1);
    assert_eq!(event.status, EventStatus::Complete);
    assert_eq!(event.n_fragments_received, 3);
    assert_eq!(event.total_bytes, 600);
}

#[tokio::test]
async fn test_multiple_events() {
    let (tx, rx) = mpsc::unbounded_channel();
    let (event_tx, mut event_rx) = mpsc::unbounded_channel();

    let config = BuilderConfig {
        expected_sources: 2,
        event_timeout_ms: 1000,
        max_inflight_events: 1000,
        drop_policy: DropPolicy::Oldest,
    };

    let builder = EventBuilder::new(config, 12345, event_tx);
    let start_time = Instant::now();
    let builder_handle = tokio::spawn(async move {
        builder.run(rx, start_time).await;
    });

    // Envoyer des fragments pour 3 événements différents
    // Event 1: complet
    tx.send(Fragment::new(1, 0, 0, 100, 0)).unwrap();
    tx.send(Fragment::new(1, 1, 0, 200, 1000000)).unwrap();

    // Event 2: complet
    tx.send(Fragment::new(2, 0, 0, 150, 2000000)).unwrap();
    tx.send(Fragment::new(2, 1, 0, 250, 3000000)).unwrap();

    // Event 3: partiel (manque source 1)
    tx.send(Fragment::new(3, 0, 0, 120, 4000000)).unwrap();

    drop(tx);

    tokio::time::sleep(Duration::from_millis(1100)).await; // Attendre timeout
    builder_handle.await.unwrap();

    // Collecter tous les événements
    let mut events = Vec::new();
    while let Ok(event) = event_rx.try_recv() {
        events.push(event);
    }

    assert_eq!(events.len(), 3);
    
    let event1 = events.iter().find(|e| e.event_id == 1).unwrap();
    assert_eq!(event1.status, EventStatus::Complete);
    
    let event2 = events.iter().find(|e| e.event_id == 2).unwrap();
    assert_eq!(event2.status, EventStatus::Complete);
    
    let event3 = events.iter().find(|e| e.event_id == 3).unwrap();
    assert!(matches!(event3.status, EventStatus::Partial | EventStatus::Timeout));
}

