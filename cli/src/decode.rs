//! Decode MTF binary to JSON
//!
//! Detects MTS1 stream format vs legacy MTF packets automatically.
//! For streams: reconstructs full JSON array with all fields expanded.
//! For packets: outputs single JSON object.

use anyhow::{Context, Result};
use magenta_telemetry_core::{decode, decode_stream, is_stream_format};
use std::fs;

pub fn run(input_path: &str, output_path: &str, pretty: bool) -> Result<()> {
    let bytes = fs::read(input_path)
        .with_context(|| format!("Failed to read input file: {}", input_path))?;

    if is_stream_format(&bytes) {
        return decode_stream_file(&bytes, input_path, output_path, pretty);
    }

    // Legacy single-packet decode
    let telemetry = decode(&bytes)
        .map_err(|e| anyhow::anyhow!(e))
        .context("Failed to decode MTF data")?;

    // Build JSON output including dynamic payload
    let mut json_map = serde_json::Map::new();
    json_map.insert(
        "device_id".into(),
        serde_json::Value::String(telemetry.device_id.clone()),
    );
    json_map.insert(
        "uuid".into(),
        serde_json::Value::String(format_uuid(&telemetry.uuid)),
    );
    json_map.insert("timestamp".into(), serde_json::json!(telemetry.timestamp));
    json_map.insert(
        "sequence_number".into(),
        serde_json::json!(telemetry.sequence_number),
    );

    // Magenta fields (only if present)
    macro_rules! opt_field {
        ($map:expr, $name:expr, $val:expr) => {
            if let Some(v) = &$val {
                $map.insert($name.into(), serde_json::json!(v));
            }
        };
    }
    opt_field!(json_map, "cpu_usage_percent", telemetry.cpu_usage_percent);
    opt_field!(json_map, "cpu_temperature", telemetry.cpu_temperature);
    opt_field!(json_map, "cpu_frequency", telemetry.cpu_frequency);
    opt_field!(json_map, "memory_total", telemetry.memory_total);
    opt_field!(json_map, "memory_used", telemetry.memory_used);
    opt_field!(json_map, "memory_available", telemetry.memory_available);
    opt_field!(json_map, "swap_total", telemetry.swap_total);
    opt_field!(json_map, "swap_used", telemetry.swap_used);
    opt_field!(json_map, "disk_total", telemetry.disk_total);
    opt_field!(json_map, "disk_used", telemetry.disk_used);
    opt_field!(json_map, "disk_read_bytes", telemetry.disk_read_bytes);
    opt_field!(json_map, "disk_write_bytes", telemetry.disk_write_bytes);
    opt_field!(json_map, "network_rx_bytes", telemetry.network_rx_bytes);
    opt_field!(json_map, "network_tx_bytes", telemetry.network_tx_bytes);
    opt_field!(json_map, "network_rx_packets", telemetry.network_rx_packets);
    opt_field!(json_map, "network_tx_packets", telemetry.network_tx_packets);
    opt_field!(json_map, "uptime_seconds", telemetry.uptime_seconds);

    json_map.insert("is_proxied".into(), serde_json::json!(telemetry.is_proxied));
    json_map.insert("is_delta".into(), serde_json::json!(telemetry.is_delta));
    json_map.insert(
        "compression".into(),
        serde_json::json!(format!("{:?}", telemetry.compression_type)),
    );

    // Merge dynamic payload fields
    for (k, v) in &telemetry.payload {
        json_map.insert(k.clone(), v.clone());
    }

    let json_value = serde_json::Value::Object(json_map);
    let json_output = if pretty {
        serde_json::to_string_pretty(&json_value)?
    } else {
        serde_json::to_string(&json_value)?
    };

    fs::write(output_path, &json_output)
        .with_context(|| format!("Failed to write output file: {}", output_path))?;

    println!("✓ Decoded {} bytes to {}", bytes.len(), output_path);
    println!("  Format: MTF single packet");
    println!("  Device: {}", telemetry.device_id);
    println!("  Timestamp: {}", telemetry.timestamp);
    println!("  Sequence: {}", telemetry.sequence_number);

    Ok(())
}

/// Decode MTS1 stream → JSON array of fully expanded objects.
fn decode_stream_file(
    bytes: &[u8],
    input_path: &str,
    output_path: &str,
    pretty: bool,
) -> Result<()> {
    let records = decode_stream(bytes)
        .map_err(|e| anyhow::anyhow!(e))
        .context("Failed to decode MTS1 stream")?;

    // Convert Vec<HashMap<String, MtfValue>> → JSON array
    let json_array: Vec<serde_json::Value> = records
        .into_iter()
        .map(|record| {
            let mut map = serde_json::Map::new();
            // Sort keys for deterministic output
            let mut keys: Vec<String> = record.keys().cloned().collect();
            keys.sort();
            for key in keys {
                if let Some(val) = record.get(&key) {
                    map.insert(key, serde_json::Value::from(val.clone()));
                }
            }
            serde_json::Value::Object(map)
        })
        .collect();

    let json_value = serde_json::Value::Array(json_array);
    let json_output = if pretty {
        serde_json::to_string_pretty(&json_value)?
    } else {
        serde_json::to_string(&json_value)?
    };

    fs::write(output_path, &json_output)
        .with_context(|| format!("Failed to write output file: {}", output_path))?;

    let record_count = if let serde_json::Value::Array(ref a) = json_value {
        a.len()
    } else {
        0
    };
    println!(
        "✓ Decoded {} records ({} bytes) from {}",
        record_count,
        bytes.len(),
        input_path
    );
    println!("  Format: MTS1 stream");
    println!("  Output: {} bytes JSON", json_output.len());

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
