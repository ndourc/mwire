//! Inspect MTF binary file structure

use anyhow::{Context, Result};
use magenta_telemetry_core::decode;
use std::fs;

pub fn run(file_path: &str, verbose: bool, first: usize, last: usize, show_all: bool) -> Result<()> {
    // Read file
    let bytes = fs::read(file_path)
        .with_context(|| format!("Failed to read file: {}", file_path))?;

    println!("📦 MTF File: {}", file_path);
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!();

    // File size
    println!("File Size: {} bytes", bytes.len());
    println!();

    // Check if this is a framed stream (multiple packets with length prefixes)
    // vs a single packet by checking the first byte
    if bytes.len() >= 3 && bytes[0] != 0x01 {
        // Likely a framed stream - first 2 bytes are length prefix
        println!("🔍 Detected framed MTF stream (multiple packets)");
        println!();
        return inspect_framed_stream(&bytes, verbose, first, last, show_all);
    }

    // Single packet mode
    inspect_single_packet(&bytes, verbose)
}

fn inspect_framed_stream(bytes: &[u8], verbose: bool, first: usize, last: usize, show_all: bool) -> Result<()> {
    let mut offset = 0;
    let mut packet_count = 0;
    let mut total_size = 0;

    // Determine the effective range
    let effective_last = if show_all { usize::MAX } else { last };
    
    if show_all {
        println!("📋 Showing all packets with full details");
    } else if first == 1 && last == 3 {
        println!("📋 Showing first 3 packets (use --first N --last M to specify range, or --show-all for all packets)");
    } else {
        println!("📋 Showing packets {} to {}", first, if effective_last == usize::MAX { "end" } else { &last.to_string() });
    }
    println!();

    while offset + 2 <= bytes.len() {
        // Read length prefix
        let len = u16::from_le_bytes([bytes[offset], bytes[offset + 1]]) as usize;
        offset += 2;

        if offset + len > bytes.len() {
            println!("⚠️  Warning: Truncated packet at offset {} (expected {} bytes, only {} available)",
                offset - 2, len, bytes.len() - offset);
            break;
        }

        let packet_bytes = &bytes[offset..offset + len];
        packet_count += 1;
        total_size += len;

        // Determine if we should show this packet in detail
        let should_show = packet_count >= first && packet_count <= effective_last;

        if should_show {
            println!("📄 Packet #{} (offset: {}, size: {} bytes)", packet_count, offset - 2, len);
            
            match decode(packet_bytes) {
                Ok(telemetry) => {
                    println!("  ✓ Valid MTF packet");
                    println!("  Device: {}", telemetry.device_id);
                    println!("  UUID: {}", format_uuid(&telemetry.uuid));
                    println!("  Sequence: {}", telemetry.sequence_number);
                    println!("  Timestamp: {} ({} ms)", telemetry.timestamp, format_timestamp(telemetry.timestamp));
                    println!();
                    println!("  📊 Telemetry Fields:");
                    print_telemetry_fields_indented(&telemetry, verbose);
                }
                Err(e) => {
                    println!("  ✗ Decode error: {}", e);
                }
            }
            println!();
        }

        offset += len;

        // Stop processing if we've gone past the last packet to show
        if packet_count >= effective_last && !show_all {
            // Continue counting but don't show details
            while offset + 2 <= bytes.len() {
                let len = u16::from_le_bytes([bytes[offset], bytes[offset + 1]]) as usize;
                offset += 2;
                
                if offset + len > bytes.len() {
                    break;
                }
                
                packet_count += 1;
                total_size += len;
                offset += len;
            }
            break;
        }
    }

    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("📊 Stream Summary:");
    println!("  Total Packets: {}", packet_count);
    println!("  Total Payload Size: {} bytes", total_size);
    println!("  Average Packet Size: {:.1} bytes", total_size as f64 / packet_count as f64);
    println!("  Overhead (length prefixes): {} bytes", packet_count * 2);

    Ok(())
}

fn inspect_single_packet(bytes: &[u8], verbose: bool) -> Result<()> {
    // Parse header manually
    if bytes.len() < 15 {
        anyhow::bail!("File too small to be valid MTF (< 15 bytes)");
    }

    let version = bytes[0];
    let flags = bytes[1];
    let timestamp = i64::from_le_bytes([
        bytes[2], bytes[3], bytes[4], bytes[5],
        bytes[6], bytes[7], bytes[8], bytes[9],
    ]);
    let sequence = u32::from_le_bytes([bytes[10], bytes[11], bytes[12], bytes[13]]);
    let device_id_len = bytes[14] as usize;

    println!("📋 Header:");
    println!("  Version: 0x{:02X}", version);
    println!("  Flags: 0b{:08b}", flags);
    
    let compression = (flags >> 5) & 0b111;
    let is_delta = (flags & 0b0001_0000) != 0;
    let is_proxied = (flags & 0b0000_1000) != 0;
    
    println!("    Compression: {}", match compression {
        0 => "None",
        1 => "LZ4",
        _ => "Unknown",
    });
    println!("    Delta: {}", is_delta);
    println!("    Proxied: {}", is_proxied);
    
    println!("  Timestamp: {} ({} ms)", timestamp, format_timestamp(timestamp));
    println!("  Sequence: {}", sequence);
    println!("  Device ID Length: {} bytes", device_id_len);
    println!();

    // Decode full telemetry
    let telemetry = decode(bytes)
        .map_err(|e| anyhow::anyhow!(e))
        .context("Failed to decode telemetry")?;

    println!("🔖 Identity:");
    println!("  Device ID: {}", telemetry.device_id);
    println!("  UUID: {}", format_uuid(&telemetry.uuid));
    println!();

    println!("📊 Telemetry Data:");
    
    let field_count = print_telemetry_fields(&telemetry);

    if verbose {
        println!();
        println!("  [Verbose mode: showing all fields]");
        if let Some(v) = telemetry.memory_available {
            println!("  Memory Available: {}", format_bytes(v));
        }
        if let Some(v) = telemetry.swap_total {
            println!("  Swap Total: {}", format_bytes(v));
        }
        if let Some(v) = telemetry.swap_used {
            println!("  Swap Used: {}", format_bytes(v));
        }
        if let Some(v) = telemetry.disk_read_bytes {
            println!("  Disk Read: {}", format_bytes(v));
        }
        if let Some(v) = telemetry.disk_write_bytes {
            println!("  Disk Write: {}", format_bytes(v));
        }
        if let Some(v) = telemetry.network_rx_packets {
            println!("  Network RX Packets: {}", v);
        }
        if let Some(v) = telemetry.network_tx_packets {
            println!("  Network TX Packets: {}", v);
        }
    }

    println!();
    println!("📈 Summary:");
    println!("  Total Fields: {}", field_count);
    println!("  Packet Size: {} bytes", bytes.len());
    
    // Estimate JSON size for comparison
    let json_estimate = estimate_json_size(&telemetry);
    let savings = ((json_estimate - bytes.len()) as f64 / json_estimate as f64) * 100.0;
    
    println!("  Est. JSON Size: ~{} bytes", json_estimate);
    println!("  Size Reduction: {:.1}%", savings);

    Ok(())
}

fn print_telemetry_fields(telemetry: &magenta_telemetry_core::TelemetryData) -> usize {
    let mut field_count = 0;

    if let Some(v) = telemetry.cpu_usage_percent {
        println!("  CPU Usage: {}%", v);
        field_count += 1;
    }
    
    if let Some(v) = telemetry.cpu_temperature {
        println!("  CPU Temperature: {:.1}°C", v);
        field_count += 1;
    }
    
    if let Some(v) = telemetry.cpu_frequency {
        println!("  CPU Frequency: {} MHz", v);
        field_count += 1;
    }
    
    if let Some(v) = telemetry.memory_used {
        println!("  Memory Used: {}", format_bytes(v));
        field_count += 1;
    }
    
    if let Some(v) = telemetry.memory_total {
        println!("  Memory Total: {}", format_bytes(v));
        field_count += 1;
    }
    
    if let Some(v) = telemetry.disk_used {
        println!("  Disk Used: {}", format_bytes(v));
        field_count += 1;
    }
    
    if let Some(v) = telemetry.disk_total {
        println!("  Disk Total: {}", format_bytes(v));
        field_count += 1;
    }
    
    if let Some(v) = telemetry.network_rx_bytes {
        println!("  Network RX: {}", format_bytes(v));
        field_count += 1;
    }
    
    if let Some(v) = telemetry.network_tx_bytes {
        println!("  Network TX: {}", format_bytes(v));
        field_count += 1;
    }
    
    if let Some(v) = telemetry.uptime_seconds {
        println!("  Uptime: {}", format_duration(v));
        field_count += 1;
    }

    field_count
}

fn print_telemetry_fields_indented(telemetry: &magenta_telemetry_core::TelemetryData, verbose: bool) {
    if let Some(v) = telemetry.cpu_usage_percent {
        println!("    CPU Usage: {}%", v);
    }
    
    if let Some(v) = telemetry.cpu_temperature {
        println!("    CPU Temperature: {:.1}°C", v);
    }
    
    if let Some(v) = telemetry.cpu_frequency {
        println!("    CPU Frequency: {} MHz", v);
    }
    
    if let Some(v) = telemetry.memory_used {
        println!("    Memory Used: {}", format_bytes(v));
    }
    
    if let Some(v) = telemetry.memory_total {
        println!("    Memory Total: {}", format_bytes(v));
    }
    
    if let Some(v) = telemetry.disk_used {
        println!("    Disk Used: {}", format_bytes(v));
    }
    
    if let Some(v) = telemetry.disk_total {
        println!("    Disk Total: {}", format_bytes(v));
    }
    
    if let Some(v) = telemetry.network_rx_bytes {
        println!("    Network RX: {}", format_bytes(v));
    }
    
    if let Some(v) = telemetry.network_tx_bytes {
        println!("    Network TX: {}", format_bytes(v));
    }
    
    if let Some(v) = telemetry.uptime_seconds {
        println!("    Uptime: {}", format_duration(v));
    }

    if verbose {
        if let Some(v) = telemetry.memory_available {
            println!("    Memory Available: {}", format_bytes(v));
        }
        if let Some(v) = telemetry.swap_total {
            println!("    Swap Total: {}", format_bytes(v));
        }
        if let Some(v) = telemetry.swap_used {
            println!("    Swap Used: {}", format_bytes(v));
        }
        if let Some(v) = telemetry.disk_read_bytes {
            println!("    Disk Read: {}", format_bytes(v));
        }
        if let Some(v) = telemetry.disk_write_bytes {
            println!("    Disk Write: {}", format_bytes(v));
        }
        if let Some(v) = telemetry.network_rx_packets {
            println!("    Network RX Packets: {}", v);
        }
        if let Some(v) = telemetry.network_tx_packets {
            println!("    Network TX Packets: {}", v);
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

fn format_timestamp(ts: i64) -> String {
    // Simple millisecond display
    let secs = ts / 1000;
    let mins = secs / 60;
    let hours = mins / 60;
    let days = hours / 24;
    
    if days > 0 {
        format!("{} days ago", days)
    } else if hours > 0 {
        format!("{} hours ago", hours)
    } else if mins > 0 {
        format!("{} minutes ago", mins)
    } else {
        format!("{} seconds ago", secs)
    }
}

fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;
    const TB: u64 = GB * 1024;

    if bytes >= TB {
        format!("{:.2} TB", bytes as f64 / TB as f64)
    } else if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} bytes", bytes)
    }
}

fn format_duration(seconds: u64) -> String {
    let days = seconds / 86400;
    let hours = (seconds % 86400) / 3600;
    let mins = (seconds % 3600) / 60;
    let secs = seconds % 60;

    if days > 0 {
        format!("{}d {}h {}m {}s", days, hours, mins, secs)
    } else if hours > 0 {
        format!("{}h {}m {}s", hours, mins, secs)
    } else if mins > 0 {
        format!("{}m {}s", mins, secs)
    } else {
        format!("{}s", secs)
    }
}

fn estimate_json_size(telemetry: &magenta_telemetry_core::TelemetryData) -> usize {
    // Rough estimate of JSON size
    let mut size = 80; // Base overhead

    size += telemetry.device_id.len() + 20; // device_id field
    size += 80; // uuid
    size += 30; // timestamp
    size += 25; // sequence

    // Each numeric field adds ~25-40 bytes in JSON
    let field_count = [
        telemetry.cpu_usage_percent.is_some(),
        telemetry.cpu_temperature.is_some(),
        telemetry.cpu_frequency.is_some(),
        telemetry.memory_total.is_some(),
        telemetry.memory_used.is_some(),
        telemetry.memory_available.is_some(),
        telemetry.swap_total.is_some(),
        telemetry.swap_used.is_some(),
        telemetry.disk_total.is_some(),
        telemetry.disk_used.is_some(),
        telemetry.disk_read_bytes.is_some(),
        telemetry.disk_write_bytes.is_some(),
        telemetry.network_rx_bytes.is_some(),
        telemetry.network_tx_bytes.is_some(),
        telemetry.network_rx_packets.is_some(),
        telemetry.network_tx_packets.is_some(),
        telemetry.uptime_seconds.is_some(),
    ]
    .iter()
    .filter(|&&x| x)
    .count();

    size += field_count * 35;

    size
}
