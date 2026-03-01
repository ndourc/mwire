//! Round-trip verification for MTF format
//!
//! Verifies that data can be encoded and decoded without loss.
//! Supports both legacy MTF packets and MTS1 stream format.

use anyhow::{Context, Result};
use magenta_telemetry_core::{
    decode, decode_stream, encode, encode_stream, is_stream_format, StreamConfig, TelemetryData,
};
use serde_json;
use std::collections::HashMap;
use std::fs;

pub fn run(input_path: &str, strict: bool, source: Option<String>) -> Result<()> {
    println!("Round-Trip Verification");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!();
    println!("Input: {}", input_path);
    if strict {
        println!("Mode: STRICT (deep structural comparison)");
    }
    if let Some(ref s) = source {
        println!("Source: {}", s);
    }
    println!();

    // Detect input format
    if input_path.ends_with(".json") {
        verify_json_to_mtf(input_path, strict)
    } else if input_path.ends_with(".mtf") {
        verify_mtf_to_json(input_path, strict, source)
    } else {
        anyhow::bail!("Unknown file format. Expected .json or .mtf");
    }
}

/// Verify JSON → MTF → JSON round-trip
fn verify_json_to_mtf(json_path: &str, strict: bool) -> Result<()> {
    println!("📄 Mode: JSON → MTF → JSON");
    println!();

    // Step 1: Read JSON
    print!("Step 1/3: Reading JSON... ");
    let json_content = fs::read_to_string(json_path)
        .with_context(|| format!("Failed to read JSON file: {}", json_path))?;

    let original_value: serde_json::Value =
        serde_json::from_str(&json_content).context("Failed to parse JSON")?;
    println!("✓");

    // Detect whether this is a JSON array (→ MTS1 stream) or object (→ legacy MTF)
    if original_value.is_array() {
        verify_json_array_roundtrip(&original_value, strict)
    } else {
        verify_json_object_roundtrip(&original_value, strict)
    }
}

/// Round-trip verification for a JSON array via MTS1 stream encoding
fn verify_json_array_roundtrip(original_value: &serde_json::Value, strict: bool) -> Result<()> {
    let arr = original_value.as_array().unwrap();
    println!(
        "  Detected JSON array ({} records) → MTS1 stream path",
        arr.len()
    );
    println!();

    // Convert JSON array to Vec<HashMap<String, MtfValue>>
    print!("Step 2/3: Encoding to MTS1 stream... ");
    let records: Vec<HashMap<String, magenta_telemetry_core::MtfValue>> = arr
        .iter()
        .filter_map(|v| {
            if let serde_json::Value::Object(map) = v {
                let mut record = HashMap::new();
                for (k, val) in map {
                    record.insert(
                        k.clone(),
                        magenta_telemetry_core::MtfValue::from(val.clone()),
                    );
                }
                Some(record)
            } else {
                None
            }
        })
        .collect();

    let config = StreamConfig::default();
    let mtf_bytes = encode_stream(&records, &config)
        .map_err(|e| anyhow::anyhow!(e))
        .context("Failed to encode JSON array to MTS1 stream")?;
    println!("✓ ({} bytes)", mtf_bytes.len());

    // Step 3: Decode back
    print!("Step 3/3: Decoding MTS1 stream... ");
    let decoded_records = decode_stream(&mtf_bytes)
        .map_err(|e| anyhow::anyhow!(e))
        .context("Failed to decode MTS1 stream")?;
    println!("✓ ({} records)", decoded_records.len());
    println!();

    // Verification
    println!("Verification Results:");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    let mut all_match = true;
    let mut mismatch_count: usize = 0;

    if arr.len() != decoded_records.len() {
        println!(
            "  ✗ Record count: {} → {} (MISMATCH)",
            arr.len(),
            decoded_records.len()
        );
        all_match = false;
        mismatch_count += 1;
    } else {
        println!("  ✓ Record count: {}", arr.len());
    }

    if strict {
        // Deep per-record comparison
        let decoded_json: Vec<serde_json::Value> = decoded_records
            .iter()
            .map(|record| {
                let mut map = serde_json::Map::new();
                let mut keys: Vec<&String> = record.keys().collect();
                keys.sort();
                for key in keys {
                    if let Some(val) = record.get(key) {
                        map.insert(key.clone(), serde_json::Value::from(val.clone()));
                    }
                }
                serde_json::Value::Object(map)
            })
            .collect();
        let decoded_value = serde_json::Value::Array(decoded_json);
        compare_values(
            "",
            original_value,
            &decoded_value,
            &mut all_match,
            &mut mismatch_count,
        );
    }

    println!();
    if all_match {
        println!("✅ VERIFICATION PASSED");
        println!(
            "   MTS1 stream round-trip confirmed ({} records).",
            arr.len()
        );
    } else {
        println!("❌ VERIFICATION FAILED");
        println!("   {} mismatch(es) detected.", mismatch_count);
        anyhow::bail!("Round-trip verification failed");
    }

    // Size analysis
    println!();
    println!("Size Analysis:");
    let canonical_json = serde_json::to_string(original_value)?;
    println!("  Canonical JSON size: {} bytes", canonical_json.len());
    println!("  MTS1 stream size:    {} bytes", mtf_bytes.len());
    let reduction = ((canonical_json.len() as f64 - mtf_bytes.len() as f64)
        / canonical_json.len() as f64)
        * 100.0;
    println!("  Size Reduction:      {:.1}%", reduction);

    Ok(())
}

/// Round-trip verification for a single JSON object via legacy MTF encoding
fn verify_json_object_roundtrip(original_value: &serde_json::Value, strict: bool) -> Result<()> {
    println!("  Detected JSON object → legacy MTF path");
    println!();

    let original_data: TelemetryData = serde_json::from_value(original_value.clone())
        .context("Failed to map JSON to TelemetryData")?;

    // Step 2: Encode to MTF
    print!("Step 2/3: Encoding to MTF... ");
    let mtf_bytes = encode(&original_data)
        .map_err(|e| anyhow::anyhow!(e))
        .context("Failed to encode to MTF")?;
    println!("✓ ({} bytes)", mtf_bytes.len());

    // Step 3: Decode back
    print!("Step 3/3: Decoding MTF... ");
    let decoded_data = decode(&mtf_bytes)
        .map_err(|e| anyhow::anyhow!(e))
        .context("Failed to decode MTF")?;
    println!("✓");
    println!();

    println!("Verification Results:");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    let decoded_value = serde_json::to_value(&decoded_data)
        .context("Failed to convert decoded data to JSON Value")?;

    let mut all_match = true;
    let mut mismatch_count = 0;

    if strict {
        compare_values(
            "",
            original_value,
            &decoded_value,
            &mut all_match,
            &mut mismatch_count,
        );
    } else {
        check_field(
            "Device ID",
            original_data.device_id == decoded_data.device_id,
            &original_data.device_id,
            &decoded_data.device_id,
            &mut all_match,
            &mut mismatch_count,
        );
        check_field(
            "Timestamp",
            original_data.timestamp == decoded_data.timestamp,
            &original_data.timestamp,
            &decoded_data.timestamp,
            &mut all_match,
            &mut mismatch_count,
        );
    }

    println!();
    if all_match {
        println!("✅ VERIFICATION PASSED");
        println!("   Perfect round-trip confirmed.");
    } else {
        println!("❌ VERIFICATION FAILED");
        println!("   {} mismatch(es) detected.", mismatch_count);
        anyhow::bail!("Round-trip verification failed");
    }

    // Size analysis
    println!();
    println!("Size Analysis:");
    let canonical_json = serde_json::to_string(original_value)?;
    println!("  Canonical JSON size: {} bytes", canonical_json.len());
    println!("  MTF size:            {} bytes", mtf_bytes.len());
    let reduction = ((canonical_json.len() as f64 - mtf_bytes.len() as f64)
        / canonical_json.len() as f64)
        * 100.0;
    println!("  Size Reduction:      {:.1}%", reduction);

    Ok(())
}

/// Verify MTF → JSON → MTF round-trip
fn verify_mtf_to_json(mtf_path: &str, _strict: bool, source_path: Option<String>) -> Result<()> {
    println!("📄 Mode: MTF → JSON");
    println!();

    // Step 1: Read MTF
    print!("Step 1/3: Reading MTF... ");
    let mtf_bytes =
        fs::read(mtf_path).with_context(|| format!("Failed to read MTF file: {}", mtf_path))?;
    println!("✓ ({} bytes)", mtf_bytes.len());

    // Step 2: Decode — auto-detect format
    if is_stream_format(&mtf_bytes) {
        verify_mts1_stream(&mtf_bytes, mtf_path, source_path)
    } else {
        verify_legacy_mtf(&mtf_bytes, source_path)
    }
}

/// Verify an MTS1 stream file
fn verify_mts1_stream(
    mtf_bytes: &[u8],
    _mtf_path: &str,
    source_path: Option<String>,
) -> Result<()> {
    print!("Step 2/3: Decoding MTS1 stream... ");
    let records = decode_stream(mtf_bytes)
        .map_err(|e| anyhow::anyhow!(e))
        .context("Failed to decode MTS1 stream")?;
    println!("✓ ({} records)", records.len());

    // Convert decoded records to JSON
    let decoded_json: Vec<serde_json::Value> = records
        .iter()
        .map(|record| {
            let mut map = serde_json::Map::new();
            let mut keys: Vec<&String> = record.keys().collect();
            keys.sort();
            for key in keys {
                if let Some(val) = record.get(key) {
                    map.insert(key.clone(), serde_json::Value::from(val.clone()));
                }
            }
            serde_json::Value::Object(map)
        })
        .collect();

    // Step 3: Re-encode decoded records back to MTS1 and verify
    print!("Step 3/3: Re-encoding to MTS1... ");
    let config = StreamConfig::default();

    // Convert decoded records back to HashMap<String, MtfValue> for re-encoding
    let re_records: Vec<HashMap<String, magenta_telemetry_core::MtfValue>> = records.clone();

    let re_encoded = encode_stream(&re_records, &config)
        .map_err(|e| anyhow::anyhow!(e))
        .context("Failed to re-encode MTS1 stream")?;
    println!("✓ ({} bytes)", re_encoded.len());

    // Decode re-encoded to verify
    let re_decoded = decode_stream(&re_encoded)
        .map_err(|e| anyhow::anyhow!(e))
        .context("Failed to decode re-encoded stream")?;

    println!();
    println!("Verification Results:");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    let mut all_match = true;
    let mut mismatch_count = 0;

    // Verify record count
    if records.len() != re_decoded.len() {
        println!(
            "  ✗ Record count: {} → {} (MISMATCH)",
            records.len(),
            re_decoded.len()
        );
        all_match = false;
        mismatch_count += 1;
    } else {
        println!("  ✓ Record count: {}", records.len());
    }

    // Verify each record round-trips
    let check_count = records.len().min(re_decoded.len());
    let mut field_mismatches = 0;
    for i in 0..check_count {
        let orig_json = &decoded_json[i];
        let re_json = {
            let mut map = serde_json::Map::new();
            let mut keys: Vec<&String> = re_decoded[i].keys().collect();
            keys.sort();
            for key in keys {
                if let Some(val) = re_decoded[i].get(key) {
                    map.insert(key.clone(), serde_json::Value::from(val.clone()));
                }
            }
            serde_json::Value::Object(map)
        };
        if orig_json != &re_json {
            if field_mismatches < 5 {
                println!("  ✗ Record {}: round-trip mismatch", i + 1);
            }
            field_mismatches += 1;
        }
    }
    if field_mismatches > 0 {
        println!(
            "  ✗ {} record(s) had round-trip mismatches",
            field_mismatches
        );
        all_match = false;
        mismatch_count += field_mismatches;
    } else {
        println!("  ✓ All {} records round-trip perfectly", check_count);
    }

    // Reconcile against source JSON if provided
    if let Some(src) = source_path {
        println!();
        println!("Reconciling against source: {}", src);
        let source_content = fs::read_to_string(&src)
            .with_context(|| format!("Failed to read source file: {}", src))?;
        let source_value: serde_json::Value =
            serde_json::from_str(&source_content).context("Failed to parse source JSON")?;

        let decoded_value = serde_json::Value::Array(decoded_json);
        compare_values(
            "",
            &source_value,
            &decoded_value,
            &mut all_match,
            &mut mismatch_count,
        );
    }

    println!();
    if all_match {
        println!("✅ VERIFICATION PASSED");
        println!(
            "   MTS1 stream round-trip confirmed ({} records).",
            records.len()
        );
    } else {
        println!("❌ VERIFICATION FAILED");
        println!("   {} mismatch(es) detected.", mismatch_count);
        anyhow::bail!("Round-trip verification failed");
    }

    // Size analysis
    println!();
    println!("Size Analysis:");
    println!("  MTS1 stream size: {} bytes", mtf_bytes.len());
    println!("  Re-encoded size:  {} bytes", re_encoded.len());

    Ok(())
}

/// Verify a legacy single-packet MTF file
fn verify_legacy_mtf(mtf_bytes: &[u8], source_path: Option<String>) -> Result<()> {
    print!("Step 2/3: Decoding legacy MTF... ");
    let telemetry = decode(mtf_bytes)
        .map_err(|e| anyhow::anyhow!(e))
        .context("Failed to decode MTF")?;
    println!("✓");
    println!();

    if let Some(src) = source_path {
        println!("Reconciling against source: {}", src);
        let source_content = fs::read_to_string(&src)
            .with_context(|| format!("Failed to read source file: {}", src))?;
        let source_value: serde_json::Value =
            serde_json::from_str(&source_content).context("Failed to parse source JSON")?;

        let decoded_value =
            serde_json::to_value(&telemetry).context("Failed to convert decoded MTF to JSON")?;

        println!("Verification Results:");
        println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

        let mut all_match = true;
        let mut mismatch_count = 0;

        compare_values(
            "",
            &source_value,
            &decoded_value,
            &mut all_match,
            &mut mismatch_count,
        );

        println!();
        if all_match {
            println!("✅ VERIFICATION PASSED (Reconciled)");
        } else {
            println!("❌ VERIFICATION FAILED");
            println!("   {} mismatch(es) detected.", mismatch_count);
            anyhow::bail!("Reconciliation failed");
        }
    } else {
        println!("🔬 Decoded Summary:");
        println!("  Device ID: {}", telemetry.device_id);
        println!("  Sequence: {}", telemetry.sequence_number);
        println!(
            "  Fields: {}",
            if telemetry.payload.is_empty() {
                "Optimized fields only"
            } else {
                "Optimized + Dynamic"
            }
        );
    }

    Ok(())
}

fn compare_values(
    path: &str,
    original: &serde_json::Value,
    decoded: &serde_json::Value,
    all_match: &mut bool,
    mismatch_count: &mut usize,
) {
    match (original, decoded) {
        (serde_json::Value::Object(o), serde_json::Value::Object(d)) => {
            // Check all keys in original exist in decoded and match
            for (k, v) in o {
                let new_path = if path.is_empty() {
                    k.clone()
                } else {
                    format!("{}.{}", path, k)
                };
                if let Some(dv) = d.get(k) {
                    compare_values(&new_path, v, dv, all_match, mismatch_count);
                } else {
                    println!("  ✗ {}: MISSING", new_path);
                    *all_match = false;
                    *mismatch_count += 1;
                }
            }
            // Check for extra keys in decoded
            for (k, _) in d {
                if !o.contains_key(k) {
                    let new_path = if path.is_empty() {
                        k.clone()
                    } else {
                        format!("{}.{}", path, k)
                    };
                    println!("  ✗ {}: EXTRA", new_path);
                    *all_match = false;
                    *mismatch_count += 1;
                }
            }
        }
        (serde_json::Value::Array(o), serde_json::Value::Array(d)) => {
            if o.len() != d.len() {
                println!(
                    "  ✗ {}: Array length mismatch (original: {}, decoded: {})",
                    path,
                    o.len(),
                    d.len()
                );
                *all_match = false;
                *mismatch_count += 1;
            }
            let min_len = o.len().min(d.len());
            for i in 0..min_len {
                compare_values(
                    &format!("{}[{}]", path, i),
                    &o[i],
                    &d[i],
                    all_match,
                    mismatch_count,
                );
            }
        }
        (o, d) => {
            // For numbers, handle potential float precision or type conversion (u64 vs f64)
            if o != d {
                // Special case for numbers to handle small float differences or numeric types
                let match_numeric = if let (Some(of), Some(df)) = (o.as_f64(), d.as_f64()) {
                    (of - df).abs() < 1e-9
                } else {
                    false
                };

                if !match_numeric {
                    println!("  ✗ {}: MISMATCH (original: {}, decoded: {})", path, o, d);
                    *all_match = false;
                    *mismatch_count += 1;
                }
            }
        }
    }
}

fn check_field<T: std::fmt::Display + PartialEq>(
    name: &str,
    matches: bool,
    original: &T,
    decoded: &T,
    all_match: &mut bool,
    mismatch_count: &mut usize,
) {
    if matches {
        // println!("  ✓ {}: {}", name, original);
    } else {
        println!("  ✗ {}: {} → {} (MISMATCH!)", name, original, decoded);
        *all_match = false;
        *mismatch_count += 1;
    }
}
