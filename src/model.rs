use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fragment {
    pub event_id: u64,
    pub source_id: u16,
    pub seq: u64,
    pub payload_bytes: usize,
    pub t_gen_ns: u64,
    pub t_arrival_ns: u64,
}

impl Fragment {
    pub fn new(event_id: u64, source_id: u16, seq: u64, payload_bytes: usize, t_gen_ns: u64) -> Self {
        Self {
            event_id,
            source_id,
            seq,
            payload_bytes,
            t_gen_ns,
            t_arrival_ns: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EventStatus {
    Complete,
    Timeout,
    Dropped,
    Partial,
}

#[derive(Debug, Clone)]
pub struct PartialEvent {
    pub event_id: u64,
    pub received_mask: u128,
    pub expected_mask: u128,
    pub total_bytes: usize,
    pub t_first_fragment_ns: u64,
    pub n_fragments_received: usize,
}

impl PartialEvent {
    pub fn new(event_id: u64, expected_sources: u16) -> Self {
        let expected_mask = if expected_sources <= 128 {
            (1u128 << expected_sources) - 1
        } else {
            u128::MAX // Pour >128 sources, on utilise tous les bits
        };
        
        Self {
            event_id,
            received_mask: 0,
            expected_mask,
            total_bytes: 0,
            t_first_fragment_ns: 0,
            n_fragments_received: 0,
        }
    }

    pub fn add_fragment(&mut self, source_id: u16, payload_bytes: usize, t_ns: u64) {
        if self.t_first_fragment_ns == 0 {
            self.t_first_fragment_ns = t_ns;
        }
        
        if source_id < 128 {
            self.received_mask |= 1u128 << source_id;
        }
        
        self.total_bytes += payload_bytes;
        self.n_fragments_received += 1;
    }

    pub fn is_complete(&self) -> bool {
        self.received_mask == self.expected_mask
    }
}

#[derive(Debug, Clone)]
pub struct AssembledEvent {
    pub event_id: u64,
    pub n_fragments_received: usize,
    pub total_bytes: usize,
    pub t_first_fragment_ns: u64,
    pub t_complete_ns: u64,
    pub status: EventStatus,
}

impl AssembledEvent {
    pub fn from_partial(partial: PartialEvent, t_complete_ns: u64, status: EventStatus) -> Self {
        Self {
            event_id: partial.event_id,
            n_fragments_received: partial.n_fragments_received,
            total_bytes: partial.total_bytes,
            t_first_fragment_ns: partial.t_first_fragment_ns,
            t_complete_ns,
            status,
        }
    }

    pub fn latency_ns(&self) -> u64 {
        self.t_complete_ns.saturating_sub(self.t_first_fragment_ns)
    }

    pub fn latency_ms(&self) -> f64 {
        self.latency_ns() as f64 / 1_000_000.0
    }
}

