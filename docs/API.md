# MWire CLI — Command Reference

Complete reference for all MWire CLI commands, flags, and usage patterns.

---

## Table of Contents

- [encode](#encode--convert-json-to-mtf)
- [decode](#decode--convert-mtf-to-json)
- [inspect](#inspect--view-mtf-file-internals)
- [verify](#verify--round-trip-integrity-verification)
- [stats](#stats--dataset-statistics)
- [benchmark](#benchmark--performance-analysis)
- [stress-test](#stress-test--synthetic-load-testing)
- [Environment Variables](#environment-variables)

---

## `encode` — Convert JSON to MTF

Encodes JSON data into binary MTF format. The encoder auto-detects the input structure and selects the appropriate format:

- **JSON array of objects** → **MTS1 stream format** (schema table + delta encoding)
- **Single JSON object** → **Legacy MTF packet format**

### Syntax

```bash
mwire encode -i <input.json> -o <output.mtf> [--compress]
```

### Options

| Flag         | Short | Required | Description                       |
| ------------ | ----- | -------- | --------------------------------- |
| `--input`    | `-i`  | Yes      | Input JSON file path              |
| `--output`   | `-o`  | Yes      | Output MTF file path              |
| `--compress` | —     | No       | Enable LZ4 whole-body compression |

### How MTS1 Stream Encoding Works

When the input JSON is an array of objects (e.g., `[{...}, {...}, ...]`), the encoder uses the MTS1 stream format. This involves several stages:

#### 1. Schema Extraction

The encoder scans all records and collects every unique field name. These are sorted alphabetically and written once to a **schema table** at the start of the stream. Each field receives a 2-byte (u16) index that replaces the full field name in all subsequent frames, eliminating redundant string storage.

#### 2. Snapshot Frames

Every 10th record (snapshot interval = 10) is encoded as a **snapshot frame** (`0x01`). A snapshot contains all fields for the record — it represents a complete, self-contained state. The first record is always a snapshot.

#### 3. Delta Frames

Records between snapshots are encoded as **delta frames** (`0x02`). A delta only contains fields whose values changed from the previous record. If a record is identical to the previous one, the delta frame carries zero fields.

This is particularly effective for datasets where many fields remain constant between consecutive records (common in telemetry, sensor data, and time-series logs).

#### 4. Compression

When `--compress` is specified, all frames are concatenated into a contiguous byte buffer, and the entire buffer is compressed as a single LZ4 block. This "whole-body" compression allows LZ4 to find patterns across frames, yielding significantly better ratios than per-frame compression.

#### 5. Checksum

A CRC32 checksum is computed over the entire stream body and appended as a 4-byte footer.

### Examples

```bash
# Encode a 25,000-record dataset
mwire encode -i telemetry.json -o telemetry.mtf
# Output:
#   ✓ Encoded 25000 records to telemetry.mtf
#   Format: MTS1 stream (schema table + delta encoding)
#   Compression: None
#   Snapshot interval: 10

# With LZ4 compression (typically 60-87% smaller than JSON)
mwire encode -i telemetry.json -o telemetry.mtf --compress
# Output:
#   ✓ Encoded 25000 records to telemetry.mtf
#   Format: MTS1 stream (schema table + delta encoding)
#   Compression: LZ4 (whole-body)

# Single object → legacy MTF packet
mwire encode -i single_reading.json -o reading.mtf
# Output:
#   ✓ Encoded 142 bytes to reading.mtf
```

### Size Impact

| Input                         | MTS1 (uncompressed)    | MTS1 + LZ4             |
| ----------------------------- | ---------------------- | ---------------------- |
| 10.0 MB JSON (25,957 records) | 4.2 MB (57.8% smaller) | 1.3 MB (87.3% smaller) |

---

## `decode` — Convert MTF to JSON

Decodes binary MTF files back to JSON. Auto-detects the format (MTS1 stream vs legacy packet) by checking the first 4 bytes for the "MTS1" magic.

### Syntax

```bash
mwire decode -i <input.mtf> -o <output.json> [--pretty]
```

### Options

| Flag       | Short | Required | Description                               |
| ---------- | ----- | -------- | ----------------------------------------- |
| `--input`  | `-i`  | Yes      | Input MTF file path                       |
| `--output` | `-o`  | Yes      | Output JSON file path                     |
| `--pretty` | —     | No       | Pretty-print JSON output with indentation |

### How MTS1 Stream Decoding Works

1. **Header Parsing**: Reads magic bytes, version, flags, record count, and snapshot interval
2. **Schema Table**: Reads the field name table to build index → name mapping
3. **Decompression**: If the LZ4 flag is set, decompresses the frame body
4. **Frame Iteration**: Processes each frame sequentially:
   - **Snapshot frames**: Set the current state to the frame's fields
   - **Delta frames**: Apply only the changed fields to the current state
5. **Record Emission**: After processing each frame, the current state (all fields) is emitted as a complete JSON object
6. **Checksum Verification**: Validates the CRC32 footer

### Output Format

- **MTS1 streams** → JSON array of objects. Every object contains all fields, even if the source frame was a delta. The decoder maintains running state and applies deltas to produce fully reconstructed records.
- **Legacy packets** → Single JSON object.

### Examples

```bash
# Decode MTS1 stream to pretty JSON
mwire decode -i dataset.mtf -o dataset.json --pretty
# Output: ✓ Decoded MTS1 stream (25957 records) to dataset.json

# Decode compressed stream (LZ4 decompression is automatic)
mwire decode -i dataset_lz4.mtf -o output.json --pretty

# Decode legacy single packet
mwire decode -i reading.mtf -o reading.json --pretty

# Compact JSON (no --pretty)
mwire decode -i dataset.mtf -o dataset.json
```

### Key Behavior

- **Sorted keys**: All JSON objects have their keys sorted alphabetically (matches the schema table order)
- **Full reconstruction**: Delta frames are internally accumulated — the output always has complete records
- **Auto-detection**: No flags needed to distinguish MTS1 from legacy; it checks the magic bytes automatically
- **Decompression**: LZ4 decompression happens automatically when the compression flag is set in the stream header

---

## `inspect` — View MTF File Internals

Provides full transparency into the internal binary structure of any MTF file. For MTS1 streams, shows the stream header, schema table, individual frame types (snapshot vs delta), per-record field data, and aggregate statistics.

This command is essential for debugging, data auditing, and understanding exactly what is stored in a binary MTF file without performing a full decode.

### Syntax

```bash
mwire inspect <FILE> [OPTIONS]
```

### Options

| Flag          | Default  | Description                                                               |
| ------------- | -------- | ------------------------------------------------------------------------- |
| `<FILE>`      | Required | Path to the MTF file to inspect                                           |
| `--verbose`   | `false`  | Show full reconstructed records instead of only changed fields for deltas |
| `--first <N>` | `1`      | First record number to display (1-indexed)                                |
| `--last <N>`  | `3`      | Last record number to display                                             |
| `--show-all`  | `false`  | Show all records (overrides `--first` and `--last`)                       |

### MTS1 Stream Output Sections

The inspect command outputs five sections for MTS1 stream files:

#### 1. Stream Header

```
📋 Stream Header:
  Magic:     MTS1
  Version:   1
  Compressed: LZ4 (whole-body)
  Records:   25957
  Snapshot Interval: every 10 records
```

Shows the format magic, version, whether LZ4 compression is enabled, total record count, and snapshot interval.

#### 2. Schema Table

```
📜 Schema Table (21 fields):
  [  0] cpu_frequency
  [  1] cpu_temperature
  [  2] device_id
  [  3] disk_read_rate
  ...
  [ 20] uptime_seconds
```

Lists all field names in sorted order with their u16 indices. These indices appear in every frame — this is how the format avoids repeating field names.

#### 3. Record Frames

Each record is displayed with its frame type, field count, and size:

**Snapshot frame (all fields present):**

```
📸 Record #1 [SNAPSHOT] — 21 encoded fields, 194 bytes
  ── Fields ──
    cpu_frequency        : 2500
    cpu_temperature      : 45.123456
    device_id            : "magenta-device-001"
    disk_read_rate       : 120.5
    ...
```

**Delta frame (only changed fields):**

```
📝 Record #2 [DELTA] — 11 encoded fields, 88 bytes
  ── Changed Fields ──
    cpu_frequency        : 2499
    cpu_temperature      : 45.992085
    disk_read_rate       : 119.8
    memory_used_mb       : 4097
    ...
```

Delta frames show only the fields that differ from the previous record, annotated as "Changed Fields". This makes it easy to see exactly what changed between consecutive records.

**With `--verbose`:**

```
📝 Record #2 [DELTA] — 11 encoded fields, 88 bytes
  ── Full Reconstructed Record ──
    cpu_frequency        : 2499          ← changed
    cpu_temperature      : 45.992085     ← changed
    device_id            : "magenta-device-001"
    disk_read_rate       : 119.8         ← changed
    ...
    uptime_seconds       : 1001
```

In verbose mode, delta frames show the full reconstructed state (all fields with their current values after applying the delta).

#### 4. Stream Summary

```
📊 Stream Summary:
  Total records: 25957
  Snapshots: 2596 (10.0%)
  Deltas: 23361 (90.0%)
  Average frame size: 89.4 bytes
```

### Examples

```bash
# Default: first 3 records
mwire inspect dataset.mtf

# View records 100–110 with full state reconstruction
mwire inspect dataset.mtf --first 100 --last 110 --verbose

# View only the first record (schema table + one snapshot)
mwire inspect dataset.mtf --first 1 --last 1

# All records (for smaller files or piping to tools)
mwire inspect dataset.mtf --show-all

# All records with full reconstruction (verbose)
mwire inspect dataset.mtf --show-all --verbose
```

### Legacy Format Inspection

For legacy MTF files (single packets or framed streams), inspect shows the packet header fields (version, flags, timestamp, sequence, device ID), UUID, and decoded payload fields.

### Practical Uses

- **Data Auditing**: Verify specific record values without full decode
- **Compression Analysis**: See snapshot vs delta distribution and frame sizes
- **Schema Discovery**: View the schema table to understand what fields exist
- **Debugging**: Pinpoint which records have unexpected values
- **Format Learning**: Understand how MTS1 structures data internally

---

## `verify` — Round-Trip Integrity Verification

Performs end-to-end round-trip verification to confirm that encoding and decoding produce identical data — field by field, record by record. This is the primary tool for ensuring zero-loss data integrity.

### Syntax

```bash
mwire verify <FILE> [--strict] [--source <FILE>]
```

### Options

| Flag              | Description                                                                   |
| ----------------- | ----------------------------------------------------------------------------- |
| `<FILE>`          | Path to a JSON or MTF file to verify                                          |
| `--strict`        | Perform deep structural comparison (compares serialized JSON representations) |
| `--source <FILE>` | Original JSON file to reconcile against (for MTF input)                       |

### Verification Flows

The verify command adapts its strategy based on the input:

#### Flow 1: JSON Array Input

```
JSON Array
  → encode_stream() → MTS1 binary
  → decode_stream() → Reconstructed records
  → Compare each record against original
```

1. Reads the JSON array
2. Encodes it to an MTS1 stream via the stream encoder
3. Decodes the stream back to records
4. Compares every record field by field against the original JSON
5. Reports total records verified and any mismatches
6. Shows size analysis (JSON bytes vs MTS1 bytes, percentage reduction)

**Example output:**

```
Verifying dataset.json ...
Input: JSON array (25957 records)
Encode: JSON → MTS1 stream (4440224 bytes)
Decode: MTS1 → 25957 records
✓ Record count: 25957
✓ All 25957 records round-trip perfectly
✅ VERIFICATION PASSED

Size Analysis:
  Canonical JSON size: 10511483 bytes
  MTS1 stream size:    4440224 bytes
  Size reduction:      57.8%
```

#### Flow 2: MTF Input (MTS1 Stream)

```
MTS1 binary
  → decode_stream() → Records (A)
  → encode_stream() → MTS1 binary (2)
  → decode_stream() → Records (B)
  → Compare A vs B record-by-record
```

1. Decodes the MTS1 stream to records (set A)
2. Re-encodes those records to a new MTS1 stream
3. Decodes the re-encoded stream to records (set B)
4. Compares sets A and B field by field
5. If `--source` is provided, also reconciles against the original JSON source

**Example output:**

```
Verifying dataset.mtf ...
Input: MTS1 stream (25957 records)
Decode: MTS1 → 25957 records
Re-encode: 25957 records → MTS1 stream
Re-decode: MTS1 → 25957 records
✓ Record count: 25957
✓ All 25957 records round-trip perfectly
✅ VERIFICATION PASSED
```

#### Flow 3: MTF Input with `--source`

When `--source` is provided, the verifier adds a reconciliation step that compares the decoded records directly against the original JSON file:

```bash
mwire verify dataset.mtf --strict --source original.json
```

```
Verifying dataset.mtf ...
Input: MTS1 stream (25957 records)
Decode: MTS1 → 25957 records
Re-encode → Re-decode: ✓ 25957 records match
Reconciling against source: original.json
✓ Source has 25957 records
✓ All records match source
✅ VERIFICATION PASSED
```

### Strict Mode

The `--strict` flag enables deep structural comparison: both the original and decoded values are serialized to canonical JSON strings and compared byte-for-byte. This catches subtle differences in:

- Floating-point precision
- Object key ordering
- Null vs missing fields
- Nested structure differences

Without `--strict`, comparison uses semantic equality (values compared logically).

### Examples

```bash
# Basic round-trip verification
mwire verify dataset.mtf

# Verify compressed stream (LZ4 decompression is automatic)
mwire verify dataset_lz4.mtf

# Strict verification against source JSON
mwire verify dataset.mtf --strict --source original.json

# Verify JSON array (encode → decode → compare)
mwire verify dataset.json

# CI/CD usage
mwire verify data.mtf && echo "OK" || exit 1
```

### Exit Codes

| Code | Meaning                                   |
| ---- | ----------------------------------------- |
| `0`  | Verification passed — all records match   |
| `1`  | Verification failed — mismatches detected |
| `1`  | Error — file not found, parse error, etc. |

---

## `stats` — Dataset Statistics

Analyze an MTF file and display dataset statistics including field distributions, value types, and size breakdowns.

### Syntax

```bash
mwire stats <FILE> [--json]
```

### Options

| Flag     | Description                     |
| -------- | ------------------------------- |
| `<FILE>` | MTF file to analyze             |
| `--json` | Output as machine-readable JSON |

### Examples

```bash
mwire stats dataset.mtf
mwire stats dataset.mtf --json
```

---

## `benchmark` — Performance Analysis

Measure encoding and decoding throughput.

### Syntax

```bash
mwire benchmark <FILE> [OPTIONS]
```

### Options

| Flag           | Short | Default  | Description                   |
| -------------- | ----- | -------- | ----------------------------- |
| `<FILE>`       | —     | Required | JSON or MTF file to benchmark |
| `--iterations` | `-n`  | `1000`   | Number of iterations          |
| `--compress`   | —     | `false`  | Enable LZ4 compression        |
| `--json`       | —     | `false`  | Output as JSON                |

### Examples

```bash
mwire benchmark data.json -n 5000
mwire benchmark data.json --compress --json > results.json
```

---

## `stress-test` — Synthetic Load Testing

Generate synthetic data and test encoding/decoding under load.

### Syntax

```bash
mwire stress-test [OPTIONS]
```

### Options

| Flag         | Short | Default | Description            |
| ------------ | ----- | ------- | ---------------------- |
| `--count`    | `-c`  | `10000` | Number of iterations   |
| `--delta`    | —     | `false` | Enable delta encoding  |
| `--compress` | —     | `false` | Enable LZ4 compression |

### Examples

```bash
mwire stress-test --count 100000 --compress
```

---

## Environment Variables

| Variable    | Description                                              |
| ----------- | -------------------------------------------------------- |
| `MWIRE_LOG` | Set log level: `error`, `warn`, `info`, `debug`, `trace` |
| `RUST_LOG`  | Alternative log level control                            |

---

## Best Practices

1. **Always verify critical data**: Run `mwire verify --strict --source` before archiving or transmitting
2. **Use compression for storage/transmission**: `--compress` adds minimal encode time but saves 50–87%
3. **Inspect before processing**: Use `mwire inspect --first 1 --last 1` to validate structure
4. **Use `--pretty` for human-readable output**: Adds whitespace and indentation to decoded JSON
5. **Use `--json` for pipelines**: Machine-readable output from stats and benchmark commands
