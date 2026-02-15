//! Generate research datasets for comparison

use anyhow::Result;
use magenta_telemetry_core::{encode, CompressionType, TelemetryData};
use serde::Serialize;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;

// Serializable wrapper for other formats
#[derive(Serialize)]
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

impl From<&TelemetryData> for SerializableTelemetry {
    fn from(t: &TelemetryData) -> Self {
        Self {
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

fn main() -> Result<()> {
    let configs = vec![
        (20_000, "tele20k"),
        (50_000, "tele50k"),
    ];

    for (count, output_dir) in configs {
        println!("🚀 Generating {} records for '{}'...", count, output_dir);
        fs::create_dir_all(output_dir)?;

        // 1. Generate Data
        let mut dataset = Vec::with_capacity(count);
        let mut serializable_dataset = Vec::with_capacity(count);

        let base_uuid = [
            0xA1, 0xB2, 0xC3, 0xD4, 0xE5, 0xF6, 0x07, 0x18,
            0x29, 0x3A, 0x4B, 0x5C, 0x6D, 0x7E, 0x8F, 0x90,
        ];
        let start_ts = 1735686690000;

        for i in 0..count {
            let mut t = TelemetryData::new(
                "magenta-device-001".to_string(),
                base_uuid,
                start_ts + (i as i64 * 1000), // 1 sec interval
                i as u32,
            );

            // Add varying data to make compression realistic
            let wave = (i as f32 * 0.1).sin();
            let wave2 = (i as f32 * 0.05).cos();

            t.cpu_usage_percent = Some(((wave + 1.0) * 50.0) as u8);
            t.cpu_temperature = Some(40.0 + wave * 10.0 + wave2 * 5.0);
            t.cpu_frequency = Some(2000 + (wave2 * 500.0) as u32);
            
            let mem_base = 8589934592;
            t.memory_total = Some(17179869184);
            t.memory_used = Some(mem_base + (wave * 100_000_000.0) as u64);
            t.memory_available = Some(t.memory_total.unwrap() - t.memory_used.unwrap());

            t.disk_total = Some(1099511627776);
            t.disk_used = Some(549755813888 + (i as u64 * 1024)); // Slowly growing
            
            t.network_rx_bytes = Some(i as u64 * 5000 + (wave * 100.0) as u64);
            t.network_tx_bytes = Some(i as u64 * 2000 + (wave2 * 100.0) as u64);
            
            t.uptime_seconds = Some(86400 + i as u64);

            dataset.push(t.clone());
            serializable_dataset.push(SerializableTelemetry::from(&t));
        }

        // 2. Write Formats

        // JSON
        print!("  Writing JSON... ");
        let json_path = Path::new(output_dir).join("dataset.json");
        let file = File::create(&json_path)?;
        let writer = BufWriter::new(file);
        serde_json::to_writer(writer, &serializable_dataset)?;
        println!("Done. Size: {} bytes", fs::metadata(&json_path)?.len());

        // JSON Lines (JSONL)
        print!("  Writing JSONL... ");
        let jsonl_path = Path::new(output_dir).join("dataset.jsonl");
        let mut file = BufWriter::new(File::create(&jsonl_path)?);
        for item in &serializable_dataset {
            serde_json::to_writer(&mut file, item)?;
            file.write_all(b"\n")?;
        }
        println!("Done. Size: {} bytes", fs::metadata(&jsonl_path)?.len());

        // MessagePack
        print!("  Writing MessagePack... ");
        let msgpack_path = Path::new(output_dir).join("dataset.msgpack");
        let mut file = BufWriter::new(File::create(&msgpack_path)?);
        rmp_serde::encode::write(&mut file, &serializable_dataset)?;
        println!("Done. Size: {} bytes", fs::metadata(&msgpack_path)?.len());

        // CBOR
        print!("  Writing CBOR... ");
        let cbor_path = Path::new(output_dir).join("dataset.cbor");
        let mut file = File::create(&cbor_path)?;
        ciborium::ser::into_writer(&serializable_dataset, &mut file)?;
        println!("Done. Size: {} bytes", fs::metadata(&cbor_path)?.len());

        // MTF
        print!("  Writing MTF... ");
        let mtf_path = Path::new(output_dir).join("dataset.mtf");
        let mut file = BufWriter::new(File::create(&mtf_path)?);
        
        for item in &dataset {
            // We write 2-byte length prefix + packet for the file format
            // This mimics a framed stream
            let bytes = encode(item).map_err(|e| anyhow::anyhow!(e))?;
            let len = bytes.len() as u16;
            file.write_all(&len.to_le_bytes())?;
            file.write_all(&bytes)?;
        }
        println!("Done. Size: {} bytes", fs::metadata(&mtf_path)?.len());

        // MTF + LZ4
        print!("  Writing MTF+LZ4... ");
        let mtf_lz4_path = Path::new(output_dir).join("dataset.mtf.lz4");
        let mut file = BufWriter::new(File::create(&mtf_lz4_path)?);
        
        for item in &dataset {
            let mut item = item.clone();
            item.compression_type = CompressionType::Lz4;
            
            let bytes = encode(&item).map_err(|e| anyhow::anyhow!(e))?;
            let len = bytes.len() as u16;
            file.write_all(&len.to_le_bytes())?;
            file.write_all(&bytes)?;
        }
        println!("Done. Size: {} bytes", fs::metadata(&mtf_lz4_path)?.len());
        println!();
    }

    Ok(())
}
