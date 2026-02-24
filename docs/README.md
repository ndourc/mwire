# MWire CLI Documentation

**Version:** 1.0.0  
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
8. [Integration Guide](#integration-guide)
9. [Troubleshooting](#troubleshooting)
10. [FAQ](#faq)

---

## Overview

**MWire** (Magenta Wire Format) is a high-performance, schema-agnostic binary data serialization format and CLI tool designed for efficient data transmission, storage, and analysis.

### Key Features

- [Research-Grade]: Benchmarking and statistics tools for publishable data
- [Production-Ready]: Error handling, integrity checks, and pipeline-friendly

### Why MWire?

**Compared to JSON:**
- 2-3x smaller files
- 5-10x faster encoding/decoding
- Built-in compression and checksumming
- Binary format prevents text corruption

**Compared to MessagePack/CBOR:**
- Field-level encoding (sparse data optimization)
- Telemetry-optimized but general-purpose
- Better compression ratios with LZ4
- Research and verification tools included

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
# Clone the repository
git clone https://github.com/ndourc/mwire.git
cd mwire

# Build release binary
cargo build --release --bin mwire

# Binary location
./target/release/mwire
```

### Add to PATH (Optional)

**Windows:**
```powershell
# Copy to a directory in your PATH
copy target\release\mwire.exe C:\Users\YourName\bin\
```

**Linux/macOS:**
```bash
# Copy to /usr/local/bin
sudo cp target/release/mwire /usr/local/bin/

# Or add to user bin
cp target/release/mwire ~/.local/bin/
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
# Basic encoding
mwire encode -i telemetry.json -o telemetry.mtf

# With compression
mwire encode -i telemetry.json -o telemetry.mtf --compress
```

### 2. Decode MTF to JSON

```bash
# Basic decoding
mwire decode -i telemetry.mtf -o output.json

# Pretty-printed JSON
mwire decode -i telemetry.mtf -o output.json --pretty
```

### 3. Inspect MTF Files

```bash
# View first 3 packets (default)
mwire inspect dataset.mtf

# View specific range
mwire inspect dataset.mtf --first 10 --last 20

# View all packets with details
mwire inspect dataset.mtf --show-all --verbose
```

### 4. Verify Data Integrity

```bash
# Round-trip verification
mwire verify telemetry.json

# Verify MTF file
mwire verify telemetry.mtf
```

### 5. Analyze Dataset

```bash
# Show statistics
mwire stats dataset.mtf

# Machine-readable output
mwire stats dataset.mtf --json
```

### 6. Benchmark Performance

```bash
# Performance analysis
mwire benchmark telemetry.json --iterations 1000

# With compression
mwire benchmark telemetry.json --compress

# JSON output for analysis
mwire benchmark telemetry.json --json > results.json
```

---

## Commands Reference

### `encode` - Convert JSON to MTF

**Syntax:**
```bash
mwire encode -i <input.json> -o <output.mtf> [--compress]
```

**Options:**
- `-i, --input <FILE>` - Input JSON file (required)
- `-o, --output <FILE>` - Output MTF file (required)
- `--compress` - Enable LZ4 compression

**Example:**
```bash
mwire encode -i sensor-data.json -o sensor-data.mtf --compress
```

**Input Format:**
```json
{
  "device_id": "sensor-001",
  "uuid": "a1b2c3d4-e5f6-0718-293a-4b5c6d7e8f90",
  "timestamp": 1735686690000,
  "sequence_number": 42,
  "cpu_usage_percent": 45,
  "cpu_temperature": 65.5,
  "memory_total": 17179869184,
  "memory_used": 8589934592
}
```

---

### `decode` - Convert MTF to JSON

**Syntax:**
```bash
mwire decode -i <input.mtf> -o <output.json> [--pretty]
```

**Options:**
- `-i, --input <FILE>` - Input MTF file (required)
- `-o, --output <FILE>` - Output JSON file (required)
- `--pretty` - Pretty-print JSON output

**Example:**
```bash
mwire decode -i sensor-data.mtf -o sensor-data.json --pretty
```

---

### `inspect` - View MTF File Contents

**Syntax:**
```bash
mwire inspect <file.mtf> [OPTIONS]
```

**Options:**
- `--verbose` - Show detailed field information
- `--first <N>` - First packet to display (default: 1)
- `--last <N>` - Last packet to display (default: 3)
- `--show-all` - Show all packets with full details

**Examples:**
```bash
# View first 3 packets (default)
mwire inspect dataset.mtf

# View packets 100-110
mwire inspect dataset.mtf --first 100 --last 110

# View all packets with verbose output
mwire inspect dataset.mtf --show-all --verbose

# Quick header check
mwire inspect dataset.mtf --first 1 --last 1
```

---

### `verify` - Round-Trip Integrity Verification

**Syntax:**
```bash
mwire verify <input.json|input.mtf>
```

**What it does:**
- **JSON input**: Encodes to MTF, decodes back, compares all fields
- **MTF input**: Decodes to data structure, re-encodes, compares binary

**Example:**
```bash
mwire verify telemetry.json
```

**Output Example:**
```
Round-Trip Verification
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

Input: telemetry.json

Mode: JSON -> MTF -> JSON

Step 1/3: Reading JSON... [OK]
Step 2/3: Encoding to MTF... [OK] (137 bytes)
Step 3/3: Decoding MTF... [OK]

Verification Results:
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
  [OK] Device ID: magenta-device-001
  [OK] UUID: a1b2c3d4-e5f6-0718-293a-4b5c6d7e8f90
  [OK] Timestamp: 1735686690000
  [OK] Sequence: 42
  [OK] CPU Usage: 45
  [OK] CPU Temperature: 65.5
  [OK] Memory Total: 17179869184
  [OK] Memory Used: 8589934592
  ...

VERIFICATION PASSED
   All fields match perfectly. Zero-loss serialization confirmed.

Size Analysis:
  JSON size: 582 bytes
  MTF size: 137 bytes
  Reduction: 76.5%
```

**Exit Codes:**
- `0` - Verification passed
- `1` - Verification failed (data mismatch)
- `2` - File read/parse error

---

### `benchmark` - Performance Analysis

**Syntax:**
```bash
mwire benchmark <input.json|input.mtf> [OPTIONS]
```

**Options:**
- `-n, --iterations <N>` - Number of iterations (default: 1000)
- `--compress` - Enable compression (for JSON input)
- `--json` - Output results as JSON

**Examples:**
```bash
# Basic benchmark
mwire benchmark telemetry.json --iterations 5000

# With compression
mwire benchmark telemetry.json --compress --iterations 10000

# Machine-readable output
mwire benchmark telemetry.json --json > bench-results.json
```

**Output Example:**
```
Performance Benchmark
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

Input: telemetry.json
Iterations: 1000
Compression: None

Loading JSON... [OK] (582 bytes)

Running 1000 encode iterations...
[OK] Encoding complete

Running 1000 decode iterations...
[OK] Decoding complete

Benchmark Results
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

Encoding Performance:
  Total time: 15.23 ms
  Average time: 0.0152 ms per record
  Throughput: 65,658 records/second

Decoding Performance:
  Total time: 8.94 ms
  Average time: 0.0089 ms per record
  Throughput: 111,857 records/second

Size Analysis:
  Input (JSON): 582 bytes
  Output (MTF): 137 bytes
  Compression ratio: 4.25x
  Size reduction: 76.5%

Benchmark complete!

Tip: Use --json flag for machine-readable output
```

---

### `stats` - Dataset Statistics

**Syntax:**
```bash
mwire stats <file.mtf> [--json]
```

**Options:**
- `--json` - Output as JSON

**Example:**
```bash
# Human-readable stats
mwire stats dataset.mtf

# Machine-readable
mwire stats dataset.mtf --json
```

**Output Example:**
```
MTF File Statistics
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

File: dataset.mtf

Analyzing file... [OK]

File Information:
  Size: 2780000 bytes (2.65 MiB)
  Total packets: 20000
  Average packet size: 137.0 bytes

Device Information:
  Unique devices: 1
    - magenta-device-001

Timestamp Analysis:
  First timestamp: 1735686690000
  Last timestamp: 1735706689000
  Range: 19999000 ms (5.56 hours)
  Avg sampling interval: 1000.00 ms (~1.00 Hz)

Field Presence (out of 20000 packets):
  CPU Usage            #################### 20000/20000  (100.0%)
  CPU Temperature      #################### 20000/20000  (100.0%)
  CPU Frequency        #################### 20000/20000  (100.0%)
  Memory Total         #################### 20000/20000  (100.0%)
  Memory Used          #################### 20000/20000  (100.0%)
  Disk Total           #################### 20000/20000  (100.0%)
  Disk Used            #################### 20000/20000  (100.0%)
  Network RX           #################### 20000/20000  (100.0%)
  Network TX           #################### 20000/20000  (100.0%)
  Uptime               #################### 20000/20000  (100.0%)

Data Completeness:
  Populated fields: 200000 / 340000
  Completeness: 58.8%

Tip: Use --json flag for machine-readable output
```

---

### `stress-test` - High-Volume Performance Testing

**Syntax:**
```bash
mwire stress-test [OPTIONS]
```

**Options:**
- `-c, --count <N>` - Number of iterations (default: 10000)
- `--delta` - Enable delta encoding
- `--compress` - Enable compression

**Example:**
```bash
mwire stress-test --count 100000 --compress
```

---

## Format Specification

### MTF Binary Format (MTS-1)

**Packet Structure:**

```
┌─────────────────────────────────────────┐
│ HEADER (15 bytes)                       │
├─────────────────────────────────────────┤
│ Version (1 byte): 0x01                  │
│ Flags (1 byte):                         │
│   - Bits 7-5: Compression (000=None,    │
│               001=LZ4)                   │
│   - Bit 4: Delta encoding flag          │
│   - Bit 3: Proxied flag                 │
│   - Bits 2-0: Reserved (0)              │
│ Timestamp (8 bytes): i64 milliseconds   │
│ Sequence (4 bytes): u32                 │
│ Device ID Length (1 byte): u8           │
├─────────────────────────────────────────┤
│ VARIABLE DATA                           │
├─────────────────────────────────────────┤
│ Device ID (variable): UTF-8 string      │
│ UUID (16 bytes): Binary UUID            │
│ Payload (variable): Field-encoded data  │
├─────────────────────────────────────────┤
│ CHECKSUM (4 bytes)                      │
├─────────────────────────────────────────┤
│ CRC32 (4 bytes): Little-endian u32      │
└─────────────────────────────────────────┘
```

---

## Use Cases

### 1. IoT Sensor Data Pipeline

```bash
# Collect sensor data as JSON
sensor-collector --output sensors.json

# Compress for transmission
mwire encode -i sensors.json -o sensors.mtf --compress

# Transmit (70% smaller)
scp sensors.mtf server:/data/

# Decode on server
mwire decode -i sensors.mtf -o sensors.json --pretty
```

### 2. Time-Series Database Ingestion

```bash
# Convert metrics to MTF
mwire encode -i metrics.json -o metrics.mtf

# Verify integrity
mwire verify metrics.mtf

# Analyze before import
mwire stats metrics.mtf
```

---

## Performance

### Benchmark Results

Tested on: Intel i7-9700K, 16GB RAM, NVMe SSD

| Operation | Throughput | Latency (avg) |
|-----------|-----------|---------------|
| Encode | 65,000 records/sec | 0.015 ms |
| Decode | 112,000 records/sec | 0.009 ms |

---

## Troubleshooting

### Common Issues

#### 1. Checksum Mismatch Error

**Cause:** File corruption or attempting to read a framed stream as a single packet

**Solution:**
```bash
# Try inspect to see file structure
mwire inspect file.mtf

# Verify file integrity
mwire verify file.mtf
```

#### 2. Version Mismatch

**Cause:** File is not MTF format or is a framed stream

**Solution:**
```bash
# Check file type
file dataset.mtf

# Try inspection
mwire inspect dataset.mtf --first 1 --last 1
```

---

## FAQ

### Q: Is MWire only for telemetry data?

**A:** No! While optimized for telemetry, MWire is schema-agnostic and works with any structured data: logs, metrics, time-series, events, etc.

### Q: Does MWire support streaming?

**A:** Currently MWire processes complete files. Streaming support is planned for a future release.

---

## Support

- **Issues**: [GitHub Issues](https://github.com/ndourc/mwire/issues)
- **Documentation**: This guide + API docs
- **Examples**: See `examples/` directory

---

## License

MIT License - See LICENSE file for details

---

**MWire: Fast. Compact. Verified.**

Last Updated: 2026-02-24
