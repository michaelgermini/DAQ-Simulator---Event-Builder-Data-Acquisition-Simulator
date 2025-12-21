mod builder;
mod config;
mod link;
mod metrics;
mod model;
mod sink;
mod source;

use clap::Parser;
use config::Config;
use metrics::MetricsCollector;
use metrics_exporter_prometheus::PrometheusBuilder;
use tokio::time::Instant;
use tokio::sync::mpsc;
use tracing::{info, Level};

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Configuration YAML file
    #[arg(short, long, default_value = "config.yaml")]
    config: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    // Charger la configuration
    let config = match std::fs::metadata(&args.config) {
        Ok(_) => Config::from_file(&args.config)?,
        Err(_) => {
            eprintln!("Config file '{}' not found, using defaults", args.config);
            Config::default()
        }
    };

    // Initialiser le seed RNG
    let seed = config.seed.unwrap_or(rand::random());

    // Initialiser le logging
    if config.metrics.log_json {
        tracing_subscriber::fmt()
            .json()
            .with_max_level(Level::INFO)
            .init();
    } else {
        tracing_subscriber::fmt()
            .with_max_level(Level::INFO)
            .init();
    }

    info!(
        seed = seed,
        sources = config.sources.count,
        rate_hz = config.sources.rate_hz_per_source,
        run_seconds = config.run_seconds,
        "Starting DAQ simulator"
    );

    // Initialiser Prometheus exporter
    let builder = PrometheusBuilder::new();
    let handle = builder
        .with_http_listener(([0, 0, 0, 0], config.metrics.prometheus_port))
        .install()?;

    info!(
        port = config.metrics.prometheus_port,
        "Prometheus metrics endpoint started at http://0.0.0.0:{}/metrics",
        config.metrics.prometheus_port
    );

    // Créer les channels
    let (fragment_tx, fragment_rx) = mpsc::unbounded_channel();
    let (builder_tx, builder_rx) = mpsc::unbounded_channel();
    let (event_tx, event_rx) = mpsc::unbounded_channel();

    // Créer le collecteur de métriques
    let metrics = MetricsCollector::new();
    
    // S'assurer que les métriques de base sont visibles dès le démarrage
    // en les initialisant explicitement
    metrics.update_inflight_events(0);

    // Lancer le réseau (link)
    let network_link = link::NetworkLink::new(config.network.clone(), seed);
    let link_handle = tokio::spawn(async move {
        network_link.process(fragment_rx, builder_tx).await;
    });

    // Lancer le Event Builder
    let builder_config = config.builder.clone();
    let builder = builder::EventBuilder::new(builder_config, seed, event_tx.clone())
        .with_metrics(metrics.clone());
    let start_time = Instant::now();
    let builder_handle = tokio::spawn(async move {
        builder.run(builder_rx, start_time).await;
    });

    // Lancer le sink
    let sink = sink::Sink::new(metrics.clone());
    let sink_handle = tokio::spawn(async move {
        sink.run(event_rx).await;
    });

    // Lancer les sources
    let source_handles = source::spawn_sources(&config, seed, fragment_tx).await;

    info!("All components started, running simulation...");

    // Attendre que les sources finissent
    for handle in source_handles {
        let _ = handle.await;
    }

    info!("Sources finished, waiting for pipeline to drain...");

    // Le channel des fragments sera fermé automatiquement quand toutes les sources
    // et le fragment_tx sont dropped (ce qui se passe naturellement ici)

    // Attendre que le réseau et le builder finissent
    let _ = link_handle.await;
    let _ = builder_handle.await;

    // Le channel des événements sera fermé automatiquement

    // Attendre que le sink finisse
    let _ = sink_handle.await;

    // Afficher le résumé
    metrics.print_summary();

    // Garder le serveur Prometheus en vie un peu plus longtemps
    info!("Keeping Prometheus endpoint alive. Press Ctrl+C to exit.");
    tokio::signal::ctrl_c().await?;

    let _ = handle;
    Ok(())
}

