//! Stress test encoding/decoding performance

use anyhow::Result;
use magenta_telemetry_core::{apply_delta, compute_delta, decode, encode, CompressionType, TelemetryData};
use std::time::Instant;

pub fn run(count: usize, use_delta: bool, compress: bool) -> Result<()> {
    println!("🚀 MTF Stress Test");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("  Iterations: {}", count);
    println!("  Delta Encoding: {}", use_delta);
    println!("  Compression: {}", if compress { "LZ4" } else { "None" });
    println!();

    // Generate test data
    let mut data = TelemetryData::sample();
    if compress {
        data.compression_type = CompressionType::Lz4;
    }

    // Warmup
    let _ = encode(&data).map_err(|e| anyhow::anyhow!(e))?;
    
    println!("⏱️  Running benchmarks...");
    println!();

    // Encode benchmark
    let start = Instant::now();
    let mut encoded_bytes = Vec::new();
    
    for i in 0..count {
        if use_delta && i > 0 {
            // Simulate changing data
            data.cpu_usage_percent = Some((i % 100) as u8);
            data.memory_used = Some(8589934592 + (i as u64 * 1000000));
            data.sequence_number = i as u32;
        }
        
        let bytes = encode(&data).map_err(|e| anyhow::anyhow!(e))?;
        if i == 0 {
            encoded_bytes = bytes;
        }
    }
    
    let encode_duration = start.elapsed();
    let encode_us = encode_duration.as_micros() as f64 / count as f64;
    
    println!("📤 Encoding:");
    println!("  Total Time: {:?}", encode_duration);
    println!("  Per Operation: {:.2} μs", encode_us);
    println!("  Throughput: {:.0} ops/sec", 1_000_000.0 / encode_us);
    println!();

    // Decode benchmark
    let start = Instant::now();
    
    for _ in 0..count {
        let _ = decode(&encoded_bytes).map_err(|e| anyhow::anyhow!(e))?;
    }
    
    let decode_duration = start.elapsed();
    let decode_us = decode_duration.as_micros() as f64 / count as f64;
    
    println!("📥 Decoding:");
    println!("  Total Time: {:?}", decode_duration);
    println!("  Per Operation: {:.2} μs", decode_us);
    println!("  Throughput: {:.0} ops/sec", 1_000_000.0 / decode_us);
    println!();

    // Delta encoding benchmark (if enabled)
    if use_delta {
        let snapshot1 = TelemetryData::sample();
        let mut snapshot2 = snapshot1.clone();
        snapshot2.cpu_usage_percent = Some(75);
        snapshot2.sequence_number += 1;

        let start = Instant::now();
        
        for _ in 0..count {
            let delta = compute_delta(&snapshot1, &snapshot2);
            let _ = apply_delta(&snapshot1, &delta);
        }
        
        let delta_duration = start.elapsed();
        let delta_us = delta_duration.as_micros() as f64 / count as f64;
        
        println!("Δ Delta Processing:");
        println!("  Total Time: {:?}", delta_duration);
        println!("  Per Operation: {:.2} μs", delta_us);
        println!("  Throughput: {:.0} ops/sec", 1_000_000.0 / delta_us);
        println!();

        // Size comparison
        snapshot2.compression_type = if compress { CompressionType::Lz4 } else { CompressionType::None };
        let full_encoded = encode(&snapshot2).map_err(|e| anyhow::anyhow!(e))?;
        
        let mut delta_packet = compute_delta(&snapshot1, &snapshot2);
        delta_packet.compression_type = snapshot2.compression_type;
        let delta_encoded = encode(&delta_packet).map_err(|e| anyhow::anyhow!(e))?;
        
        println!("📦 Size Comparison:");
        println!("  Full Packet: {} bytes", full_encoded.len());
        println!("  Delta Packet: {} bytes", delta_encoded.len());
        println!("  Delta Reduction: {:.1}%", 
            ((full_encoded.len() - delta_encoded.len()) as f64 / full_encoded.len() as f64) * 100.0);
        println!();
    }

    // Overall stats
    let total_duration = encode_duration + decode_duration;
    let roundtrip_us = total_duration.as_micros() as f64 / count as f64;
    
    println!("📊 Overall:");
    println!("  Roundtrip Time: {:.2} μs", roundtrip_us);
    println!("  Packet Size: {} bytes", encoded_bytes.len());
    println!();
    
    println!("✓ Stress test completed successfully!");

    Ok(())
}
