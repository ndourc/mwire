//! Schema-Agnostic Delta Encoding
//!
//! Provides two levels of delta encoding:
//! 1. Legacy TelemetryData delta (Magenta-specific, backward compat)
//! 2. Schema-agnostic record delta on HashMap<String, MtfValue>
//!
//! The schema-agnostic delta engine compares arbitrary key-value records,
//! supporting configurable epsilon significance thresholds per field and type.

use crate::types::{MtfValue, TelemetryData};
use std::collections::HashMap;

// ─── Delta Configuration ────────────────────────────────────────────────────

/// Configuration for schema-agnostic delta encoding
#[derive(Debug, Clone)]
pub struct DeltaConfig {
    /// Number of records between forced full snapshots
    pub snapshot_interval: u16,
    /// Maximum consecutive delta chain length before forcing snapshot
    pub max_chain_length: u16,
    /// Default epsilon for numeric significance (0.0 = exact match)
    pub default_numeric_epsilon: f64,
    /// Per-field epsilon overrides
    pub field_epsilons: HashMap<String, f64>,
}

impl Default for DeltaConfig {
    fn default() -> Self {
        Self {
            snapshot_interval: 10,
            max_chain_length: 20,
            default_numeric_epsilon: 0.0,
            field_epsilons: HashMap::new(),
        }
    }
}

impl DeltaConfig {
    /// Get epsilon threshold for a given field name
    pub fn get_epsilon(&self, field_name: &str) -> f64 {
        self.field_epsilons
            .get(field_name)
            .copied()
            .unwrap_or(self.default_numeric_epsilon)
    }
}

// ─── Schema-Agnostic Delta Functions ────────────────────────────────────────

/// Check if a value change is significant given an epsilon threshold.
/// For non-numeric types, any change is significant.
pub fn is_significant_change(old: &MtfValue, new: &MtfValue, epsilon: f64) -> bool {
    if epsilon <= 0.0 {
        return old != new;
    }
    match (old, new) {
        (MtfValue::F32(a), MtfValue::F32(b)) => (*a as f64 - *b as f64).abs() > epsilon,
        (MtfValue::F64(a), MtfValue::F64(b)) => (a - b).abs() > epsilon,
        (MtfValue::U8(a), MtfValue::U8(b)) => (*a as f64 - *b as f64).abs() > epsilon,
        (MtfValue::U16(a), MtfValue::U16(b)) => (*a as f64 - *b as f64).abs() > epsilon,
        (MtfValue::U32(a), MtfValue::U32(b)) => (*a as f64 - *b as f64).abs() > epsilon,
        (MtfValue::U64(a), MtfValue::U64(b)) => (*a as f64 - *b as f64).abs() > epsilon,
        (MtfValue::I64(a), MtfValue::I64(b)) => (*a as f64 - *b as f64).abs() > epsilon,
        _ => old != new,
    }
}

/// Compute delta between two records (schema-agnostic).
/// Returns only fields that have significantly changed.
/// Fields present in `current` but not `previous` are included.
/// Fields present in `previous` but not `current` emit Null (field removed).
pub fn compute_record_delta(
    previous: &HashMap<String, MtfValue>,
    current: &HashMap<String, MtfValue>,
    config: &DeltaConfig,
) -> HashMap<String, MtfValue> {
    let mut delta = HashMap::new();

    // Changed or new fields
    for (key, new_val) in current {
        match previous.get(key) {
            Some(old_val) => {
                let epsilon = config.get_epsilon(key);
                if is_significant_change(old_val, new_val, epsilon) {
                    delta.insert(key.clone(), new_val.clone());
                }
            }
            None => {
                delta.insert(key.clone(), new_val.clone());
            }
        }
    }

    // Removed fields (present in previous, absent in current)
    for key in previous.keys() {
        if !current.contains_key(key) {
            delta.insert(key.clone(), MtfValue::Null);
        }
    }

    delta
}

/// Apply a delta to a base record to reconstruct full state.
/// Fields in delta overwrite base fields. Fields not in delta are preserved.
pub fn apply_record_delta(
    base: &HashMap<String, MtfValue>,
    delta: &HashMap<String, MtfValue>,
) -> HashMap<String, MtfValue> {
    let mut result = base.clone();
    for (key, value) in delta {
        result.insert(key.clone(), value.clone());
    }
    result
}

// ─── Legacy Magenta TelemetryData Delta (backward compat) ───────────────────

/// Compute delta between two TelemetryData snapshots (Magenta-specific).
/// Returns a new TelemetryData with only changed fields set.
pub fn compute_delta(previous: &TelemetryData, current: &TelemetryData) -> TelemetryData {
    let mut delta = TelemetryData::new(
        current.device_id.clone(),
        current.uuid,
        current.timestamp,
        current.sequence_number,
    );
    delta.compression_type = current.compression_type;
    delta.is_proxied = current.is_proxied;
    delta.is_delta = true;

    macro_rules! delta_field {
        ($field:ident) => {
            if current.$field != previous.$field {
                delta.$field = current.$field.clone();
            }
        };
    }

    delta_field!(cpu_usage_percent);
    delta_field!(cpu_temperature);
    delta_field!(cpu_frequency);
    delta_field!(memory_total);
    delta_field!(memory_used);
    delta_field!(memory_available);
    delta_field!(swap_total);
    delta_field!(swap_used);
    delta_field!(disk_total);
    delta_field!(disk_used);
    delta_field!(disk_read_bytes);
    delta_field!(disk_write_bytes);
    delta_field!(network_rx_bytes);
    delta_field!(network_tx_bytes);
    delta_field!(network_rx_packets);
    delta_field!(network_tx_packets);
    delta_field!(uptime_seconds);

    delta
}

/// Apply delta to base TelemetryData snapshot (Magenta-specific).
pub fn apply_delta(base: &TelemetryData, delta: &TelemetryData) -> TelemetryData {
    let mut result = base.clone();
    result.timestamp = delta.timestamp;
    result.sequence_number = delta.sequence_number;
    result.is_proxied = delta.is_proxied;

    macro_rules! apply_field {
        ($field:ident) => {
            if delta.$field.is_some() {
                result.$field = delta.$field.clone();
            }
        };
    }

    apply_field!(cpu_usage_percent);
    apply_field!(cpu_temperature);
    apply_field!(cpu_frequency);
    apply_field!(memory_total);
    apply_field!(memory_used);
    apply_field!(memory_available);
    apply_field!(swap_total);
    apply_field!(swap_used);
    apply_field!(disk_total);
    apply_field!(disk_used);
    apply_field!(disk_read_bytes);
    apply_field!(disk_write_bytes);
    apply_field!(network_rx_bytes);
    apply_field!(network_tx_bytes);
    apply_field!(network_rx_packets);
    apply_field!(network_tx_packets);
    apply_field!(uptime_seconds);

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── Schema-agnostic delta tests ──

    #[test]
    fn test_record_delta_no_changes() {
        let mut record = HashMap::new();
        record.insert("name".into(), MtfValue::String("Alice".into()));
        record.insert("score".into(), MtfValue::U32(100));

        let delta = compute_record_delta(&record, &record, &DeltaConfig::default());
        assert!(delta.is_empty());
    }

    #[test]
    fn test_record_delta_some_changes() {
        let mut prev = HashMap::new();
        prev.insert("name".into(), MtfValue::String("Alice".into()));
        prev.insert("score".into(), MtfValue::U32(100));

        let mut curr = HashMap::new();
        curr.insert("name".into(), MtfValue::String("Alice".into()));
        curr.insert("score".into(), MtfValue::U32(200));

        let delta = compute_record_delta(&prev, &curr, &DeltaConfig::default());
        assert_eq!(delta.len(), 1);
        assert_eq!(delta.get("score"), Some(&MtfValue::U32(200)));
    }

    #[test]
    fn test_record_delta_new_field() {
        let mut prev = HashMap::new();
        prev.insert("name".into(), MtfValue::String("Alice".into()));

        let mut curr = HashMap::new();
        curr.insert("name".into(), MtfValue::String("Alice".into()));
        curr.insert("age".into(), MtfValue::U8(30));

        let delta = compute_record_delta(&prev, &curr, &DeltaConfig::default());
        assert_eq!(delta.len(), 1);
        assert_eq!(delta.get("age"), Some(&MtfValue::U8(30)));
    }

    #[test]
    fn test_record_delta_removed_field() {
        let mut prev = HashMap::new();
        prev.insert("name".into(), MtfValue::String("Alice".into()));
        prev.insert("age".into(), MtfValue::U8(30));

        let mut curr = HashMap::new();
        curr.insert("name".into(), MtfValue::String("Alice".into()));

        let delta = compute_record_delta(&prev, &curr, &DeltaConfig::default());
        assert_eq!(delta.len(), 1);
        assert_eq!(delta.get("age"), Some(&MtfValue::Null));
    }

    #[test]
    fn test_record_delta_epsilon() {
        let mut config = DeltaConfig::default();
        config.default_numeric_epsilon = 5.0;

        let mut prev = HashMap::new();
        prev.insert("temp".into(), MtfValue::F64(20.0));

        let mut curr = HashMap::new();
        curr.insert("temp".into(), MtfValue::F64(22.0)); // change < epsilon

        let delta = compute_record_delta(&prev, &curr, &config);
        assert!(delta.is_empty()); // Not significant

        let mut curr2 = HashMap::new();
        curr2.insert("temp".into(), MtfValue::F64(26.0)); // change > epsilon
        let delta2 = compute_record_delta(&prev, &curr2, &config);
        assert_eq!(delta2.len(), 1);
    }

    #[test]
    fn test_apply_record_delta() {
        let mut base = HashMap::new();
        base.insert("name".into(), MtfValue::String("Alice".into()));
        base.insert("score".into(), MtfValue::U32(100));

        let mut delta = HashMap::new();
        delta.insert("score".into(), MtfValue::U32(200));

        let result = apply_record_delta(&base, &delta);
        assert_eq!(result.get("name"), Some(&MtfValue::String("Alice".into())));
        assert_eq!(result.get("score"), Some(&MtfValue::U32(200)));
    }

    #[test]
    fn test_record_delta_roundtrip() {
        let mut prev = HashMap::new();
        prev.insert("a".into(), MtfValue::String("hello".into()));
        prev.insert("b".into(), MtfValue::U32(42));
        prev.insert("c".into(), MtfValue::Bool(true));

        let mut curr = HashMap::new();
        curr.insert("a".into(), MtfValue::String("hello".into()));
        curr.insert("b".into(), MtfValue::U32(99));
        curr.insert("c".into(), MtfValue::Bool(false));

        let delta = compute_record_delta(&prev, &curr, &DeltaConfig::default());
        let reconstructed = apply_record_delta(&prev, &delta);

        assert_eq!(reconstructed, curr);
    }

    // ── Legacy Magenta delta tests ──

    #[test]
    fn test_compute_delta_no_changes() {
        let data1 = TelemetryData::sample();
        let data2 = data1.clone();
        let delta = compute_delta(&data1, &data2);
        assert!(delta.is_delta);
        assert!(delta.cpu_usage_percent.is_none());
        assert!(delta.memory_used.is_none());
    }

    #[test]
    fn test_compute_delta_some_changes() {
        let data1 = TelemetryData::sample();
        let mut data2 = data1.clone();
        data2.cpu_usage_percent = Some(75);
        data2.memory_used = Some(9999999999);
        data2.timestamp = 1735686700000;
        data2.sequence_number = 43;

        let delta = compute_delta(&data1, &data2);
        assert!(delta.is_delta);
        assert_eq!(delta.cpu_usage_percent, Some(75));
        assert_eq!(delta.memory_used, Some(9999999999));
        assert!(delta.memory_total.is_none());
    }

    #[test]
    fn test_apply_delta() {
        let base = TelemetryData::sample();
        let mut delta = TelemetryData::new(base.device_id.clone(), base.uuid, 1735686700000, 43);
        delta.is_delta = true;
        delta.cpu_usage_percent = Some(88);
        delta.memory_used = Some(12345678901);

        let result = apply_delta(&base, &delta);
        assert_eq!(result.cpu_usage_percent, Some(88));
        assert_eq!(result.memory_used, Some(12345678901));
        assert_eq!(result.memory_total, base.memory_total);
    }

    #[test]
    fn test_delta_roundtrip() {
        let s1 = TelemetryData::sample();
        let mut s2 = s1.clone();
        s2.cpu_usage_percent = Some(99);
        s2.timestamp += 1000;
        s2.sequence_number += 1;

        let delta = compute_delta(&s1, &s2);
        let reconstructed = apply_delta(&s1, &delta);
        assert_eq!(reconstructed.cpu_usage_percent, s2.cpu_usage_percent);
        assert_eq!(reconstructed.timestamp, s2.timestamp);
    }
}
