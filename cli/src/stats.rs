//! Statistics and analysis for MTF files
//!
//! Provides data exploration and understanding capabilities

use crate::schema::{
    analyze_structure, detect_schema, SchemaDetection, SchemaType, StructuralAnalysis,
};
use anyhow::{Context, Result};
use magenta_telemetry_core::decode;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;

#[derive(Serialize, Deserialize)]
struct FileStats {
    file_path: String,
    file_size_bytes: usize,

    // Packet information
    total_packets: usize,
    avg_packet_size_bytes: f64,

    // Device information
    unique_devices: usize,
    device_ids: Vec<String>,

    // Timestamp analysis
    first_timestamp: Option<i64>,
    last_timestamp: Option<i64>,
    timestamp_range_ms: Option<i64>,
    avg_sampling_interval_ms: Option<f64>,

    // Schema detection
    schema_detection: SchemaDetection,

    // Structural analysis (always present)
    structural_analysis: StructuralAnalysis,

    // Magenta-specific metrics (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    magenta_metrics: Option<MagentaMetrics>,
}

#[derive(Serialize, Deserialize)]
struct MagentaMetrics {
    fields_present: FieldPresence,
    total_possible_fields: usize,
    total_populated_fields: usize,
    data_completeness_percent: f64,
}

#[derive(Serialize, Deserialize)]
struct FieldPresence {
    cpu_usage_percent: usize,
    cpu_temperature: usize,
    cpu_frequency: usize,
    memory_total: usize,
    memory_used: usize,
    memory_available: usize,
    swap_total: usize,
    swap_used: usize,
    disk_total: usize,
    disk_used: usize,
    disk_read_bytes: usize,
    disk_write_bytes: usize,
    network_rx_bytes: usize,
    network_tx_bytes: usize,
    network_rx_packets: usize,
    network_tx_packets: usize,
    uptime_seconds: usize,
}

impl FieldPresence {
    fn new() -> Self {
        Self {
            cpu_usage_percent: 0,
            cpu_temperature: 0,
            cpu_frequency: 0,
            memory_total: 0,
            memory_used: 0,
            memory_available: 0,
            swap_total: 0,
            swap_used: 0,
            disk_total: 0,
            disk_used: 0,
            disk_read_bytes: 0,
            disk_write_bytes: 0,
            network_rx_bytes: 0,
            network_tx_bytes: 0,
            network_rx_packets: 0,
            network_tx_packets: 0,
            uptime_seconds: 0,
        }
    }
}

pub fn run(file_path: &str, json_output: bool) -> Result<()> {
    if !json_output {
        println!("MTF File Statistics");
        println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
        println!();
        println!("File: {}", file_path);
        println!();
    }

    let stats = analyze_file(file_path, json_output)?;

    if json_output {
        println!("{}", serde_json::to_string_pretty(&stats)?);
    } else {
        print_stats(&stats);
    }

    Ok(())
}

fn analyze_file(file_path: &str, quiet: bool) -> Result<FileStats> {
    // Read file
    let bytes =
        fs::read(file_path).with_context(|| format!("Failed to read file: {}", file_path))?;
    let file_size = bytes.len();

    if !quiet {
        print!("Analyzing file... ");
    }

    // Check if framed stream
    let is_framed = bytes.len() >= 3 && bytes[0] != 0x01;

    let stats = if is_framed {
        analyze_framed_stream(&bytes, file_path, file_size)?
    } else {
        analyze_single_packet(&bytes, file_path, file_size)?
    };

    if !quiet {
        println!("✓");
        println!();
    }

    Ok(stats)
}

fn analyze_framed_stream(bytes: &[u8], file_path: &str, file_size: usize) -> Result<FileStats> {
    let mut offset = 0;
    let mut packet_count = 0;
    let mut total_packet_size = 0;
    let mut devices = HashSet::new();
    let mut device_list = Vec::new();
    let mut timestamps = Vec::new();
    let mut field_presence = FieldPresence::new();
    let mut total_fields = 0;
    let mut packets = Vec::new();

    while offset + 2 <= bytes.len() {
        let len = u16::from_le_bytes([bytes[offset], bytes[offset + 1]]) as usize;
        offset += 2;

        if offset + len > bytes.len() {
            break;
        }

        let packet_bytes = &bytes[offset..offset + len];

        if let Ok(telemetry) = decode(packet_bytes) {
            packet_count += 1;
            total_packet_size += len;

            if devices.insert(telemetry.device_id.clone()) {
                device_list.push(telemetry.device_id.clone());
            }

            timestamps.push(telemetry.timestamp);

            // Count fields for Magenta metrics
            let field_count = count_fields(&telemetry, &mut field_presence);
            total_fields += field_count;

            // Store packet for schema analysis
            packets.push(telemetry);
        }

        offset += len;
    }

    timestamps.sort();

    let first_ts = timestamps.first().copied();
    let last_ts = timestamps.last().copied();
    let timestamp_range = match (first_ts, last_ts) {
        (Some(first), Some(last)) => Some(last - first),
        _ => None,
    };

    let avg_sampling = if timestamps.len() > 1 {
        Some(timestamp_range.unwrap() as f64 / (timestamps.len() - 1) as f64)
    } else {
        None
    };

    // Detect schema and analyze structure
    let schema_detection = detect_schema(&packets);
    let structural_analysis = analyze_structure(&packets);

    // Compute Magenta metrics if applicable
    let magenta_metrics = if schema_detection.schema == SchemaType::MagentaTelemetry {
        let total_possible = packet_count * 17; // 17 telemetry fields
        let completeness = if total_possible > 0 {
            (total_fields as f64 / total_possible as f64) * 100.0
        } else {
            0.0
        };

        Some(MagentaMetrics {
            fields_present: field_presence,
            total_possible_fields: total_possible,
            total_populated_fields: total_fields,
            data_completeness_percent: completeness,
        })
    } else {
        None
    };

    Ok(FileStats {
        file_path: file_path.to_string(),
        file_size_bytes: file_size,
        total_packets: packet_count,
        avg_packet_size_bytes: if packet_count > 0 {
            total_packet_size as f64 / packet_count as f64
        } else {
            0.0
        },
        unique_devices: devices.len(),
        device_ids: device_list,
        first_timestamp: first_ts,
        last_timestamp: last_ts,
        timestamp_range_ms: timestamp_range,
        avg_sampling_interval_ms: avg_sampling,
        schema_detection,
        structural_analysis,
        magenta_metrics,
    })
}

fn analyze_single_packet(bytes: &[u8], file_path: &str, file_size: usize) -> Result<FileStats> {
    let telemetry = decode(bytes)
        .map_err(|e| anyhow::anyhow!(e))
        .context("Failed to decode MTF packet")?;

    let mut field_presence = FieldPresence::new();
    let field_count = count_fields(&telemetry, &mut field_presence);

    // Detect schema and analyze structure
    let packets = vec![telemetry.clone()];
    let schema_detection = detect_schema(&packets);
    let structural_analysis = analyze_structure(&packets);

    // Compute Magenta metrics if applicable
    let magenta_metrics = if schema_detection.schema == SchemaType::MagentaTelemetry {
        Some(MagentaMetrics {
            fields_present: field_presence,
            total_possible_fields: 17,
            total_populated_fields: field_count,
            data_completeness_percent: (field_count as f64 / 17.0) * 100.0,
        })
    } else {
        None
    };

    Ok(FileStats {
        file_path: file_path.to_string(),
        file_size_bytes: file_size,
        total_packets: 1,
        avg_packet_size_bytes: file_size as f64,
        unique_devices: 1,
        device_ids: vec![telemetry.device_id.clone()],
        first_timestamp: Some(telemetry.timestamp),
        last_timestamp: Some(telemetry.timestamp),
        timestamp_range_ms: Some(0),
        avg_sampling_interval_ms: None,
        schema_detection,
        structural_analysis,
        magenta_metrics,
    })
}

fn count_fields(
    telemetry: &magenta_telemetry_core::TelemetryData,
    presence: &mut FieldPresence,
) -> usize {
    let mut count = 0;

    if telemetry.cpu_usage_percent.is_some() {
        presence.cpu_usage_percent += 1;
        count += 1;
    }
    if telemetry.cpu_temperature.is_some() {
        presence.cpu_temperature += 1;
        count += 1;
    }
    if telemetry.cpu_frequency.is_some() {
        presence.cpu_frequency += 1;
        count += 1;
    }
    if telemetry.memory_total.is_some() {
        presence.memory_total += 1;
        count += 1;
    }
    if telemetry.memory_used.is_some() {
        presence.memory_used += 1;
        count += 1;
    }
    if telemetry.memory_available.is_some() {
        presence.memory_available += 1;
        count += 1;
    }
    if telemetry.swap_total.is_some() {
        presence.swap_total += 1;
        count += 1;
    }
    if telemetry.swap_used.is_some() {
        presence.swap_used += 1;
        count += 1;
    }
    if telemetry.disk_total.is_some() {
        presence.disk_total += 1;
        count += 1;
    }
    if telemetry.disk_used.is_some() {
        presence.disk_used += 1;
        count += 1;
    }
    if telemetry.disk_read_bytes.is_some() {
        presence.disk_read_bytes += 1;
        count += 1;
    }
    if telemetry.disk_write_bytes.is_some() {
        presence.disk_write_bytes += 1;
        count += 1;
    }
    if telemetry.network_rx_bytes.is_some() {
        presence.network_rx_bytes += 1;
        count += 1;
    }
    if telemetry.network_tx_bytes.is_some() {
        presence.network_tx_bytes += 1;
        count += 1;
    }
    if telemetry.network_rx_packets.is_some() {
        presence.network_rx_packets += 1;
        count += 1;
    }
    if telemetry.network_tx_packets.is_some() {
        presence.network_tx_packets += 1;
        count += 1;
    }
    if telemetry.uptime_seconds.is_some() {
        presence.uptime_seconds += 1;
        count += 1;
    }

    count
}

fn print_stats(stats: &FileStats) {
    println!("File Information:");
    println!(
        "  Size: {} bytes ({:.2} MB)",
        stats.file_size_bytes,
        stats.file_size_bytes as f64 / 1_048_576.0
    );
    println!("  Total packets: {}", stats.total_packets);
    println!(
        "  Average packet size: {:.1} bytes",
        stats.avg_packet_size_bytes
    );
    println!();

    println!("Schema Detection:");
    println!("  Type: {}", stats.schema_detection.schema);
    if stats.schema_detection.schema != SchemaType::Generic {
        println!(
            "  Confidence: {:.1}%",
            stats.schema_detection.confidence * 100.0
        );
    }
    println!("  Analysis: {}", stats.schema_detection.reason);
    println!();

    println!("Device Information:");
    println!("  Unique devices: {}", stats.unique_devices);
    for (i, device) in stats.device_ids.iter().enumerate() {
        if i < 5 {
            println!("    - {}", device);
        } else if i == 5 {
            println!("    ... and {} more", stats.device_ids.len() - 5);
            break;
        }
    }
    println!();

    if let Some(first_ts) = stats.first_timestamp {
        println!("⏱ Timestamp Analysis:");
        println!("  First timestamp: {}", first_ts);
        if let Some(last_ts) = stats.last_timestamp {
            println!("  Last timestamp: {}", last_ts);
        }
        if let Some(range) = stats.timestamp_range_ms {
            println!(
                "  Range: {} ms ({:.2} hours)",
                range,
                range as f64 / 3_600_000.0
            );
        }
        if let Some(avg_interval) = stats.avg_sampling_interval_ms {
            println!(
                "  Avg sampling interval: {:.2} ms (~{:.2} Hz)",
                avg_interval,
                1000.0 / avg_interval
            );
        }
        println!();
    }

    // Print structural analysis
    print_structural_analysis(&stats.structural_analysis, stats.total_packets);

    // Print Magenta-specific metrics if detected
    if let Some(ref metrics) = stats.magenta_metrics {
        println!(
            "📊 Magenta Field Presence (out of {} packets):",
            stats.total_packets
        );
        print_field_stat(
            "CPU Usage",
            metrics.fields_present.cpu_usage_percent,
            stats.total_packets,
        );
        print_field_stat(
            "CPU Temperature",
            metrics.fields_present.cpu_temperature,
            stats.total_packets,
        );
        print_field_stat(
            "CPU Frequency",
            metrics.fields_present.cpu_frequency,
            stats.total_packets,
        );
        print_field_stat(
            "Memory Total",
            metrics.fields_present.memory_total,
            stats.total_packets,
        );
        print_field_stat(
            "Memory Used",
            metrics.fields_present.memory_used,
            stats.total_packets,
        );
        print_field_stat(
            "Memory Available",
            metrics.fields_present.memory_available,
            stats.total_packets,
        );
        print_field_stat(
            "Disk Total",
            metrics.fields_present.disk_total,
            stats.total_packets,
        );
        print_field_stat(
            "Disk Used",
            metrics.fields_present.disk_used,
            stats.total_packets,
        );
        print_field_stat(
            "Network RX",
            metrics.fields_present.network_rx_bytes,
            stats.total_packets,
        );
        print_field_stat(
            "Network TX",
            metrics.fields_present.network_tx_bytes,
            stats.total_packets,
        );
        print_field_stat(
            "Uptime",
            metrics.fields_present.uptime_seconds,
            stats.total_packets,
        );
        println!();

        println!("✅ Data Completeness:");
        println!(
            "  Populated fields: {} / {}",
            metrics.total_populated_fields, metrics.total_possible_fields
        );
        println!("  Completeness: {:.1}%", metrics.data_completeness_percent);
        println!();
    }

    println!("💡 Tip: Use --json flag for machine-readable output");
}

fn print_structural_analysis(analysis: &StructuralAnalysis, _total_packets: usize) {
    println!("📊 Structural Analysis:");
    println!("  Unique field names: {}", analysis.unique_field_count);

    // Show sample of field names (first 10)
    if !analysis.unique_field_names.is_empty() {
        print!("    Fields: ");
        for (i, field) in analysis.unique_field_names.iter().enumerate() {
            if i < 10 {
                print!("{}", field);
                if i < 9 && i < analysis.unique_field_names.len() - 1 {
                    print!(", ");
                }
            } else {
                print!("... and {} more", analysis.unique_field_names.len() - 10);
                break;
            }
        }
        println!();
    }

    println!(
        "  Total field instances: {}",
        analysis.total_field_instances
    );
    println!(
        "  Average fields per packet: {:.1}",
        analysis.avg_fields_per_packet
    );
    println!();

    if !analysis.type_distribution.is_empty() {
        println!("  Type Distribution:");
        let mut types: Vec<_> = analysis.type_distribution.iter().collect();
        types.sort_by(|a, b| b.1.count.cmp(&a.1.count));

        for (type_name, stats) in types.iter().take(10) {
            let bar_width = 20;
            let filled = ((stats.percentage / 100.0) * bar_width as f64) as usize;
            let bar: String = "█".repeat(filled) + &"░".repeat(bar_width - filled);
            println!(
                "    {:<12} {} {:>6} ({:5.1}%)",
                type_name, bar, stats.count, stats.percentage
            );
        }
        println!();
    }

    println!("  Nesting:");
    println!("    Maximum depth: {} levels", analysis.max_nesting_depth);
    println!(
        "    Average depth: {:.1} levels",
        analysis.avg_nesting_depth
    );
    println!();

    if analysis.objects_found > 0 || analysis.arrays_found > 0 {
        println!("  Containers:");
        if analysis.objects_found > 0 {
            println!("    Objects: {}", analysis.objects_found);
        }
        if analysis.arrays_found > 0 {
            println!("    Arrays: {}", analysis.arrays_found);
        }
        println!();
    }

    if let Some(avg_len) = analysis.string_avg_length {
        println!("  Value Statistics:");
        println!("    Strings: avg length {:.1} chars", avg_len);
        if analysis.null_values > 0 {
            println!("    Null values: {}", analysis.null_values);
        }
        println!();
    }
}

fn print_field_stat(name: &str, count: usize, total: usize) {
    let percent = if total > 0 {
        (count as f64 / total as f64) * 100.0
    } else {
        0.0
    };

    let bar_width = 20;
    let filled = ((percent / 100.0) * bar_width as f64) as usize;
    let bar: String = "█".repeat(filled) + &"░".repeat(bar_width - filled);

    println!(
        "  {:<20} {} {:>6}/{:<6} ({:5.1}%)",
        name, bar, count, total, percent
    );
}
