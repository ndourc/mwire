//! Encode JSON to MTF binary
//!
//! For JSON arrays of objects → MTS1 stream format (schema table + delta encoding)
//! For single JSON objects → legacy MTF packet format

use anyhow::{Context, Result};
use magenta_telemetry_core::{
    encode, CompressionType, MtfValue, TelemetryData,
    encode_stream, StreamConfig, DeltaConfig,
};
use std::collections::HashMap;
use std::fs;


pub fn run(input_path: &str, output_path: &str, compress: bool) -> Result<()> {
    // Read JSON file
    let json_content = fs::read_to_string(input_path)
        .with_context(|| format!("Failed to read input file: {}", input_path))?;

    // Parse JSON
    let value: serde_json::Value = serde_json::from_str(&json_content)
        .context("Failed to parse JSON")?;

    // Detect: array of objects → stream encoding; otherwise → single packet
    if let serde_json::Value::Array(ref arr) = value {
        if !arr.is_empty() && arr.iter().all(|v| v.is_object()) {
            return encode_as_stream(arr, output_path, compress);
        }
    }

    // Single object or non-homogeneous array → legacy MTF packet
    let mut telemetry = if value.is_array() {
        let mut t = TelemetryData::new("root-array".to_string(), [0; 16], 0, 0);
        t.payload.insert("items".to_string(), value);
        t
    } else {
        serde_json::from_value::<TelemetryData>(value)
            .context("Failed to map JSON to TelemetryData")?
    };

    if compress {
        telemetry.compression_type = CompressionType::Lz4;
    }

    let bytes = encode(&telemetry)
        .map_err(|e| anyhow::anyhow!(e))
        .context("Failed to encode telemetry")?;

    fs::write(output_path, &bytes)
        .with_context(|| format!("Failed to write output file: {}", output_path))?;

    println!("✓ Encoded {} bytes to {}", bytes.len(), output_path);
    println!("  Format: MTF single packet");
    println!("  Compression: {}", if compress { "LZ4" } else { "None" });

    Ok(())
}

/// Encode a JSON array of objects using the MTS1 stream format.
fn encode_as_stream(
    arr: &[serde_json::Value],
    output_path: &str,
    compress: bool,
) -> Result<()> {
    // Convert each JSON object → HashMap<String, MtfValue>
    let records: Vec<HashMap<String, MtfValue>> = arr
        .iter()
        .map(|obj| {
            if let serde_json::Value::Object(map) = obj {
                map.iter()
                    .map(|(k, v)| (k.clone(), MtfValue::from(v.clone())))
                    .collect()
            } else {
                HashMap::new()
            }
        })
        .collect();

    let config = StreamConfig {
        compress,
        delta: DeltaConfig {
            snapshot_interval: 10,
            max_chain_length: 20,
            ..DeltaConfig::default()
        },
    };

    let bytes = encode_stream(&records, &config)
        .map_err(|e| anyhow::anyhow!(e))
        .context("Failed to encode stream")?;

    fs::write(output_path, &bytes)
        .with_context(|| format!("Failed to write output file: {}", output_path))?;

    println!("✓ Encoded {} records ({} bytes) to {}", records.len(), bytes.len(), output_path);
    println!("  Format: MTS1 stream (schema table + delta encoding)");
    println!("  Compression: {}", if compress { "LZ4" } else { "None" });
    println!("  Snapshot interval: {}", config.delta.snapshot_interval);

    Ok(())
}

