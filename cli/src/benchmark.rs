//! Benchmark encoding/decoding performance
//!
//! Provides detailed performance metrics for research and analysis

use anyhow::{Context, Result};
use magenta_telemetry_core::{decode, encode, TelemetryData, CompressionType};
use std::fs;
use std::time::Instant;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
struct BenchmarkResults {
    input_file: String,
    iterations: usize,
    mode: String,
    
    // Encode metrics
    encode_total_ms: Option<f64>,
    encode_avg_ms: Option<f64>,
    encode_throughput_rps: Option<f64>,
    
    // Decode metrics
    decode_total_ms: Option<f64>,
    decode_avg_ms: Option<f64>,
    decode_throughput_rps: Option<f64>,
    
    // Size metrics
    input_size_bytes: usize,
    output_size_bytes: Option<usize>,
    compression_ratio: Option<f64>,
    size_reduction_percent: Option<f64>,
}

pub fn run(input_path: &str, iterations: usize, use_compression: bool, json_output: bool) -> Result<()> {
    if !json_output {
        println!("⚡ Performance Benchmark");
        println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
        println!();
        println!("Input: {}", input_path);
        println!("Iterations: {}", iterations);
        println!("Compression: {}", if use_compression { "LZ4" } else { "None" });
        println!();
    }

    let results = if input_path.ends_with(".json") {
        benchmark_json_encoding(input_path, iterations, use_compression, json_output)?
    } else if input_path.ends_with(".mtf") {
        benchmark_mtf_decoding(input_path, iterations, json_output)?
    } else {
        anyhow::bail!("Unknown file format. Expected .json or .mtf");
    };

    if json_output {
        println!("{}", serde_json::to_string_pretty(&results)?);
    } else {
        print_results(&results);
    }

    Ok(())
}

fn benchmark_json_encoding(
    json_path: &str,
    iterations: usize,
    use_compression: bool,
    quiet: bool,
) -> Result<BenchmarkResults> {
    // Read and parse JSON
    if !quiet {
        print!("📄 Loading JSON... ");
    }
    let json_content = fs::read_to_string(json_path)
        .with_context(|| format!("Failed to read JSON file: {}", json_path))?;
    let input_size = json_content.len();
    
    let mut telemetry: TelemetryData = serde_json::from_str(&json_content)
        .context("Failed to parse JSON")?;
    
    if use_compression {
        telemetry.compression_type = CompressionType::Lz4;
    }
    
    if !quiet {
        println!("✓ ({} bytes)", input_size);
        println!();
        println!("🔄 Running {} encode iterations...", iterations);
    }

    // Warmup
    for _ in 0..10 {
        let _ = encode(&telemetry);
    }

    // Benchmark encoding
    let start = Instant::now();
    let mut output_size = 0;
    
    for _ in 0..iterations {
        let encoded = encode(&telemetry)
            .map_err(|e| anyhow::anyhow!(e))?;
        output_size = encoded.len();
    }
    
    let encode_duration = start.elapsed();
    
    if !quiet {
        println!("✓ Encoding complete");
        println!();
        println!("🔄 Running {} decode iterations...", iterations);
    }

    // Encode once for decode benchmark
    let mtf_bytes = encode(&telemetry)
        .map_err(|e| anyhow::anyhow!(e))?;

    // Warmup
    for _ in 0..10 {
        let _ = decode(&mtf_bytes);
    }

    // Benchmark decoding
    let start = Instant::now();
    
    for _ in 0..iterations {
        let _ = decode(&mtf_bytes)
            .map_err(|e| anyhow::anyhow!(e))?;
    }
    
    let decode_duration = start.elapsed();

    if !quiet {
        println!("✓ Decoding complete");
    }

    Ok(BenchmarkResults {
        input_file: json_path.to_string(),
        iterations,
        mode: "JSON Encoding".to_string(),
        
        encode_total_ms: Some(encode_duration.as_secs_f64() * 1000.0),
        encode_avg_ms: Some(encode_duration.as_secs_f64() * 1000.0 / iterations as f64),
        encode_throughput_rps: Some(iterations as f64 / encode_duration.as_secs_f64()),
        
        decode_total_ms: Some(decode_duration.as_secs_f64() * 1000.0),
        decode_avg_ms: Some(decode_duration.as_secs_f64() * 1000.0 / iterations as f64),
        decode_throughput_rps: Some(iterations as f64 / decode_duration.as_secs_f64()),
        
        input_size_bytes: input_size,
        output_size_bytes: Some(output_size),
        compression_ratio: Some(input_size as f64 / output_size as f64),
        size_reduction_percent: Some(((input_size - output_size) as f64 / input_size as f64) * 100.0),
    })
}

fn benchmark_mtf_decoding(
    mtf_path: &str,
    iterations: usize,
    quiet: bool,
) -> Result<BenchmarkResults> {
    // Read MTF file
    if !quiet {
        print!("📦 Loading MTF... ");
    }
    let mtf_bytes = fs::read(mtf_path)
        .with_context(|| format!("Failed to read MTF file: {}", mtf_path))?;
    let input_size = mtf_bytes.len();
    
    if !quiet {
        println!("✓ ({} bytes)", input_size);
        println!();
        println!("🔄 Running {} decode iterations...", iterations);
    }

    // Warmup
    for _ in 0..10 {
        let _ = decode(&mtf_bytes);
    }

    // Benchmark decoding
    let start = Instant::now();
    
    for _ in 0..iterations {
        let _ = decode(&mtf_bytes)
            .map_err(|e| anyhow::anyhow!(e))?;
    }
    
    let decode_duration = start.elapsed();

    if !quiet {
        println!("✓ Decoding complete");
    }

    Ok(BenchmarkResults {
        input_file: mtf_path.to_string(),
        iterations,
        mode: "MTF Decoding".to_string(),
        
        encode_total_ms: None,
        encode_avg_ms: None,
        encode_throughput_rps: None,
        
        decode_total_ms: Some(decode_duration.as_secs_f64() * 1000.0),
        decode_avg_ms: Some(decode_duration.as_secs_f64() * 1000.0 / iterations as f64),
        decode_throughput_rps: Some(iterations as f64 / decode_duration.as_secs_f64()),
        
        input_size_bytes: input_size,
        output_size_bytes: None,
        compression_ratio: None,
        size_reduction_percent: None,
    })
}

fn print_results(results: &BenchmarkResults) {
    println!();
    println!("📊 Benchmark Results");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!();
    
    if let Some(encode_total) = results.encode_total_ms {
        println!("⚙️  Encoding Performance:");
        println!("  Total time: {:.2} ms", encode_total);
        println!("  Average time: {:.4} ms per record", results.encode_avg_ms.unwrap());
        println!("  Throughput: {:.0} records/second", results.encode_throughput_rps.unwrap());
        println!();
    }
    
    if let Some(decode_total) = results.decode_total_ms {
        println!("🔓 Decoding Performance:");
        println!("  Total time: {:.2} ms", decode_total);
        println!("  Average time: {:.4} ms per record", results.decode_avg_ms.unwrap());
        println!("  Throughput: {:.0} records/second", results.decode_throughput_rps.unwrap());
        println!();
    }
    
    if let Some(output_size) = results.output_size_bytes {
        println!("💾 Size Analysis:");
        println!("  Input (JSON): {} bytes", results.input_size_bytes);
        println!("  Output (MTF): {} bytes", output_size);
        println!("  Compression ratio: {:.2}x", results.compression_ratio.unwrap());
        println!("  Size reduction: {:.1}%", results.size_reduction_percent.unwrap());
        println!();
    }
    
    println!("✅ Benchmark complete!");
    println!();
    println!("💡 Tip: Use --json flag for machine-readable output");
}
