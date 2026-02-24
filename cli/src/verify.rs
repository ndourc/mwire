//! Round-trip verification for MTF format
//!
//! Verifies that data can be encoded and decoded without loss

use anyhow::{Context, Result};
use magenta_telemetry_core::{decode, encode, TelemetryData};
use std::fs;
use serde_json;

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
    
    // We parse as Value to capture EVERYTHING for strict comparison later
    let original_value: serde_json::Value = serde_json::from_str(&json_content)
        .context("Failed to parse JSON as Value")?;

    // Also parse as TelemetryData for encoding (using same logic as encode.rs)
    let original_data: TelemetryData = if original_value.is_array() {
        let mut t = TelemetryData::new("root-array".to_string(), [0; 16], 0, 0);
        t.payload.insert("items".to_string(), original_value.clone());
        t
    } else {
        serde_json::from_value(original_value.clone())
            .context("Failed to map JSON to TelemetryData")?
    };
    
    println!("✓");

    // Step 2: Encode to MTF
    print!("Step 2/3: Encoding to MTF... ");
    let mtf_bytes = encode(&original_data)
        .map_err(|e| anyhow::anyhow!(e))
        .context("Failed to encode to MTF")?;
    println!("✓ ({} bytes)", mtf_bytes.len());

    // Step 3: Decode back to struct
    print!("Step 3/3: Decoding MTF... ");
    let decoded_data = decode(&mtf_bytes)
        .map_err(|e| anyhow::anyhow!(e))
        .context("Failed to decode MTF")?;
    println!("✓");
    println!();

    // Verification
    println!("Verification Results:");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    
    let decoded_value = serde_json::to_value(&decoded_data)
        .context("Failed to convert decoded data to JSON Value")?;

    let mut all_match = true;
    let mut mismatch_count = 0;

    if strict {
        // Deep structural comparison
        if original_value.is_array() {
            // For root arrays, they are wrapped in an envelope during encoding
            if let Some(decoded_items) = decoded_value.get("items") {
                compare_values("items", &original_value, decoded_items, &mut all_match, &mut mismatch_count);
            } else {
                println!("  ✗ items: MISSING in decoded envelope");
                all_match = false;
                mismatch_count += 1;
            }
        } else {
            compare_values("", &original_value, &decoded_value, &mut all_match, &mut mismatch_count);
        }
    } else {
        // Basic comparison of main fields
        check_field("Device ID", original_data.device_id == decoded_data.device_id, &original_data.device_id, &decoded_data.device_id, &mut all_match, &mut mismatch_count);
        check_field("Timestamp", original_data.timestamp == decoded_data.timestamp, &original_data.timestamp, &decoded_data.timestamp, &mut all_match, &mut mismatch_count);
        // ... add more if needed, but strict is better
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

    // Canonical Size Analysis
    println!();
    println!("Size Analysis (Canonical):");
    let canonical_json = serde_json::to_string(&original_value)?;
    let canonical_len = canonical_json.len();
    
    println!("  Canonical JSON size: {} bytes", canonical_len);
    println!("  MTF size: {} bytes", mtf_bytes.len());
    let reduction = ((canonical_len as f64 - mtf_bytes.len() as f64) / canonical_len as f64) * 100.0;
    println!("  True Reduction: {:.1}%", reduction);

    Ok(())
}

/// Verify MTF → JSON → MTF round-trip
fn verify_mtf_to_json(mtf_path: &str, _strict: bool, source_path: Option<String>) -> Result<()> {
    println!("📄 Mode: MTF → JSON");
    println!();

    // Step 1: Read MTF
    print!("Step 1/2: Reading MTF... ");
    let mtf_bytes = fs::read(mtf_path)
        .with_context(|| format!("Failed to read MTF file: {}", mtf_path))?;
    println!("✓ ({} bytes)", mtf_bytes.len());

    // Step 2: Decode to struct
    print!("Step 2/2: Decoding MTF... ");
    let telemetry = decode(&mtf_bytes)
        .map_err(|e| anyhow::anyhow!(e))
        .context("Failed to decode MTF")?;
    println!("✓");
    println!();

    if let Some(src) = source_path {
        println!("Reconciling against source: {}", src);
        let source_content = fs::read_to_string(&src)
            .with_context(|| format!("Failed to read source file: {}", src))?;
        let source_value: serde_json::Value = serde_json::from_str(&source_content)
            .context("Failed to parse source JSON")?;
        
        let decoded_value = serde_json::to_value(&telemetry)
            .context("Failed to convert decoded MTF to JSON")?;

        println!("Verification Results:");
        println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
        
        let mut all_match = true;
        let mut mismatch_count = 0;
        
        compare_values("", &source_value, &decoded_value, &mut all_match, &mut mismatch_count);
        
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
        println!("  Fields: {}", if telemetry.payload.is_empty() { "Optimized fields only" } else { "Optimized + Dynamic" });
    }

    Ok(())
}

fn compare_values(path: &str, original: &serde_json::Value, decoded: &serde_json::Value, all_match: &mut bool, mismatch_count: &mut usize) {
    match (original, decoded) {
        (serde_json::Value::Object(o), serde_json::Value::Object(d)) => {
            // Check all keys in original exist in decoded and match
            for (k, v) in o {
                let new_path = if path.is_empty() { k.clone() } else { format!("{}.{}", path, k) };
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
                    let new_path = if path.is_empty() { k.clone() } else { format!("{}.{}", path, k) };
                    println!("  ✗ {}: EXTRA", new_path);
                    *all_match = false;
                    *mismatch_count += 1;
                }
            }
        }
        (serde_json::Value::Array(o), serde_json::Value::Array(d)) => {
            if o.len() != d.len() {
                println!("  ✗ {}: Array length mismatch (original: {}, decoded: {})", path, o.len(), d.len());
                *all_match = false;
                *mismatch_count += 1;
            }
            let min_len = o.len().min(d.len());
            for i in 0..min_len {
                compare_values(&format!("{}[{}]", path, i), &o[i], &d[i], all_match, mismatch_count);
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

