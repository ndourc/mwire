# MWire Quick Start Guide

Get up and running with MWire in 5 minutes.

---

## Prerequisites

- A built `mwire` binary (see [Building](#building)) or the pre-built release
- A JSON file to encode

## Building

```bash
git clone https://github.com/ndourc/mwire.git
cd mwire
cargo build --release --bin mwire
```

The binary is at `target/release/mwire` (or `mwire.exe` on Windows).

---

## Step 1: Prepare Your Data

MWire works with any JSON. It's most effective with JSON arrays of objects — datasets, logs, sensor readings, etc.

**Example: `sensors.json`**

```json
[
  {
    "device_id": "sensor-001",
    "temperature": 22.5,
    "humidity": 45.2,
    "timestamp": 1700000000,
    "status": "active"
  },
  {
    "device_id": "sensor-001",
    "temperature": 22.6,
    "humidity": 45.2,
    "timestamp": 1700000001,
    "status": "active"
  },
  {
    "device_id": "sensor-001",
    "temperature": 22.7,
    "humidity": 45.1,
    "timestamp": 1700000002,
    "status": "active"
  }
]
```

Notice: `device_id`, `humidity`, and `status` are often unchanged between consecutive records. MWire's delta encoding exploits this — only changed fields are stored.

---

## Step 2: Encode

```bash
mwire encode -i sensors.json -o sensors.mtf
```

MWire auto-detects the JSON array and uses the **MTS1 stream format**:

- Field names are extracted into a **schema table** (stored once)
- The first record is a **snapshot** (all fields)
- Subsequent records are **deltas** (only changed fields)

Add `--compress` for LZ4 compression:

```bash
mwire encode -i sensors.json -o sensors.mtf --compress
```

**Expected output:**

```
✓ Encoded 3 records to sensors.mtf
  Format: MTS1 stream (schema table + delta encoding)
  Compression: LZ4 (whole-body)
  Snapshot interval: 10
```

---

## Step 3: Inspect

View what's inside the binary file:

```bash
mwire inspect sensors.mtf
```

**Expected output:**

```
📋 Stream Header:
  Magic:     MTS1
  Version:   1
  Compressed: No
  Records:   3
  Snapshot Interval: every 10 records

📜 Schema Table (5 fields):
  [  0] device_id
  [  1] humidity
  [  2] status
  [  3] temperature
  [  4] timestamp

📸 Record #1 [SNAPSHOT] — 5 encoded fields, 52 bytes
  ── Fields ──
    device_id            : "sensor-001"
    humidity             : 45.2
    status               : "active"
    temperature          : 22.5
    timestamp            : 1700000000

📝 Record #2 [DELTA] — 1 encoded fields, 12 bytes
  ── Changed Fields ──
    temperature          : 22.6

📝 Record #3 [DELTA] — 2 encoded fields, 20 bytes
  ── Changed Fields ──
    humidity             : 45.1
    temperature          : 22.7

📊 Stream Summary:
  Total records: 3
  Snapshots: 1 (33.3%)
  Deltas: 2 (66.7%)
  Average frame size: 28.0 bytes
```

**Key observations:**

- Record #1 is a **snapshot** with all 5 fields
- Record #2 is a **delta** — only `temperature` changed (1 field instead of 5)
- Record #3 is a **delta** — `temperature` and `humidity` changed (2 fields)
- Average frame size is much smaller than encoding every record fully

Use `--verbose` to see the full reconstructed state at each record:

```bash
mwire inspect sensors.mtf --verbose
```

---

## Step 4: Decode

Convert back to JSON:

```bash
mwire decode -i sensors.mtf -o output.json --pretty
```

The output is a complete JSON array — every record has all fields, even those from delta frames:

```json
[
  {
    "device_id": "sensor-001",
    "humidity": 45.2,
    "status": "active",
    "temperature": 22.5,
    "timestamp": 1700000000
  },
  {
    "device_id": "sensor-001",
    "humidity": 45.2,
    "status": "active",
    "temperature": 22.6,
    "timestamp": 1700000001
  },
  {
    "device_id": "sensor-001",
    "humidity": 45.1,
    "status": "active",
    "temperature": 22.7,
    "timestamp": 1700000002
  }
]
```

---

## Step 5: Verify

Confirm zero-loss round-trip:

```bash
mwire verify sensors.mtf --strict --source sensors.json
```

**Expected output:**

```
Verifying sensors.mtf ...
Input: MTS1 stream (3 records)
Decode: MTS1 → 3 records
Re-encode → Re-decode: ✓ 3 records match
Reconciling against source: sensors.json
✓ Source has 3 records
✓ All records match source
✅ VERIFICATION PASSED
```

Or verify JSON directly (encode → decode → compare):

```bash
mwire verify sensors.json
```

---

## Common Workflows

### Compress & Ship

```bash
mwire encode -i data.json -o data.mtf --compress
mwire verify data.mtf --source data.json
# Ship data.mtf (87% smaller than data.json)
```

### Quick Inspection

```bash
# See structure and first few records
mwire inspect data.mtf

# Check specific record range
mwire inspect data.mtf --first 100 --last 105

# Full verbose view
mwire inspect data.mtf --show-all --verbose
```

### Batch Processing

```bash
# Encode all JSON files in a directory
for f in data/*.json; do
  mwire encode -i "$f" -o "${f%.json}.mtf" --compress
done

# Verify all MTF files
for f in data/*.mtf; do
  mwire verify "$f" || echo "FAILED: $f"
done
```

---

## Tips

- **JSON arrays work best**: MTS1 stream format with delta encoding is most effective for arrays of similar objects
- **Single objects work too**: They use the legacy MTF packet format automatically
- **Always verify important data**: `mwire verify --strict --source` is your safety net
- **Inspect first, decode later**: Use `mwire inspect` to understand what's in a file without full decode
- **Compression is optional but recommended**: `--compress` adds negligible encoding time but saves significant space (30–87% depending on data characteristics)

---

## Next Steps

- [Full Command Reference](API.md) — All flags and options
- [Format Specification](FORMAT.md) — Binary wire format details
- [Main Documentation](README.md) — Use cases and performance benchmarks
