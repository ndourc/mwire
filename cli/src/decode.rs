//! Decode MTF binary to JSON

use anyhow::{Context, Result};
use magenta_telemetry_core::decode;
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Debug, Serialize, Deserialize)]
struct JsonTelemetry {
    device_id: String,
    uuid: String,
    timestamp: i64,
    sequence_number: u32,
    cpu_usage_percent: Option<u8>,
    cpu_temperature: Option<f32>,
    cpu_frequency: Option<u32>,
    memory_total: Option<u64>,
    memory_used: Option<u64>,
    memory_available: Option<u64>,
    swap_total: Option<u64>,
    swap_used: Option<u64>,
    disk_total: Option<u64>,
    disk_used: Option<u64>,
    disk_read_bytes: Option<u64>,
    disk_write_bytes: Option<u64>,
    network_rx_bytes: Option<u64>,
    network_tx_bytes: Option<u64>,
    network_rx_packets: Option<u64>,
    network_tx_packets: Option<u64>,
    uptime_seconds: Option<u64>,
    is_proxied: bool,
    is_delta: bool,
    compression: String,
}

pub fn run(input_path: &str, output_path: &str, pretty: bool) -> Result<()> {
    // Read MTF binary file
    let bytes = fs::read(input_path)
        .with_context(|| format!("Failed to read input file: {}", input_path))?;

    // Decode
    let telemetry = decode(&bytes)
        .map_err(|e| anyhow::anyhow!(e))
        .context("Failed to decode MTF data")?;

    // Convert to JSON struct
    let json_telem = JsonTelemetry {
        device_id: telemetry.device_id.clone(),
        uuid: format_uuid(&telemetry.uuid),
        timestamp: telemetry.timestamp,
        sequence_number: telemetry.sequence_number,
        cpu_usage_percent: telemetry.cpu_usage_percent,
        cpu_temperature: telemetry.cpu_temperature,
        cpu_frequency: telemetry.cpu_frequency,
        memory_total: telemetry.memory_total,
        memory_used: telemetry.memory_used,
        memory_available: telemetry.memory_available,
        swap_total: telemetry.swap_total,
        swap_used: telemetry.swap_used,
        disk_total: telemetry.disk_total,
        disk_used: telemetry.disk_used,
        disk_read_bytes: telemetry.disk_read_bytes,
        disk_write_bytes: telemetry.disk_write_bytes,
        network_rx_bytes: telemetry.network_rx_bytes,
        network_tx_bytes: telemetry.network_tx_bytes,
        network_rx_packets: telemetry.network_rx_packets,
        network_tx_packets: telemetry.network_tx_packets,
        uptime_seconds: telemetry.uptime_seconds,
        is_proxied: telemetry.is_proxied,
        is_delta: telemetry.is_delta,
        compression: format!("{:?}", telemetry.compression_type),
    };

    // Serialize to JSON
    let json_output = if pretty {
        serde_json::to_string_pretty(&json_telem)?
    } else {
        serde_json::to_string(&json_telem)?
    };

    // Write output
    fs::write(output_path, json_output)
        .with_context(|| format!("Failed to write output file: {}", output_path))?;

    println!("✓ Decoded {} bytes to {}", bytes.len(), output_path);
    println!("  Device: {}", telemetry.device_id);
    println!("  Timestamp: {}", telemetry.timestamp);
    println!("  Sequence: {}", telemetry.sequence_number);

    Ok(())
}

fn format_uuid(uuid: &[u8; 16]) -> String {
    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        uuid[0], uuid[1], uuid[2], uuid[3],
        uuid[4], uuid[5],
        uuid[6], uuid[7],
        uuid[8], uuid[9],
        uuid[10], uuid[11], uuid[12], uuid[13], uuid[14], uuid[15]
    )
}
