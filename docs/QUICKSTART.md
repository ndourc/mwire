# MWire Quick Start Guide

Get up and running with MWire in 5 minutes.

---

## 1. Installation (1 minute)

```bash
# Navigate to the project
cd magenta-telemetry-format

# Build the release binary
cargo build --release --bin mwire

# Optional: Add to PATH
# Windows: copy target\release\mwire.exe to a directory in PATH
# Linux/macOS: sudo cp target/release/mwire /usr/local/bin/
```

**Verify:**
```bash
mwire --version
```

---

## 2. Create Sample Data (30 seconds)

Create `sample.json`:
```json
{
  "device_id": "sensor-001",
  "uuid": "a1b2c3d4-e5f6-0718-293a-4b5c6d7e8f90",
  "timestamp": 1735686690000,
  "sequence_number": 1,
  "cpu_usage_percent": 45,
  "cpu_temperature": 65.5,
  "cpu_frequency": 2400,
  "memory_total": 17179869184,
  "memory_used": 8589934592,
  "disk_total": 1099511627776,
  "disk_used": 549755813888,
  "network_rx_bytes": 1234567890,
  "network_tx_bytes": 987654321
}
```

---

## 3. Basic Operations (2 minutes)

### Encode JSON to MTF

```bash
mwire encode -i sample.json -o sample.mtf
```

**Output:**
```
✓ Encoded successfully
  Input: 378 bytes
  Output: 137 bytes
  Reduction: 63.8%
```

### Decode MTF to JSON

```bash
mwire decode -i sample.mtf -o output.json --pretty
```

### Inspect MTF File

```bash
mwire inspect sample.mtf
```

**Output:**
```
📦 MTF File: sample.mtf
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

File Size: 137 bytes

📋 Header:
  Version: 0x01
  Flags: 0b00000000
    Compression: None
    Delta: false
    Proxied: false
  Timestamp: 1735686690000
  Sequence: 1
  Device ID Length: 10 bytes

🔖 Identity:
  Device ID: sensor-001
  UUID: a1b2c3d4-e5f6-0718-293a-4b5c6d7e8f90

📊 Telemetry Data:
  CPU Usage: 45%
  CPU Temperature: 65.5°C
  CPU Frequency: 2400 MHz
  Memory Total: 16.00 GB
  Memory Used: 8.00 GB
  ...
```

---

## 4. Verify Integrity (30 seconds)

```bash
mwire verify sample.json
```

**Output:**
```
🔍 Round-Trip Verification
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

Step 1/3: Reading JSON... ✓
Step 2/3: Encoding to MTF... ✓ (137 bytes)
Step 3/3: Decoding MTF... ✓

🔬 Verification Results:
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
  ✓ Device ID: sensor-001
  ✓ UUID: a1b2c3d4-e5f6-0718-293a-4b5c6d7e8f90
  ✓ Timestamp: 1735686690000
  ✓ Sequence: 1
  ✓ CPU Usage: 45
  ✓ CPU Temperature: 65.5
  ...

✅ VERIFICATION PASSED
   All fields match perfectly. Zero-loss serialization confirmed.
```

---

## 5. Performance Testing (1 minute)

```bash
mwire benchmark sample.json --iterations 1000
```

**Output:**
```
⚡ Performance Benchmark
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

Iterations: 1000

⚙️ Encoding Performance:
  Total time: 15.23 ms
  Average time: 0.0152 ms per record
  Throughput: 65,658 records/second

🔓 Decoding Performance:
  Total time: 8.94 ms
  Average time: 0.0089 ms per record
  Throughput: 111,857 records/second

💾 Size Analysis:
  Input (JSON): 378 bytes
  Output (MTF): 137 bytes
  Compression ratio: 2.76x
  Size reduction: 63.8%
```

---

## Common Workflows

### Workflow 1: Data Pipeline

```bash
# 1. Collect data
app-collector --output telemetry.json

# 2. Compress for transmission
mwire encode -i telemetry.json -o telemetry.mtf --compress

# 3. Verify before sending
mwire verify telemetry.json

# 4. Transmit (smaller file size)
scp telemetry.mtf server:/incoming/

# 5. Decode on server
mwire decode -i telemetry.mtf -o telemetry.json --pretty
```

### Workflow 2: Quality Assurance

```bash
# 1. Encode dataset
mwire encode -i dataset.json -o dataset.mtf

# 2. Verify integrity
mwire verify dataset.json || exit 1

# 3. Check statistics
mwire stats dataset.mtf

# 4. Benchmark performance
mwire benchmark dataset.json --iterations 5000
```

### Workflow 3: Batch Processing

```bash
#!/bin/bash
# Process all JSON files in a directory

for file in data/*.json; do
    base=$(basename "$file" .json)
    
    echo "Processing $file..."
    
    # Encode
    mwire encode -i "$file" -o "mtf/$base.mtf" --compress
    
    # Verify
    if ! mwire verify "$file"; then
        echo "ERROR: Verification failed for $file"
        continue
    fi
    
    echo "✓ $file processed successfully"
done

echo "Batch processing complete"
```

---

## Next Steps

1. **Read the full documentation**: [docs/README.md](README.md)
2. **Explore API reference**: [docs/API.md](API.md)
3. **Check examples**: [examples/](../examples/)
4. **View format spec**: [docs/FORMAT.md](FORMAT.md)

---

## Tips

### Compression

Use `--compress` for:
- Network transmission
- Long-term storage
- Large datasets

Don't use compression for:
- Frequently accessed data (decode overhead)
- Already compressed data
- Real-time streaming (latency sensitive)

### Verification

Always verify:
- After encoding important data
- Before committing to database
- In CI/CD pipelines

### Inspection

Use packet ranges for large files:
```bash
# Quick check
mwire inspect large-file.mtf --first 1 --last 10

# Specific section
mwire inspect large-file.mtf --first 1000 --last 1100

# Full analysis (may be slow)
mwire inspect large-file.mtf --show-all
```

---

## Troubleshooting

### "Checksum mismatch" error

```bash
# Inspect to diagnose
mwire inspect problematic.mtf --first 1 --last 1

# Try verification
mwire verify problematic.mtf
```

### "Unsupported version" error

The file might be:
- Not an MTF file
- A framed stream being read as single packet
- Corrupted

Solution:
```bash
file dataset.mtf  # Check file type
mwire inspect dataset.mtf  # Auto-detects format
```

### Performance issues

For large files:
```bash
# Use compression
mwire encode -i large.json -o large.mtf --compress

# Limit inspection
mwire inspect large.mtf --first 1 --last 100
```

---

## Help

```bash
# General help
mwire --help

# Command-specific help
mwire encode --help
mwire inspect --help
mwire benchmark --help
```

---

**You're ready to use MWire!** 🚀

For detailed documentation, see [docs/README.md](README.md)
