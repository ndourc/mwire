//! Encode JSON to MTF binary

use anyhow::{Context, Result};
use magenta_telemetry_core::{encode, CompressionType, TelemetryData};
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
    is_proxied: Option<bool>,
}

pub fn run(input_path: &str, output_path: &str, compress: bool) -> Result<()> {
    // Read JSON file
    let json_data = fs::read_to_string(input_path)
        .with_context(|| format!("Failed to read input file: {}", input_path))?;

    // Parse JSON
    let json_telem: JsonTelemetry = serde_json::from_str(&json_data)
        .context("Failed to parse JSON")?;

    // Convert to TelemetryData
    let mut telemetry = json_to_telemetry(&json_telem)?;
    
    if compress {
        telemetry.compression_type = CompressionType::Lz4;
    }

    // Encode
    let bytes = encode(&telemetry)
        .map_err(|e| anyhow::anyhow!(e))
        .context("Failed to encode telemetry")?;

    // Write output
    fs::write(output_path, &bytes)
        .with_context(|| format!("Failed to write output file: {}", output_path))?;

    println!("✓ Encoded {} bytes to {}", bytes.len(), output_path);
    println!("  Compression: {}", if compress { "LZ4" } else { "None" });

    Ok(())
}

fn json_to_telemetry(json: &JsonTelemetry) -> Result<TelemetryData> {
    // Parse UUID from hex string
    let uuid_bytes = parse_uuid(&json.uuid)?;

    let mut telemetry = TelemetryData::new(
        json.device_id.clone(),
        uuid_bytes,
        json.timestamp,
        json.sequence_number,
    );

    telemetry.cpu_usage_percent = json.cpu_usage_percent;
    telemetry.cpu_temperature = json.cpu_temperature;
    telemetry.cpu_frequency = json.cpu_frequency;
    telemetry.memory_total = json.memory_total;
    telemetry.memory_used = json.memory_used;
    telemetry.memory_available = json.memory_available;
    telemetry.swap_total = json.swap_total;
    telemetry.swap_used = json.swap_used;
    telemetry.disk_total = json.disk_total;
    telemetry.disk_used = json.disk_used;
    telemetry.disk_read_bytes = json.disk_read_bytes;
    telemetry.disk_write_bytes = json.disk_write_bytes;
    telemetry.network_rx_bytes = json.network_rx_bytes;
    telemetry.network_tx_bytes = json.network_tx_bytes;
    telemetry.network_rx_packets = json.network_rx_packets;
    telemetry.network_tx_packets = json.network_tx_packets;
    telemetry.uptime_seconds = json.uptime_seconds;
    telemetry.is_proxied = json.is_proxied.unwrap_or(false);

    Ok(telemetry)
}

fn parse_uuid(uuid_str: &str) -> Result<[u8; 16]> {
    let clean = uuid_str.replace("-", "");
    
    if clean.len() != 32 {
        anyhow::bail!("Invalid UUID format");
    }

    let mut bytes = [0u8; 16];
    for i in 0..16 {
        let byte_str = &clean[i * 2..i * 2 + 2];
        bytes[i] = u8::from_str_radix(byte_str, 16)
            .context("Invalid hex in UUID")?;
    }

    Ok(bytes)
}
