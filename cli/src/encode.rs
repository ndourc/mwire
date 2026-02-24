//! Encode JSON to MTF binary

use anyhow::{Context, Result};
use magenta_telemetry_core::{encode, CompressionType, TelemetryData};
use std::fs;


pub fn run(input_path: &str, output_path: &str, compress: bool) -> Result<()> {
    // Read JSON file
    let json_content = fs::read_to_string(input_path)
        .with_context(|| format!("Failed to read input file: {}", input_path))?;

    // Parse JSON into a Value first to handle arrays or objects with extra fields
    let value: serde_json::Value = serde_json::from_str(&json_content)
        .context("Failed to parse JSON")?;

    let mut telemetry = if value.is_array() {
        // Handle root array by putting it into the payload
        let mut t = TelemetryData::new(
            "batched".to_string(),
            [0; 16],
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64,
            0,
        );
        t.payload = std::collections::HashMap::new();
        // Since payload in TelemetryData is currently a HashMap (flattened),
        // and a root array can't be flattened into a Map, we might need to adjust.
        // Wait, I defined payload as HashMap<String, Value> with #[serde(flatten)].
        
        // If it's a root array, we we can't 'flatten' it into TelemetryData easily
        // because TelemetryData is a struct.
        // I'll add a special key "data" for root arrays if needed, or better,
        // let's put it into a specific field if it doesn't fit the struct.
        
        // Actually, let's just use the TelemetryData::from(Value) logic if we can.
        
        // Revised approach:
        let mut t = TelemetryData::new("root-array".to_string(), [0; 16], 0, 0);
        t.payload.insert("items".to_string(), value);
        t
    } else {
        // Handle object
        serde_json::from_value::<TelemetryData>(value)
            .context("Failed to map JSON to TelemetryData")?
    };
    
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

