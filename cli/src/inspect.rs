//! Inspect MTF binary file structure

use anyhow::{Context, Result};
use magenta_telemetry_core::{decode, inspect_stream, is_stream_format};
use std::fs;

pub fn run(
    file_path: &str,
    verbose: bool,
    first: usize,
    last: usize,
    show_all: bool,
) -> Result<()> {
    // Read file
    let bytes =
        fs::read(file_path).with_context(|| format!("Failed to read file: {}", file_path))?;

    println!("📦 MTF File: {}", file_path);
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!();

    // File size
    println!("File Size: {} bytes", bytes.len());
    println!();

    // Check for MTS1 stream format FIRST (magic "MTS1")
    if is_stream_format(&bytes) {
        println!("🔍 Detected MTS1 stream format");
        println!();
        return inspect_mts1_stream(&bytes, verbose, first, last, show_all);
    }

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

// ─── MTS1 Stream Inspection ────────────────────────────────────────────────

fn inspect_mts1_stream(
    bytes: &[u8],
    verbose: bool,
    first: usize,
    last: usize,
    show_all: bool,
) -> Result<()> {
    let (info, frames) = inspect_stream(bytes)
        .map_err(|e| anyhow::anyhow!("Failed to inspect MTS1 stream: {}", e))?;

    // ── Header ──────────────────────────────────────────────────────────────
    println!("📋 Stream Header:");
    println!("  Magic:     MTS1");
    println!("  Version:   {}", info.version);
    println!(
        "  Compressed: {}",
        if info.compressed {
            "LZ4 (whole-body)"
        } else {
            "None"
        }
    );
    println!(
        "  Records:   {}",
        match info.record_count {
            Some(c) => format!("{}", c),
            None => "unknown".to_string(),
        }
    );
    println!(
        "  Snapshot Interval: every {} records",
        info.snapshot_interval
    );
    println!("  Total Size: {} bytes", info.total_bytes);
    println!();

    // ── Schema Table ────────────────────────────────────────────────────────
    println!("📜 Schema Table ({} fields):", info.schema_fields.len());
    for (idx, name) in info.schema_fields.iter().enumerate() {
        println!("  [{:3}] {}", idx, name);
    }
    println!();

    // ── Determine display range ─────────────────────────────────────────────
    let total = frames.len();
    let (range_start, range_end) = if show_all {
        (0, total)
    } else if first == 1 && last == 3 {
        // Default: show first 3
        (0, std::cmp::min(3, total))
    } else {
        // User-specified range (1-based → 0-based)
        let s = first.saturating_sub(1); // convert 1-based to 0-based
        let e = std::cmp::min(last, total);
        (s, e)
    };

    let showing = range_end.saturating_sub(range_start);
    if show_all {
        println!("📋 All {} records:", total);
    } else if total > showing {
        println!(
            "📋 Showing records {} to {} of {} (use --show-all for all, or --first N --last M):",
            range_start + 1,
            range_end,
            total,
        );
    } else {
        println!("📋 All {} records:", total);
    }
    println!();

    // ── Per-record display ──────────────────────────────────────────────────
    let mut snapshot_count: usize = 0;
    let mut delta_count: usize = 0;
    let mut total_frame_bytes: usize = 0;

    for (idx, frame) in frames.iter().enumerate() {
        if frame.frame_type == "snapshot" {
            snapshot_count += 1;
        } else {
            delta_count += 1;
        }
        total_frame_bytes += frame.frame_size;

        if idx < range_start || idx >= range_end {
            continue;
        }

        let icon = if frame.frame_type == "snapshot" {
            "📸"
        } else {
            "📝"
        };
        println!(
            "{} Record #{} [{}] — {} encoded fields, {} bytes",
            icon,
            frame.record_number,
            frame.frame_type.to_uppercase(),
            frame.encoded_field_count,
            frame.frame_size,
        );

        if verbose {
            // Show full reconstructed record
            println!("  ── Reconstructed Record ──");
            let mut keys: Vec<&String> = frame.record.keys().collect();
            keys.sort();
            for key in keys {
                let val = &frame.record[key];
                print!("    {} : ", key);
                print_mtf_value_inline(val);
            }
        } else if frame.frame_type == "delta" {
            // For deltas, show only the changed fields
            println!("  ── Changed Fields ──");
            let mut keys: Vec<&String> = frame.frame_fields.keys().collect();
            keys.sort();
            for key in keys {
                let val = &frame.frame_fields[key];
                print!("    {} : ", key);
                print_mtf_value_inline(val);
            }
        } else {
            // Snapshot — show all fields (this IS the full record)
            println!("  ── Fields ──");
            let mut keys: Vec<&String> = frame.frame_fields.keys().collect();
            keys.sort();
            for key in keys {
                let val = &frame.frame_fields[key];
                print!("    {} : ", key);
                print_mtf_value_inline(val);
            }
        }
        println!();
    }

    // ── Stream Summary ──────────────────────────────────────────────────────
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("📊 Stream Summary:");
    println!("  Total Records:     {}", total);
    println!(
        "  Snapshot Frames:   {} ({:.1}%)",
        snapshot_count,
        snapshot_count as f64 / total as f64 * 100.0
    );
    println!(
        "  Delta Frames:      {} ({:.1}%)",
        delta_count,
        delta_count as f64 / total as f64 * 100.0
    );
    println!("  Schema Fields:     {}", info.schema_fields.len());
    if total > 0 {
        println!(
            "  Avg Frame Size:    {:.1} bytes",
            total_frame_bytes as f64 / total as f64
        );
    }
    println!("  Stream Size:       {} bytes", info.total_bytes);

    Ok(())
}

// ─── Legacy: Framed Stream Inspection ───────────────────────────────────────

fn inspect_framed_stream(
    bytes: &[u8],
    verbose: bool,
    first: usize,
    last: usize,
    show_all: bool,
) -> Result<()> {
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
        println!(
            "📋 Showing packets {} to {}",
            first,
            if effective_last == usize::MAX {
                "end"
            } else {
                &last.to_string()
            }
        );
    }
    println!();

    while offset + 2 <= bytes.len() {
        // Read length prefix
        let len = u16::from_le_bytes([bytes[offset], bytes[offset + 1]]) as usize;
        offset += 2;

        if offset + len > bytes.len() {
            println!(
                "⚠️  Warning: Truncated packet at offset {} (expected {} bytes, only {} available)",
                offset - 2,
                len,
                bytes.len() - offset
            );
            break;
        }

        let packet_bytes = &bytes[offset..offset + len];
        packet_count += 1;
        total_size += len;

        // Determine if we should show this packet in detail
        let should_show = packet_count >= first && packet_count <= effective_last;

        if should_show {
            println!(
                "📄 Packet #{} (offset: {}, size: {} bytes)",
                packet_count,
                offset - 2,
                len
            );

            match decode(packet_bytes) {
                Ok(telemetry) => {
                    println!("  ✓ Valid MTF packet");
                    println!("  Device: {}", telemetry.device_id);
                    println!("  UUID: {}", format_uuid(&telemetry.uuid));
                    println!("  Sequence: {}", telemetry.sequence_number);
                    println!(
                        "  Timestamp: {} ({} ms)",
                        telemetry.timestamp,
                        format_timestamp(telemetry.timestamp)
                    );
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
    println!(
        "  Average Packet Size: {:.1} bytes",
        total_size as f64 / packet_count as f64
    );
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
        bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7], bytes[8], bytes[9],
    ]);
    let sequence = u32::from_le_bytes([bytes[10], bytes[11], bytes[12], bytes[13]]);
    let device_id_len = bytes[14] as usize;

    println!("📋 Header:");
    println!("  Version: 0x{:02X}", version);
    println!("  Flags: 0b{:08b}", flags);

    let compression = (flags >> 5) & 0b111;
    let is_delta = (flags & 0b0001_0000) != 0;
    let is_proxied = (flags & 0b0000_1000) != 0;

    println!(
        "    Compression: {}",
        match compression {
            0 => "None",
            1 => "LZ4",
            _ => "Unknown",
        }
    );
    println!("    Delta: {}", is_delta);
    println!("    Proxied: {}", is_proxied);

    println!(
        "  Timestamp: {} ({} ms)",
        timestamp,
        format_timestamp(timestamp)
    );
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

    if !telemetry.payload.is_empty() {
        println!();
        println!("  📦 Dynamic Payload:");
        // Convert HashMap<String, Value> to MtfValue::Object for printing
        let mut mtf_map = std::collections::HashMap::with_capacity(telemetry.payload.len());
        for (k, v) in &telemetry.payload {
            mtf_map.insert(
                k.clone(),
                magenta_telemetry_core::types::MtfValue::from(v.clone()),
            );
        }
        let payload_obj = magenta_telemetry_core::types::MtfValue::Object(mtf_map);
        print_mtf_value(&payload_obj, 2);
    }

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

fn print_telemetry_fields_indented(
    telemetry: &magenta_telemetry_core::TelemetryData,
    verbose: bool,
) {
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
    const KI_B: u64 = 1024;
    const MI_B: u64 = KI_B * 1024;
    const GI_B: u64 = MI_B * 1024;
    const TI_B: u64 = GI_B * 1024;

    if bytes >= TI_B {
        format!("{:.2} TiB ({})", bytes as f64 / TI_B as f64, bytes)
    } else if bytes >= GI_B {
        format!("{:.2} GiB ({})", bytes as f64 / GI_B as f64, bytes)
    } else if bytes >= MI_B {
        format!("{:.2} MiB ({})", bytes as f64 / MI_B as f64, bytes)
    } else if bytes >= KI_B {
        format!("{:.2} KiB ({})", bytes as f64 / KI_B as f64, bytes)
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

    // Add dynamic payload size if present
    if !telemetry.payload.is_empty() {
        // Convert to MtfValue to use existing estimator or use it directly
        for v in telemetry.payload.values() {
            size += estimate_mtf_value_json_size(&magenta_telemetry_core::types::MtfValue::from(
                v.clone(),
            ));
        }
    }

    size
}

fn print_mtf_value(value: &magenta_telemetry_core::types::MtfValue, indent: usize) {
    let pad = "  ".repeat(indent);
    match value {
        magenta_telemetry_core::types::MtfValue::Null => println!("{}null", pad),
        magenta_telemetry_core::types::MtfValue::Bool(v) => println!("{}{}", pad, v),
        magenta_telemetry_core::types::MtfValue::U8(v) => println!("{}{}", pad, v),
        magenta_telemetry_core::types::MtfValue::U16(v) => println!("{}{}", pad, v),
        magenta_telemetry_core::types::MtfValue::U32(v) => println!("{}{}", pad, v),
        magenta_telemetry_core::types::MtfValue::U64(v) => println!("{}{}", pad, v),
        magenta_telemetry_core::types::MtfValue::I64(v) => println!("{}{}", pad, v),
        magenta_telemetry_core::types::MtfValue::F32(v) => println!("{}{}", pad, v),
        magenta_telemetry_core::types::MtfValue::F64(v) => println!("{}{}", pad, v),
        magenta_telemetry_core::types::MtfValue::String(v) => println!("{}\"{}\"", pad, v),
        magenta_telemetry_core::types::MtfValue::Binary(v) => {
            println!("{}<binary: {} bytes>", pad, v.len())
        }
        magenta_telemetry_core::types::MtfValue::Array(v) => {
            println!("{}Array(len={})", pad, v.len());
            for item in v {
                print_mtf_value(item, indent + 1);
            }
        }
        magenta_telemetry_core::types::MtfValue::Object(v) => {
            println!("{}Object(fields={})", pad, v.len());
            for (key, val) in v {
                print!("{}{} : ", pad, key);
                // Print value on next line if it's a container
                match val {
                    magenta_telemetry_core::types::MtfValue::Array(_)
                    | magenta_telemetry_core::types::MtfValue::Object(_) => {
                        println!();
                        print_mtf_value(val, indent + 1);
                    }
                    _ => {
                        // For primitives, print on the same line (but print_mtf_value adds a newline)
                        // We need a version that doesn't add padding/newline for the same line
                        print_mtf_value_inline(val);
                    }
                }
            }
        }
    }
}

fn print_mtf_value_inline(value: &magenta_telemetry_core::types::MtfValue) {
    match value {
        magenta_telemetry_core::types::MtfValue::Null => println!("null"),
        magenta_telemetry_core::types::MtfValue::Bool(v) => println!("{}", v),
        magenta_telemetry_core::types::MtfValue::U8(v) => println!("{}", v),
        magenta_telemetry_core::types::MtfValue::U16(v) => println!("{}", v),
        magenta_telemetry_core::types::MtfValue::U32(v) => println!("{}", v),
        magenta_telemetry_core::types::MtfValue::U64(v) => println!("{}", v),
        magenta_telemetry_core::types::MtfValue::I64(v) => println!("{}", v),
        magenta_telemetry_core::types::MtfValue::F32(v) => println!("{}", v),
        magenta_telemetry_core::types::MtfValue::F64(v) => println!("{}", v),
        magenta_telemetry_core::types::MtfValue::String(v) => println!("\"{}\"", v),
        magenta_telemetry_core::types::MtfValue::Binary(v) => {
            println!("<binary: {} bytes>", v.len())
        }
        _ => println!("..."), // Should use print_mtf_value for containers
    }
}

fn estimate_mtf_value_json_size(value: &magenta_telemetry_core::types::MtfValue) -> usize {
    match value {
        magenta_telemetry_core::types::MtfValue::Null => 4,
        magenta_telemetry_core::types::MtfValue::Bool(_) => 5,
        magenta_telemetry_core::types::MtfValue::U8(v) => v.to_string().len(),
        magenta_telemetry_core::types::MtfValue::U16(v) => v.to_string().len(),
        magenta_telemetry_core::types::MtfValue::U32(v) => v.to_string().len(),
        magenta_telemetry_core::types::MtfValue::U64(v) => v.to_string().len(),
        magenta_telemetry_core::types::MtfValue::I64(v) => v.to_string().len(),
        magenta_telemetry_core::types::MtfValue::F32(_) => 10,
        magenta_telemetry_core::types::MtfValue::F64(_) => 15,
        magenta_telemetry_core::types::MtfValue::String(v) => v.len() + 2,
        magenta_telemetry_core::types::MtfValue::Binary(v) => v.len() * 2 + 2, // base64 or hex
        magenta_telemetry_core::types::MtfValue::Array(v) => {
            2 + v
                .iter()
                .map(|item| estimate_mtf_value_json_size(item) + 1)
                .sum::<usize>()
        }
        magenta_telemetry_core::types::MtfValue::Object(v) => {
            2 + v
                .iter()
                .map(|(k, v)| k.len() + 3 + estimate_mtf_value_json_size(v) + 1)
                .sum::<usize>()
        }
    }
}
