use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use magenta_telemetry_core::{TelemetryData, encode as mtf_encode, decode as mtf_decode, CompressionType};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SerializableTelemetry {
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
}

fn telemetry_to_serializable(t: &TelemetryData) -> SerializableTelemetry {
    SerializableTelemetry {
        device_id: t.device_id.clone(),
        uuid: format_uuid(&t.uuid),
        timestamp: t.timestamp,
        sequence_number: t.sequence_number,
        cpu_usage_percent: t.cpu_usage_percent,
        cpu_temperature: t.cpu_temperature,
        cpu_frequency: t.cpu_frequency,
        memory_total: t.memory_total,
        memory_used: t.memory_used,
        memory_available: t.memory_available,
        swap_total: t.swap_total,
        swap_used: t.swap_used,
        disk_total: t.disk_total,
        disk_used: t.disk_used,
        disk_read_bytes: t.disk_read_bytes,
        disk_write_bytes: t.disk_write_bytes,
        network_rx_bytes: t.network_rx_bytes,
        network_tx_bytes: t.network_tx_bytes,
        network_rx_packets: t.network_rx_packets,
        network_tx_packets: t.network_tx_packets,
        uptime_seconds: t.uptime_seconds,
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

fn encoding_benchmarks(c: &mut Criterion) {
    let telemetry = TelemetryData::sample();
    let serializable = telemetry_to_serializable(&telemetry);

    let mut group = c.benchmark_group("encoding");

    // MTF (no compression)
    group.bench_function("MTF", |b| {
        b.iter(|| {
            let bytes = mtf_encode(black_box(&telemetry)).unwrap();
            black_box(bytes)
        })
    });

    // MTF with LZ4 compression
    group.bench_function("MTF+LZ4", |b| {
        let mut tel = telemetry.clone();
        tel.compression_type = CompressionType::Lz4;
        b.iter(|| {
            let bytes = mtf_encode(black_box(&tel)).unwrap();
            black_box(bytes)
        })
    });

    // JSON
    group.bench_function("JSON", |b| {
        b.iter(|| {
            let json = serde_json::to_vec(black_box(&serializable)).unwrap();
            black_box(json)
        })
    });

    // JSON (compact)
    group.bench_function("JSON-Compact", |b| {
        b.iter(|| {
            let json = serde_json::to_string(black_box(&serializable)).unwrap();
            black_box(json)
        })
    });

    // MessagePack
    group.bench_function("MessagePack", |b| {
        b.iter(|| {
            let bytes = rmp_serde::to_vec(black_box(&serializable)).unwrap();
            black_box(bytes)
        })
    });

    // CBOR
    group.bench_function("CBOR", |b| {
        b.iter(|| {
            let mut bytes = Vec::new();
            ciborium::ser::into_writer(black_box(&serializable), &mut bytes).unwrap();
            black_box(bytes)
        })
    });

    group.finish();
}

fn decoding_benchmarks(c: &mut Criterion) {
    let telemetry = TelemetryData::sample();
    let serializable = telemetry_to_serializable(&telemetry);

    // Pre-encode all formats
    let mtf_bytes = mtf_encode(&telemetry).unwrap();
    
    let mut mtf_lz4 = telemetry.clone();
    mtf_lz4.compression_type = CompressionType::Lz4;
    let mtf_lz4_bytes = mtf_encode(&mtf_lz4).unwrap();
    
    let json_bytes = serde_json::to_vec(&serializable).unwrap();
    let msgpack_bytes = rmp_serde::to_vec(&serializable).unwrap();
    let mut cbor_bytes = Vec::new();
    ciborium::ser::into_writer(&serializable, &mut cbor_bytes).unwrap();

    let mut group = c.benchmark_group("decoding");

    // MTF (no compression)
    group.bench_function("MTF", |b| {
        b.iter(|| {
            let decoded = mtf_decode(black_box(&mtf_bytes)).unwrap();
            black_box(decoded)
        })
    });

    // MTF with LZ4
    group.bench_function("MTF+LZ4", |b| {
        b.iter(|| {
            let decoded = mtf_decode(black_box(&mtf_lz4_bytes)).unwrap();
            black_box(decoded)
        })
    });

    // JSON
    group.bench_function("JSON", |b| {
        b.iter(|| {
            let decoded: SerializableTelemetry = serde_json::from_slice(black_box(&json_bytes)).unwrap();
            black_box(decoded)
        })
    });

    // MessagePack
    group.bench_function("MessagePack", |b| {
        b.iter(|| {
            let decoded: SerializableTelemetry = rmp_serde::from_slice(black_box(&msgpack_bytes)).unwrap();
            black_box(decoded)
        })
    });

    // CBOR
    group.bench_function("CBOR", |b| {
        b.iter(|| {
            let decoded: SerializableTelemetry = ciborium::de::from_reader(black_box(&cbor_bytes[..])).unwrap();
            black_box(decoded)
        })
    });

    group.finish();
}

fn size_comparison(c: &mut Criterion) {
    let telemetry = TelemetryData::sample();
    let serializable = telemetry_to_serializable(&telemetry);

    // Encode all formats
    let mtf_bytes = mtf_encode(&telemetry).unwrap();
    
    let mut mtf_lz4 = telemetry.clone();
    mtf_lz4.compression_type = CompressionType::Lz4;
    let mtf_lz4_bytes = mtf_encode(&mtf_lz4).unwrap();
    
    let json_bytes = serde_json::to_vec(&serializable).unwrap();
    let json_pretty = serde_json::to_vec_pretty(&serializable).unwrap();
    let msgpack_bytes = rmp_serde::to_vec(&serializable).unwrap();
    let mut cbor_bytes = Vec::new();
    ciborium::ser::into_writer(&serializable, &mut cbor_bytes).unwrap();

    println!("\n═══════════════════════════════════════════════════");
    println!("              SIZE COMPARISON REPORT");
    println!("═══════════════════════════════════════════════════\n");

    let json_size = json_bytes.len();
    
    let formats = vec![
        ("JSON (pretty)", json_pretty.len()),
        ("JSON", json_size),
        ("MessagePack", msgpack_bytes.len()),
        ("CBOR", cbor_bytes.len()),
        ("MTF", mtf_bytes.len()),
        ("MTF+LZ4", mtf_lz4_bytes.len()),
    ];

    for (name, size) in &formats {
        let reduction = ((json_size - size) as f64 / json_size as f64) * 100.0;
        let savings = if reduction >= 0.0 {
            format!("↓ {:.1}%", reduction)
        } else {
            format!("↑ {:.1}%", -reduction)
        };
        
        let bar_len = (size * 50 / json_size).min(50);
        let bar = "█".repeat(bar_len);
        
        println!("{:15} {:4} bytes {}  {}", name, size, bar, savings);
    }

    println!("\n═══════════════════════════════════════════════════\n");

    // Dummy benchmark to trigger the report
    c.bench_function("size_report", |b| b.iter(|| black_box(1)));
}

criterion_group!(benches, encoding_benchmarks, decoding_benchmarks, size_comparison);
criterion_main!(benches);
