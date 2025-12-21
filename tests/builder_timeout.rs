use daq_sim::builder::EventBuilder;
use daq_sim::config::{BuilderConfig, DropPolicy};
use daq_sim::model::{Fragment, EventStatus};
use tokio::sync::mpsc;
use tokio::time::{Duration, Instant};

#[tokio::test]
async fn test_builder_timeout() {
    let (tx, rx) = mpsc::unbounded_channel();
    let (event_tx, mut event_rx) = mpsc::unbounded_channel();

    let config = BuilderConfig {
        expected_sources: 2,
        event_timeout_ms: 100,
        max_inflight_events: 1000,
        drop_policy: DropPolicy::Oldest,
    };

    let builder = EventBuilder::new(config, 12345, event_tx);
    let start_time = Instant::now();
    let builder_handle = tokio::spawn(async move {
        builder.run(rx, start_time).await;
    });

    // Envoyer un fragment pour event_id 1, source 0 seulement
    let fragment = Fragment::new(1, 0, 0, 100, 0);
    tx.send(fragment).unwrap();

    // Attendre un peu
    tokio::time::sleep(Duration::from_millis(50)).await;

    // Vérifier qu'aucun événement n'est encore émis
    let timeout = tokio::time::timeout(Duration::from_millis(10), event_rx.recv());
    assert!(timeout.await.is_err(), "Event should not be complete yet");

    // Attendre que le timeout se déclenche
    tokio::time::sleep(Duration::from_millis(100)).await;

    // Fermer le channel des fragments
    drop(tx);

    // Attendre que le builder finisse
    builder_handle.await.unwrap();

    // Vérifier qu'un événement timeout/partial a été émis
    let event = event_rx.recv().await.unwrap();
    assert_eq!(event.event_id, 1);
    assert!(matches!(event.status, EventStatus::Partial | EventStatus::Timeout));
    assert_eq!(event.n_fragments_received, 1);
}

#[tokio::test]
async fn test_builder_complete() {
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

    // Envoyer 2 fragments pour event_id 1 (sources 0 et 1)
    let fragment0 = Fragment::new(1, 0, 0, 100, 0);
    let fragment1 = Fragment::new(1, 1, 0, 200, 1000000);

    tx.send(fragment0).unwrap();
    tx.send(fragment1).unwrap();

    // Fermer le channel
    drop(tx);

    // Attendre que le builder finisse
    builder_handle.await.unwrap();

    // Vérifier qu'un événement complet a été émis
    let event = event_rx.recv().await.unwrap();
    assert_eq!(event.event_id, 1);
    assert_eq!(event.status, EventStatus::Complete);
    assert_eq!(event.n_fragments_received, 2);
    assert_eq!(event.total_bytes, 300);
}

