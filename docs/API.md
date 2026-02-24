# MWire API Reference

Complete command-line interface reference for MWire CLI.

---

## Global Options

Available for all commands:

| Option | Description |
|--------|-------------|
| `--help` | Show help information |
| `--version` | Show version information |

---

## Commands

### `encode`

Convert JSON files to MTF binary format.

**Synopsis:**
```bash
mwire encode --input <FILE> --output <FILE> [--compress]
```

**Arguments:**

| Argument | Short | Required | Description |
|----------|-------|----------|-------------|
| `--input` | `-i` | Yes | Input JSON file path |
| `--output` | `-o` | Yes | Output MTF file path |
| `--compress` | - | No | Enable LZ4 compression |

**Exit Codes:**
- `0` - Success
- `1` - Input file not found
- `2` - JSON parse error
- `3` - Encoding error
- `4` - Output write error

**Examples:**
```bash
# Basic encoding
mwire encode -i data.json -o data.mtf

# With compression
mwire encode -i data.json -o data.mtf --compress

# Using full paths
mwire encode --input /path/to/input.json --output /path/to/output.mtf
```

---

### `decode`

Convert MTF binary files to JSON.

**Synopsis:**
```bash
mwire decode --input <FILE> --output <FILE> [--pretty]
```

**Arguments:**

| Argument | Short | Required | Description |
|----------|-------|----------|-------------|
| `--input` | `-i` | Yes | Input MTF file path |
| `--output` | `-o` | Yes | Output JSON file path |
| `--pretty` | - | No | Pretty-print JSON output |

**Exit Codes:**
- `0` - Success
- `1` - Input file not found
- `2` - MTF decode error
- `3` - Checksum mismatch
- `4` - Output write error

**Examples:**
```bash
# Basic decoding
mwire decode -i data.mtf -o data.json

# Pretty-printed output
mwire decode -i data.mtf -o data.json --pretty

# Decode to stdout (future feature)
# mwire decode -i data.mtf -o - --pretty
```

---

### `inspect`

Inspect MTF file contents without full decoding.

**Synopsis:**
```bash
mwire inspect <FILE> [OPTIONS]
```

**Arguments:**

| Argument | Short | Default | Description |
|----------|-------|---------|-------------|
| `<FILE>` | - | Required | MTF file to inspect |
| `--verbose` | - | false | Show detailed field information |
| `--first` | - | 1 | First packet number to display (1-indexed) |
| `--last` | - | 3 | Last packet number to display |
| `--show-all` | - | false | Show all packets with full details |

**Exit Codes:**
- `0` - Success
- `1` - File not found
- `2` - Invalid MTF format
- `3` - Read error

**Examples:**
```bash
# Quick inspection (first 3 packets)
mwire inspect dataset.mtf

# View specific range
mwire inspect dataset.mtf --first 10 --last 20

# View single packet
mwire inspect dataset.mtf --first 5 --last 5

# Show all packets with full telemetry
mwire inspect dataset.mtf --show-all

# Verbose mode for extra fields
mwire inspect dataset.mtf --show-all --verbose

# Check large file without processing all
mwire inspect huge-dataset.mtf --first 1 --last 100
```

**Output Sections:**

1. **File Information**: Size, packet count
2. **Header Details**: Version, flags, compression, timestamps
3. **Packet Data**: Device ID, UUID, sequence, timestamp
4. **Telemetry Fields**: All populated metrics
5. **Summary**: Total packets, size analysis

---

### `verify`

Perform round-trip verification to ensure zero-loss encoding.

**Synopsis:**
```bash
mwire verify <FILE> [--strict]
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `<FILE>` | JSON or MTF file to verify |
| `--strict`| Perform deep structural comparison |

**Behavior:**

- **JSON Input**: Encodes to MTF -> Decodes back -> Compares all fields
- **MTF Input**: Decodes to data structure, re-encodes, compares binary

**Exit Codes:**
- `0` - Verification passed (all fields match)
- `1` - Verification failed (mismatch detected)
- `2` - File read/parse error

**Examples:**
```bash
# Verify JSON encoding
mwire verify telemetry.json

# Verify with strict structural check
mwire verify telemetry.json --strict

# Verify MTF decoding
mwire verify telemetry.mtf

# Use in scripts
if mwire verify data.json; then
    echo "Data integrity confirmed"
else
    echo "Verification failed!"
    exit 1
fi
```

**Output:**
- Field-by-field comparison
- Mismatch details (if any)
- Size analysis
- Pass/fail status

---

### `benchmark`

Measure encoding/decoding performance.

**Synopsis:**
```bash
mwire benchmark <FILE> [OPTIONS]
```

**Arguments:**

| Argument | Short | Default | Description |
|----------|-------|---------|-------------|
| `<FILE>` | - | Required | JSON or MTF file to benchmark |
| `--iterations` | `-n` | 1000 | Number of encode/decode iterations |
| `--compress` | - | false | Enable LZ4 compression (JSON input only) |
| `--json` | - | false | Output results as JSON |

**Exit Codes:**
- `0` - Success
- `1` - File read error
- `2` - Benchmark error

**Examples:**
```bash
# Basic benchmark
mwire benchmark data.json

# High iteration count
mwire benchmark data.json --iterations 10000
```

**Output Metrics:**

**Human-Readable:**
- Encode: Total time, average time, throughput (records/sec)
- Decode: Total time, average time, throughput (records/sec)
- Size: Input size, output size, compression ratio, reduction %

**JSON Format:**
```json
{
  "input_file": "data.json",
  "iterations": 1000,
  "mode": "JSON Encoding",
  "encode_total_ms": 15.23,
  "encode_avg_ms": 0.0152,
  "encode_throughput_rps": 65658.0,
  "decode_total_ms": 8.94,
  "decode_avg_ms": 0.0089,
  "decode_throughput_rps": 111857.0,
  "input_size_bytes": 582,
  "output_size_bytes": 137,
  "compression_ratio": 4.25,
  "size_reduction_percent": 76.5
}
```

---

### `stats`

Analyze MTF file and show dataset statistics.

**Synopsis:**
```bash
mwire stats <FILE> [--json]
```

**Arguments:**

| Argument | Short | Default | Description |
|----------|-------|---------|-------------|
| `<FILE>` | - | Required | MTF file to analyze |
| `--json` | - | false | Output as JSON |

**Exit Codes:**
- `0` - Success
- `1` - File not found
- `2` - Analysis error

**Examples:**
```bash
# Human-readable statistics
mwire stats dataset.mtf

# Machine-readable output
mwire stats dataset.mtf --json
```

**Output Metrics:**

**File Information:**
- Total file size
- Number of packets
- Average packet size

**Device Information:**
- Unique device count
- Device ID list

**Timestamp Analysis:**
- First/last timestamps
- Time range
- Average sampling interval
- Sampling frequency

**Field Presence:**
- Per-field presence count and percentage
- Visual bar charts (terminal mode)
- Total populated fields
- Data completeness percentage

**JSON Format:**
```json
{
  "file_path": "dataset.mtf",
  "file_size_bytes": 2780000,
  "total_packets": 20000,
  "avg_packet_size_bytes": 137.0,
  "unique_devices": 1,
  "device_ids": ["magenta-device-001"],
  "first_timestamp": 1735686690000,
  "last_timestamp": 1735706689000,
  "timestamp_range_ms": 19999000
}
```

---

### `stress-test`

High-volume performance testing with synthetic data.

**Synopsis:**
```bash
mwire stress-test [OPTIONS]
```

**Arguments:**

| Argument | Short | Default | Description |
|----------|-------|---------|-------------|
| `--count` | `-c` | 10000 | Number of iterations |
| `--delta` | - | false | Enable delta encoding |
| `--compress` | - | false | Enable LZ4 compression |

**Exit Codes:**
- `0` - Success
- `1` - Stress test failed

**Examples:**
```bash
# Default test (10,000 iterations)
mwire stress-test

# High-volume test
mwire stress-test --count 1000000
```

---

## Environment Variables

Currently, MWire does not use environment variables for configuration.

**Planned:**
- `MWIRE_LOG_LEVEL` - Logging verbosity (error, warn, info, debug)

---

## Configuration Files

**Planned feature:** `.mwire.toml` configuration file support.

---

## Input/Output Formats

### JSON Input Format

Required fields:
```json
{
  "device_id": "string",
  "uuid": "string (hex format with dashes)",
  "timestamp": "i64 (milliseconds)",
  "sequence_number": "u32"
}
```

---

## Error Codes

| Code | Meaning |
|------|---------|
| 0 | Success |
| 1 | General error / Validation failure |
| 2 | File I/O error |
| 3 | Format/Parse error |
| 4 | Checksum mismatch |

---

## Best Practices

### Performance

1. **Use compression for network transmission**
   ```bash
   mwire encode -i data.json -o data.mtf --compress
   ```

2. **Benchmark before deployment**
   ```bash
   mwire benchmark sample.json --iterations 10000
   ```

### Data Validation

1. **Always verify after encoding**
   ```bash
   mwire encode -i data.json -o data.mtf
   mwire verify data.json
   ```

---

## Changelog

### Version 1.0.0 (Current)

**Features:**
- encode/decode commands
- inspect with packet range selection
- verify with round-trip testing
- benchmark performance analysis
- stats dataset statistics
- stress-test high-volume testing

**Improvements:**
- CRC32 checksum validation
- LZ4 compression support
- Framed stream detection
- JSON output options

---

**Last Updated:** 2026-02-24
