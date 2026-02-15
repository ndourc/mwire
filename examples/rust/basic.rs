//! Rust usage example for Magenta Telemetry Format

use magenta_telemetry_core::{TelemetryData, encode, decode, CompressionType, compute_delta};

fn main() -> Result<(), String> {
    println!("🚀 Magenta Telemetry Format - Rust Example\n");

    // 1. Create telemetry data
    let uuid = [
        0xA1, 0xB2, 0xC3, 0xD4, 0xE5, 0xF6, 0x07, 0x18,
        0x29, 0x3A, 0x4B, 0x5C, 0x6D, 0x7E, 0x8F, 0x90,
    ];

    let telemetry = TelemetryData::new(
        "magenta-device-001".to_string(),
        uuid,
        1735686690000,
        1,
    )
    .with_cpu_usage(75)
    .with_cpu_temp(65.5)
    .with_memory(17179869184, 8589934592, 8589934592)
    .with_compression(CompressionType::Lz4);

    println!("📊 Created telemetry:");
    println!("  Device: {}", telemetry.device_id);
    println!("  CPU: {}%", telemetry.cpu_usage_percent.unwrap());
    println!("  Memory: {} GB used", telemetry.memory_used.unwrap() / 1_073_741_824);
    println!();

    // 2. Encode to binary
    let encoded = encode(&telemetry)?;
    println!("📦 Encoded to {} bytes", encoded.len());
    println!("  Compression: LZ4");
    println!();

    // 3. Decode from binary
    let decoded = decode(&encoded)?;
    println!("📥 Decoded successfully:");
    println!("  Device: {}", decoded.device_id);
    println!("  CPU: {}%", decoded.cpu_usage_percent.unwrap());
    println!();

    // 4. Delta encoding example
    let snapshot1 = TelemetryData::sample();
    let mut snapshot2 = snapshot1.clone();
    
    // Simulate changes
    snapshot2.cpu_usage_percent = Some(85);
    snapshot2.memory_used = Some(9663676416); // 9 GB
    snapshot2.sequence_number += 1;
    snapshot2.timestamp += 1000;

    let delta = compute_delta(&snapshot1, &snapshot2);
    
    let full_encoded = encode(&snapshot2)?;
    let mut delta_packet = delta.clone();
    delta_packet.compression_type = CompressionType::Lz4;
    let delta_encoded = encode(&delta_packet)?;

    println!("Δ Delta encoding:");
    println!("  Full packet: {} bytes", full_encoded.len());
    println!("  Delta packet: {} bytes", delta_encoded.len());
    println!("  Reduction: {:.1}%", 
        ((full_encoded.len() - delta_encoded.len()) as f64 / full_encoded.len() as f64) * 100.0);
    println!();

    println!("✓ All operations completed successfully!");

    Ok(())
}
