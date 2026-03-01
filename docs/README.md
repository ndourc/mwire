# MWire CLI Documentation

**Version:** 1.1.0  
**Status:** Production Ready  
**License:** MIT

---

## Table of Contents

1. [Overview](#overview)
2. [Installation](#installation)
3. [Quick Start](#quick-start)
4. [Commands Reference](#commands-reference)
5. [Format Specification](#format-specification)
6. [Use Cases](#use-cases)
7. [Performance](#performance)
8. [Troubleshooting](#troubleshooting)
9. [FAQ](#faq)

---

## Overview

**MWire** (Magenta Wire Format) is a high-performance, schema-agnostic binary data serialization format and CLI tool designed for efficient data transmission, storage, and analysis.

### Key Features

- **Schema-Agnostic**: Works with any JSON structure — not limited to predefined schemas
- **MTS1 Stream Format**: Automatic schema table extraction + delta encoding for JSON arrays
- **LZ4 Compression**: Optional whole-body LZ4 compression for maximum size reduction
- **CRC32 Integrity**: Every stream and packet is checksummed
- **Full Transparency**: Inspect any `.mtf` file to see every record, field, and frame type
- **Round-Trip Verified**: Verify command confirms zero-loss encode/decode

### Why MWire?

**Compared to JSON:**

- 50–87% smaller files (schema table eliminates repeated field names; delta encoding eliminates unchanged values)
- Built-in compression and checksumming
- Binary format prevents text corruption

**Compared to MessagePack/CBOR:**

- Schema table: field names stored once, referenced by u16 index
- Delta encoding: only changed fields are encoded between snapshots
- Whole-body LZ4 compression over the entire frame blob
- Verification and inspection tools included

**Ideal For:**

- IoT and sensor data pipelines
- Time-series databases
- Application telemetry and metrics
- High-frequency data logging
- Network-constrained environments
- Cost-sensitive cloud storage

---

## Installation

### Prerequisites

- Rust 1.70+ (for building from source)
- Cargo package manager

### Build from Source

```bash
git clone https://github.com/ndourc/mwire.git
cd mwire
cargo build --release --bin mwire
# Binary at: target/release/mwire(.exe)
```

### Add to PATH (Optional)

**Windows:**

```powershell
copy target\release\mwire.exe C:\Program Files\MWire\
# Add C:\Program Files\MWire\ to your system PATH
```

**Linux/macOS:**

```bash
sudo cp target/release/mwire /usr/local/bin/
```

### Verify Installation

```bash
mwire --version
mwire --help
```

---

## Quick Start

### 1. Encode JSON to MTF

```bash
# JSON array of objects → MTS1 stream (auto-detected)
mwire encode -i dataset.json -o dataset.mtf

# With LZ4 compression
mwire encode -i dataset.json -o dataset.mtf --compress

# Single JSON object → legacy MTF packet
mwire encode -i device.json -o device.mtf
```

### 2. Decode MTF to JSON

```bash
mwire decode -i dataset.mtf -o output.json --pretty
```

### 3. Inspect MTF Files

```bash
# First 3 records (default)
mwire inspect dataset.mtf

# Full reconstructed records
mwire inspect dataset.mtf --verbose

# Specific range
mwire inspect dataset.mtf --first 10 --last 20

# All records
mwire inspect dataset.mtf --show-all
```

### 4. Verify Data Integrity

```bash
# Round-trip verification
mwire verify dataset.mtf

# Verify against original JSON source
mwire verify dataset.mtf --strict --source original.json

# Verify JSON (encode → decode → compare)
mwire verify dataset.json
```

For detailed command reference, see [API.md](API.md).  
For the binary format specification, see [FORMAT.md](FORMAT.md).

---

## Commands Reference

MWire provides seven commands:

| Command       | Description                          |
| ------------- | ------------------------------------ |
| `encode`      | Convert JSON to binary MTF format    |
| `decode`      | Convert MTF back to JSON             |
| `inspect`     | View internal structure of MTF files |
| `verify`      | Round-trip integrity verification    |
| `stats`       | Analyze dataset statistics           |
| `benchmark`   | Performance measurement              |
| `stress-test` | Synthetic high-volume testing        |

See [API.md](API.md) for full command documentation with all flags and examples.

---

## Format Specification

MWire supports two binary formats:

### MTS1 Stream Format (Primary)

Used when encoding JSON arrays of objects. Features:

- **Schema table**: Field names stored once, sorted alphabetically, referenced by u16 index
- **Snapshot frames**: Full record data every Nth record (default: 10)
- **Delta frames**: Only changed fields between snapshots
- **Whole-body LZ4**: All frames compressed as a single block
- **CRC32 checksum**: Integrity verification footer

See [FORMAT.md](FORMAT.md) for the complete wire format specification.

### Legacy MTF Packet Format

Used for single JSON objects. 15-byte header with version, flags, timestamp, sequence number, and device ID, followed by field-encoded payload and CRC32 checksum.

---

## Use Cases

### Telemetry Data Pipeline

```bash
# Collect → encode → verify → transmit → decode
mwire encode -i readings.json -o readings.mtf --compress
mwire verify readings.mtf --source readings.json
scp readings.mtf server:/incoming/
mwire decode -i readings.mtf -o readings.json --pretty
```

### Data Archiving

```bash
# Encode for long-term storage (87% smaller than JSON)
mwire encode -i logs_2026_q1.json -o logs_2026_q1.mtf --compress
mwire verify logs_2026_q1.mtf --strict --source logs_2026_q1.json

# Inspect without full decode
mwire inspect logs_2026_q1.mtf --first 1 --last 10
```

### CI/CD Data Validation

```bash
#!/bin/bash
set -e
mwire encode -i test_data.json -o test_data.mtf
mwire verify test_data.mtf --strict --source test_data.json
echo "Data integrity confirmed"
```

---

## Performance

### Size Benchmarks

Tested with 25,957-record Spotify dataset (10.0 MB JSON):

| Format                     | Size             | Reduction |
| -------------------------- | ---------------- | --------- |
| Raw JSON                   | 10,511,483 bytes | —         |
| MTS1 stream (uncompressed) | 4,440,224 bytes  | 57.8%     |
| MTS1 stream + LZ4          | 1,340,041 bytes  | 87.3%     |

---

## Troubleshooting

### "Unsupported version: 77"

The file is an MTS1 stream but the tool is using an older build that doesn't support them. Update to the latest MWire release.

### "Checksum mismatch"

The file may be corrupted or truncated. Use `mwire inspect file.mtf --first 1 --last 1` to check basic structure.

### "Stream too short" / "Truncated frame data"

The `.mtf` file is incomplete. Re-encode from the source JSON.

### "cannot find the path specified"

Verify you are in the correct directory and the file paths are relative to your current working directory.

---

## FAQ

**Q: Is MWire only for telemetry data?**  
No. MWire is schema-agnostic — it works with any JSON data: logs, metrics, events, product catalogs, or any array of objects.

**Q: Is the encoding lossy?**  
No. MWire preserves full precision. Use `mwire verify` to confirm zero-loss round-trips.

**Q: How does delta encoding work?**  
Every Nth record (default: 10) is a full **snapshot**. Records between snapshots are **deltas** that only contain changed fields. The decoder maintains state and applies deltas to reconstruct complete records.

**Q: Can I inspect compressed files?**  
Yes. All commands handle compressed and uncompressed MTS1 streams transparently. Decompression is automatic.

**Q: What types are supported?**  
MWire encodes: strings, integers (i64), floats (f64), booleans, null, nested objects, and arrays.

---

**MWire: Fast. Compact. Verified.**
