use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub run_seconds: u64,
    pub seed: Option<u64>,
    pub sources: SourcesConfig,
    pub network: NetworkConfig,
    pub builder: BuilderConfig,
    pub metrics: MetricsConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourcesConfig {
    pub count: u16,
    pub rate_hz_per_source: u64,
    pub payload_bytes: PayloadConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum PayloadConfig {
    #[serde(rename = "uniform")]
    Uniform { min: usize, max: usize },
    #[serde(rename = "fixed")]
    Fixed { size: usize },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConfig {
    pub latency_ms_mean: f64,
    pub latency_ms_jitter: f64,
    pub drop_prob: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuilderConfig {
    pub expected_sources: u16,
    pub event_timeout_ms: u64,
    pub max_inflight_events: usize,
    #[serde(default = "default_drop_policy")]
    pub drop_policy: DropPolicy,
}

fn default_drop_policy() -> DropPolicy {
    DropPolicy::Oldest
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DropPolicy {
    Oldest,
    Random,
    RejectNew,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsConfig {
    pub prometheus_port: u16,
    pub log_json: bool,
}

impl Config {
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn std::error::Error>> {
        let content = std::fs::read_to_string(path)?;
        let config: Config = serde_yaml::from_str(&content)?;
        Ok(config)
    }

    pub fn default() -> Self {
        Self {
            run_seconds: 30,
            seed: Some(42),
            sources: SourcesConfig {
                count: 8,
                rate_hz_per_source: 5000,
                payload_bytes: PayloadConfig::Uniform { min: 200, max: 1200 },
            },
            network: NetworkConfig {
                latency_ms_mean: 2.0,
                latency_ms_jitter: 1.0,
                drop_prob: 0.0005,
            },
            builder: BuilderConfig {
                expected_sources: 8,
                event_timeout_ms: 20,
                max_inflight_events: 200_000,
                drop_policy: DropPolicy::Oldest,
            },
            metrics: MetricsConfig {
                prometheus_port: 9898,
                log_json: true,
            },
        }
    }
}

