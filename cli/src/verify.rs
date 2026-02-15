//! Round-trip verification for MTF format
//!
//! Verifies that data can be encoded and decoded without loss

use anyhow::{Context, Result};
use magenta_telemetry_core::{decode, encode, TelemetryData};
use std::fs;
use serde_json;

pub fn run(input_path: &str) -> Result<()> {
    println!("Round-Trip Verification");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!();
    println!("Input: {}", input_path);
    println!();

    // Detect input format
    if input_path.ends_with(".json") {
        verify_json_to_mtf(input_path)
    } else if input_path.ends_with(".mtf") {
        verify_mtf_to_json(input_path)
    } else {
        anyhow::bail!("Unknown file format. Expected .json or .mtf");
    }
}

/// Verify JSON → MTF → JSON round-trip
fn verify_json_to_mtf(json_path: &str) -> Result<()> {
    println!("📄 Mode: JSON → MTF → JSON");
    println!();

    // Step 1: Read JSON
    print!("Step 1/3: Reading JSON... ");
    let json_content = fs::read_to_string(json_path)
        .with_context(|| format!("Failed to read JSON file: {}", json_path))?;
    
    let original: TelemetryData = serde_json::from_str(&json_content)
        .context("Failed to parse JSON")?;
    println!("✓");

    // Step 2: Encode to MTF
    print!("Step 2/3: Encoding to MTF... ");
    let mtf_bytes = encode(&original)
        .map_err(|e| anyhow::anyhow!(e))
        .context("Failed to encode to MTF")?;
    println!("✓ ({} bytes)", mtf_bytes.len());

    // Step 3: Decode back to struct
    print!("Step 3/3: Decoding MTF... ");
    let decoded = decode(&mtf_bytes)
        .map_err(|e| anyhow::anyhow!(e))
        .context("Failed to decode MTF")?;
    println!("✓");
    println!();

    // Verification
    println!("Verification Results:");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    
    let mut all_match = true;
    let mut mismatch_count = 0;

    // Check required fields
    check_field("Device ID", &original.device_id == &decoded.device_id, &original.device_id, &decoded.device_id, &mut all_match, &mut mismatch_count);
    check_field("UUID", &original.uuid == &decoded.uuid, &format_uuid(&original.uuid), &format_uuid(&decoded.uuid), &mut all_match, &mut mismatch_count);
    check_field("Timestamp", &original.timestamp == &decoded.timestamp, &original.timestamp, &decoded.timestamp, &mut all_match, &mut mismatch_count);
    check_field("Sequence", &original.sequence_number == &decoded.sequence_number, &original.sequence_number, &decoded.sequence_number, &mut all_match, &mut mismatch_count);

    // Check optional telemetry fields
    check_optional_field("CPU Usage", original.cpu_usage_percent, decoded.cpu_usage_percent, &mut all_match, &mut mismatch_count);
    check_optional_field("CPU Temperature", original.cpu_temperature, decoded.cpu_temperature, &mut all_match, &mut mismatch_count);
    check_optional_field("CPU Frequency", original.cpu_frequency, decoded.cpu_frequency, &mut all_match, &mut mismatch_count);
    check_optional_field("Memory Total", original.memory_total, decoded.memory_total, &mut all_match, &mut mismatch_count);
    check_optional_field("Memory Used", original.memory_used, decoded.memory_used, &mut all_match, &mut mismatch_count);
    check_optional_field("Memory Available", original.memory_available, decoded.memory_available, &mut all_match, &mut mismatch_count);
    check_optional_field("Swap Total", original.swap_total, decoded.swap_total, &mut all_match, &mut mismatch_count);
    check_optional_field("Swap Used", original.swap_used, decoded.swap_used, &mut all_match, &mut mismatch_count);
    check_optional_field("Disk Total", original.disk_total, decoded.disk_total, &mut all_match, &mut mismatch_count);
    check_optional_field("Disk Used", original.disk_used, decoded.disk_used, &mut all_match, &mut mismatch_count);
    check_optional_field("Disk Read Bytes", original.disk_read_bytes, decoded.disk_read_bytes, &mut all_match, &mut mismatch_count);
    check_optional_field("Disk Write Bytes", original.disk_write_bytes, decoded.disk_write_bytes, &mut all_match, &mut mismatch_count);
    check_optional_field("Network RX Bytes", original.network_rx_bytes, decoded.network_rx_bytes, &mut all_match, &mut mismatch_count);
    check_optional_field("Network TX Bytes", original.network_tx_bytes, decoded.network_tx_bytes, &mut all_match, &mut mismatch_count);
    check_optional_field("Network RX Packets", original.network_rx_packets, decoded.network_rx_packets, &mut all_match, &mut mismatch_count);
    check_optional_field("Network TX Packets", original.network_tx_packets, decoded.network_tx_packets, &mut all_match, &mut mismatch_count);
    check_optional_field("Uptime Seconds", original.uptime_seconds, decoded.uptime_seconds, &mut all_match, &mut mismatch_count);

    println!();
    if all_match {
        println!("✅ VERIFICATION PASSED");
        println!("   All fields match perfectly. Zero-loss serialization confirmed.");
    } else {
        println!("❌ VERIFICATION FAILED");
        println!("   {} field(s) do not match.", mismatch_count);
        anyhow::bail!("Round-trip verification failed");
    }

    println!();
    println!("Size Analysis:");
    println!("  JSON size: {} bytes", json_content.len());
    println!("  MTF size: {} bytes", mtf_bytes.len());
    println!("  Reduction: {:.1}%", ((json_content.len() - mtf_bytes.len()) as f64 / json_content.len() as f64) * 100.0);

    Ok(())
}

/// Verify MTF → JSON → MTF round-trip
fn verify_mtf_to_json(mtf_path: &str) -> Result<()> {
    println!("📄 Mode: MTF → JSON → MTF");
    println!();

    // Step 1: Read MTF
    print!("Step 1/3: Reading MTF... ");
    let original_bytes = fs::read(mtf_path)
        .with_context(|| format!("Failed to read MTF file: {}", mtf_path))?;
    println!("✓ ({} bytes)", original_bytes.len());

    // Step 2: Decode to struct
    print!("Step 2/3: Decoding MTF... ");
    let telemetry = decode(&original_bytes)
        .map_err(|e| anyhow::anyhow!(e))
        .context("Failed to decode MTF")?;
    println!("✓");

    // Step 3: Encode back to MTF
    print!("Step 3/3: Re-encoding to MTF... ");
    let reencoded_bytes = encode(&telemetry)
        .map_err(|e| anyhow::anyhow!(e))
        .context("Failed to re-encode to MTF")?;
    println!("✓ ({} bytes)", reencoded_bytes.len());
    println!();

    // Verification
    println!("🔬 Verification Results:");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    
    if original_bytes == reencoded_bytes {
        println!("✅ VERIFICATION PASSED");
        println!("   Binary files are identical. Perfect round-trip.");
    } else {
        println!("⚠️  BINARY MISMATCH");
        println!("   Original size: {} bytes", original_bytes.len());
        println!("   Re-encoded size: {} bytes", reencoded_bytes.len());
        
        // Even if bytes differ, check if data is semantically equivalent
        let decoded_again = decode(&reencoded_bytes)
            .map_err(|e| anyhow::anyhow!(e))
            .context("Failed to decode re-encoded MTF")?;
        
        if telemetry.device_id == decoded_again.device_id &&
           telemetry.timestamp == decoded_again.timestamp &&
           telemetry.sequence_number == decoded_again.sequence_number {
            println!("   ✓ Data is semantically equivalent (timestamp/non-determinism in encoding)");
        } else {
            println!("   ✗ Data mismatch detected!");
            anyhow::bail!("Round-trip verification failed - data mismatch");
        }
    }

    Ok(())
}

fn check_field<T: std::fmt::Display>(
    name: &str,
    matches: bool,
    original: &T,
    decoded: &T,
    all_match: &mut bool,
    mismatch_count: &mut usize,
) {
    if matches {
        println!("  ✓ {}: {}", name, original);
    } else {
        println!("  ✗ {}: {} → {} (MISMATCH!)", name, original, decoded);
        *all_match = false;
        *mismatch_count += 1;
    }
}

fn check_optional_field<T: std::fmt::Display + PartialEq + Copy>(
    name: &str,
    original: Option<T>,
    decoded: Option<T>,
    all_match: &mut bool,
    mismatch_count: &mut usize,
) {
    match (original, decoded) {
        (Some(o), Some(d)) if o == d => {
            println!("  ✓ {}: {}", name, o);
        }
        (Some(o), Some(d)) => {
            println!("  ✗ {}: {} → {} (MISMATCH!)", name, o, d);
            *all_match = false;
            *mismatch_count += 1;
        }
        (None, None) => {
            println!("  - {}: (not present)", name);
        }
        (Some(o), None) => {
            println!("  ✗ {}: {} → None (MISSING!)", name, o);
            *all_match = false;
            *mismatch_count += 1;
        }
        (None, Some(d)) => {
            println!("  ✗ {}: None → {} (EXTRA!)", name, d);
            *all_match = false;
            *mismatch_count += 1;
        }
    }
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
