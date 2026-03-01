//! Schema detection and validation for MTS-1
//!
//! Provides schema-agnostic analysis and validation capabilities

use magenta_telemetry_core::types::MtfValue;
use magenta_telemetry_core::TelemetryData;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Schema types that can be detected
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SchemaType {
    /// Standard Magenta host telemetry metrics
    MagentaTelemetry,
    /// Arbitrary JSON/MTS-1 data
    Generic,
    /// Custom user-provided schema
    Custom(String),
}

impl std::fmt::Display for SchemaType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SchemaType::MagentaTelemetry => write!(f, "Magenta Host Telemetry"),
            SchemaType::Generic => write!(f, "Generic JSON"),
            SchemaType::Custom(name) => write!(f, "Custom ({})", name),
        }
    }
}

/// Schema detection result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaDetection {
    pub schema: SchemaType,
    pub confidence: f64, // 0.0 - 1.0
    pub reason: String,
}

/// Structural analysis of data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructuralAnalysis {
    /// Unique field names found across all packets
    pub unique_field_names: Vec<String>,
    pub unique_field_count: usize,

    /// Total field instances across all packets
    pub total_field_instances: usize,

    /// Average fields per packet
    pub avg_fields_per_packet: f64,

    /// Type distribution
    pub type_distribution: HashMap<String, TypeStats>,

    /// Nesting analysis
    pub max_nesting_depth: usize,
    pub avg_nesting_depth: f64,

    /// Container statistics
    pub arrays_found: usize,
    pub objects_found: usize,

    /// Value statistics
    pub null_values: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub string_avg_length: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypeStats {
    pub count: usize,
    pub percentage: f64,
}

impl StructuralAnalysis {
    pub fn new() -> Self {
        Self {
            unique_field_names: Vec::new(),
            unique_field_count: 0,
            total_field_instances: 0,
            avg_fields_per_packet: 0.0,
            type_distribution: HashMap::new(),
            max_nesting_depth: 0,
            avg_nesting_depth: 0.0,
            arrays_found: 0,
            objects_found: 0,
            null_values: 0,
            string_avg_length: None,
        }
    }
}

/// Detect schema type from telemetry data
pub fn detect_schema(packets: &[TelemetryData]) -> SchemaDetection {
    if packets.is_empty() {
        return SchemaDetection {
            schema: SchemaType::Generic,
            confidence: 1.0,
            reason: "No packets to analyze".to_string(),
        };
    }

    // Count how many packets have Magenta fields
    let mut magenta_field_count = 0;
    let mut total_checks = 0;

    for packet in packets {
        // Check each Magenta field
        if packet.cpu_usage_percent.is_some() {
            magenta_field_count += 1;
        }
        if packet.cpu_temperature.is_some() {
            magenta_field_count += 1;
        }
        if packet.cpu_frequency.is_some() {
            magenta_field_count += 1;
        }
        if packet.memory_total.is_some() {
            magenta_field_count += 1;
        }
        if packet.memory_used.is_some() {
            magenta_field_count += 1;
        }
        if packet.memory_available.is_some() {
            magenta_field_count += 1;
        }
        if packet.swap_total.is_some() {
            magenta_field_count += 1;
        }
        if packet.swap_used.is_some() {
            magenta_field_count += 1;
        }
        if packet.disk_total.is_some() {
            magenta_field_count += 1;
        }
        if packet.disk_used.is_some() {
            magenta_field_count += 1;
        }
        if packet.disk_read_bytes.is_some() {
            magenta_field_count += 1;
        }
        if packet.disk_write_bytes.is_some() {
            magenta_field_count += 1;
        }
        if packet.network_rx_bytes.is_some() {
            magenta_field_count += 1;
        }
        if packet.network_tx_bytes.is_some() {
            magenta_field_count += 1;
        }
        if packet.network_rx_packets.is_some() {
            magenta_field_count += 1;
        }
        if packet.network_tx_packets.is_some() {
            magenta_field_count += 1;
        }
        if packet.uptime_seconds.is_some() {
            magenta_field_count += 1;
        }

        total_checks += 17;
    }

    let magenta_ratio = if total_checks > 0 {
        magenta_field_count as f64 / total_checks as f64
    } else {
        0.0
    };

    // If >= 30% of possible Magenta fields are present, classify as Magenta telemetry
    if magenta_ratio >= 0.3 {
        SchemaDetection {
            schema: SchemaType::MagentaTelemetry,
            confidence: magenta_ratio,
            reason: format!(
                "{:.1}% of Magenta telemetry fields present",
                magenta_ratio * 100.0
            ),
        }
    } else {
        SchemaDetection {
            schema: SchemaType::Generic,
            confidence: 1.0,
            reason: "No recognized schema pattern detected".to_string(),
        }
    }
}

/// Analyze structural properties of packets
pub fn analyze_structure(packets: &[TelemetryData]) -> StructuralAnalysis {
    let mut analysis = StructuralAnalysis::new();

    if packets.is_empty() {
        return analysis;
    }

    let mut field_names = HashSet::new();
    let mut total_fields = 0;
    let mut total_depth = 0;
    let mut total_string_length = 0usize;
    let mut string_count = 0usize;
    let mut type_counts: HashMap<String, usize> = HashMap::new();

    for packet in packets {
        let mut packet_fields = 0;
        let mut packet_depth = 0;

        // Analyze Magenta fields if present
        if packet.cpu_usage_percent.is_some() {
            field_names.insert("cpu_usage_percent".to_string());
            packet_fields += 1;
            *type_counts.entry("U8".to_string()).or_insert(0) += 1;
        }
        if packet.cpu_temperature.is_some() {
            field_names.insert("cpu_temperature".to_string());
            packet_fields += 1;
            *type_counts.entry("F32".to_string()).or_insert(0) += 1;
        }
        if packet.cpu_frequency.is_some() {
            field_names.insert("cpu_frequency".to_string());
            packet_fields += 1;
            *type_counts.entry("U32".to_string()).or_insert(0) += 1;
        }
        if packet.memory_total.is_some() {
            field_names.insert("memory_total".to_string());
            packet_fields += 1;
            *type_counts.entry("U64".to_string()).or_insert(0) += 1;
        }
        if packet.memory_used.is_some() {
            field_names.insert("memory_used".to_string());
            packet_fields += 1;
            *type_counts.entry("U64".to_string()).or_insert(0) += 1;
        }
        if packet.memory_available.is_some() {
            field_names.insert("memory_available".to_string());
            packet_fields += 1;
            *type_counts.entry("U64".to_string()).or_insert(0) += 1;
        }
        if packet.swap_total.is_some() {
            field_names.insert("swap_total".to_string());
            packet_fields += 1;
            *type_counts.entry("U64".to_string()).or_insert(0) += 1;
        }
        if packet.swap_used.is_some() {
            field_names.insert("swap_used".to_string());
            packet_fields += 1;
            *type_counts.entry("U64".to_string()).or_insert(0) += 1;
        }
        if packet.disk_total.is_some() {
            field_names.insert("disk_total".to_string());
            packet_fields += 1;
            *type_counts.entry("U64".to_string()).or_insert(0) += 1;
        }
        if packet.disk_used.is_some() {
            field_names.insert("disk_used".to_string());
            packet_fields += 1;
            *type_counts.entry("U64".to_string()).or_insert(0) += 1;
        }
        if packet.disk_read_bytes.is_some() {
            field_names.insert("disk_read_bytes".to_string());
            packet_fields += 1;
            *type_counts.entry("U64".to_string()).or_insert(0) += 1;
        }
        if packet.disk_write_bytes.is_some() {
            field_names.insert("disk_write_bytes".to_string());
            packet_fields += 1;
            *type_counts.entry("U64".to_string()).or_insert(0) += 1;
        }
        if packet.network_rx_bytes.is_some() {
            field_names.insert("network_rx_bytes".to_string());
            packet_fields += 1;
            *type_counts.entry("U64".to_string()).or_insert(0) += 1;
        }
        if packet.network_tx_bytes.is_some() {
            field_names.insert("network_tx_bytes".to_string());
            packet_fields += 1;
            *type_counts.entry("U64".to_string()).or_insert(0) += 1;
        }
        if packet.network_rx_packets.is_some() {
            field_names.insert("network_rx_packets".to_string());
            packet_fields += 1;
            *type_counts.entry("U64".to_string()).or_insert(0) += 1;
        }
        if packet.network_tx_packets.is_some() {
            field_names.insert("network_tx_packets".to_string());
            packet_fields += 1;
            *type_counts.entry("U64".to_string()).or_insert(0) += 1;
        }
        if packet.uptime_seconds.is_some() {
            field_names.insert("uptime_seconds".to_string());
            packet_fields += 1;
            *type_counts.entry("U64".to_string()).or_insert(0) += 1;
        }

        // Analyze dynamic payload
        if !packet.payload.is_empty() {
            let (fields, depth, strings, str_count) = analyze_value_recursive(
                &MtfValue::Object(
                    packet
                        .payload
                        .iter()
                        .map(|(k, v)| (k.clone(), MtfValue::from(v.clone())))
                        .collect(),
                ),
                &mut field_names,
                &mut type_counts,
                &mut analysis,
                1,
            );
            packet_fields += fields;
            packet_depth = packet_depth.max(depth);
            total_string_length += strings;
            string_count += str_count;
        }

        total_fields += packet_fields;
        total_depth += packet_depth;
    }

    // Compile results
    analysis.unique_field_names = field_names.iter().cloned().collect();
    analysis.unique_field_names.sort();
    analysis.unique_field_count = field_names.len();
    analysis.total_field_instances = total_fields;
    analysis.avg_fields_per_packet = total_fields as f64 / packets.len() as f64;
    analysis.avg_nesting_depth = total_depth as f64 / packets.len() as f64;

    // Calculate type percentages
    for (type_name, count) in type_counts {
        let percentage = (count as f64 / total_fields as f64) * 100.0;
        analysis
            .type_distribution
            .insert(type_name, TypeStats { count, percentage });
    }

    if string_count > 0 {
        analysis.string_avg_length = Some(total_string_length as f64 / string_count as f64);
    }

    analysis
}

/// Recursively analyze a value
fn analyze_value_recursive(
    value: &MtfValue,
    field_names: &mut HashSet<String>,
    type_counts: &mut HashMap<String, usize>,
    analysis: &mut StructuralAnalysis,
    depth: usize,
) -> (usize, usize, usize, usize) {
    let mut fields = 0;
    let mut max_depth = depth;
    let mut string_length = 0;
    let mut string_count = 0;

    match value {
        MtfValue::Null => {
            *type_counts.entry("Null".to_string()).or_insert(0) += 1;
            analysis.null_values += 1;
            fields += 1;
        }
        MtfValue::Bool(_) => {
            *type_counts.entry("Bool".to_string()).or_insert(0) += 1;
            fields += 1;
        }
        MtfValue::U8(_) => {
            *type_counts.entry("U8".to_string()).or_insert(0) += 1;
            fields += 1;
        }
        MtfValue::U16(_) => {
            *type_counts.entry("U16".to_string()).or_insert(0) += 1;
            fields += 1;
        }
        MtfValue::U32(_) => {
            *type_counts.entry("U32".to_string()).or_insert(0) += 1;
            fields += 1;
        }
        MtfValue::U64(_) => {
            *type_counts.entry("U64".to_string()).or_insert(0) += 1;
            fields += 1;
        }
        MtfValue::I64(_) => {
            *type_counts.entry("I64".to_string()).or_insert(0) += 1;
            fields += 1;
        }
        MtfValue::F32(_) => {
            *type_counts.entry("F32".to_string()).or_insert(0) += 1;
            fields += 1;
        }
        MtfValue::F64(_) => {
            *type_counts.entry("F64".to_string()).or_insert(0) += 1;
            fields += 1;
        }
        MtfValue::String(s) => {
            *type_counts.entry("String".to_string()).or_insert(0) += 1;
            string_length += s.len();
            string_count += 1;
            fields += 1;
        }
        MtfValue::Binary(_) => {
            *type_counts.entry("Binary".to_string()).or_insert(0) += 1;
            fields += 1;
        }
        MtfValue::Array(arr) => {
            *type_counts.entry("Array".to_string()).or_insert(0) += 1;
            analysis.arrays_found += 1;
            fields += 1;

            for item in arr {
                let (f, d, sl, sc) =
                    analyze_value_recursive(item, field_names, type_counts, analysis, depth + 1);
                fields += f;
                max_depth = max_depth.max(d);
                string_length += sl;
                string_count += sc;
            }
        }
        MtfValue::Object(obj) => {
            *type_counts.entry("Object".to_string()).or_insert(0) += 1;
            analysis.objects_found += 1;

            for (key, val) in obj {
                field_names.insert(key.clone());
                let (f, d, sl, sc) =
                    analyze_value_recursive(val, field_names, type_counts, analysis, depth + 1);
                fields += f;
                max_depth = max_depth.max(d);
                string_length += sl;
                string_count += sc;
            }
        }
    }

    analysis.max_nesting_depth = analysis.max_nesting_depth.max(max_depth);

    (fields, max_depth, string_length, string_count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_magenta_schema() {
        let mut packet = TelemetryData::sample();
        let packets = vec![packet];

        let detection = detect_schema(&packets);
        assert_eq!(detection.schema, SchemaType::MagentaTelemetry);
        assert!(detection.confidence > 0.9);
    }

    #[test]
    fn test_detect_generic_schema() {
        let mut packet = TelemetryData::new("test".to_string(), [0; 16], 1234567890, 1);
        packet
            .payload
            .insert("custom_field".to_string(), serde_json::json!("value"));
        let packets = vec![packet];

        let detection = detect_schema(&packets);
        assert_eq!(detection.schema, SchemaType::Generic);
    }

    #[test]
    fn test_structural_analysis() {
        let mut packet = TelemetryData::new("test".to_string(), [0; 16], 1234567890, 1);
        packet
            .payload
            .insert("field1".to_string(), serde_json::json!(42));
        packet
            .payload
            .insert("field2".to_string(), serde_json::json!("hello"));
        let packets = vec![packet];

        let analysis = analyze_structure(&packets);
        assert!(analysis.unique_field_count >= 2);
        assert!(analysis.total_field_instances >= 2);
    }
}
