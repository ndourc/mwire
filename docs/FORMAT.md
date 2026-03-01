# MWire Binary Format Specification

Technical specification for the MTS1 stream format and legacy MTF packet format.

---

## Table of Contents

1. [Overview](#overview)
2. [MTS1 Stream Format](#mts1-stream-format)
3. [Schema Table](#schema-table)
4. [Frame Format](#frame-format)
5. [Snapshot Frames](#snapshot-frames)
6. [Delta Frames](#delta-frames)
7. [Value Encoding (Extended Type IDs)](#value-encoding-extended-type-ids)
8. [Compression](#compression)
9. [Checksum](#checksum)
10. [Legacy MTF Packet Format](#legacy-mtf-packet-format)

---

## Overview

MWire uses two binary formats:

| Format          | Magic                   | Use Case               | Key Feature                   |
| --------------- | ----------------------- | ---------------------- | ----------------------------- |
| **MTS1 Stream** | `MTS1` (4 bytes)        | JSON arrays of objects | Schema table + delta encoding |
| **Legacy MTF**  | Version `0x01` (1 byte) | Single JSON objects    | Fixed telemetry header        |

The CLI auto-detects the format by checking whether the first 4 bytes are `M`, `T`, `S`, `1` (ASCII).

---

## MTS1 Stream Format

The MTS1 stream is a self-contained binary container for encoding arrays of JSON objects with schema-based field compression and delta encoding.

### Wire Layout

```
┌──────────────────────────────────────────────────────────┐
│ STREAM HEADER                                            │
│   Magic:    4 bytes  "MTS1" (0x4D 0x54 0x53 0x31)        │
│   Version:  1 byte   0x01                                │
│   Flags:    1 byte   (see below)                         │
│   Record Count: 4 bytes (u32 LE, if HAS_COUNT flag set)  │
│   Snapshot Interval: 2 bytes (u16 LE)                    │
├──────────────────────────────────────────────────────────┤
│ SCHEMA TABLE                                             │
│   Field Count: 2 bytes (u16 LE)                          │
│   For each field (sorted alphabetically):                │
│     Name Length: 2 bytes (u16 LE)                        │
│     Name: variable bytes (UTF-8 string)                  │
├──────────────────────────────────────────────────────────┤
│ FRAMES BODY (optionally LZ4 compressed)                  │
│   If compressed:                                         │
│     Uncompressed Size: 4 bytes (u32 LE)                  │
│     Compressed Data: variable bytes (LZ4 block)          │
│   If uncompressed:                                       │
│     Frame 0: [see Frame Format]                          │
│     Frame 1: [see Frame Format]                          │
│     ...                                                  │
│     Frame N-1: [see Frame Format]                        │
├──────────────────────────────────────────────────────────┤
│ CRC32 CHECKSUM: 4 bytes (u32 LE)                         │
└──────────────────────────────────────────────────────────┘
```

### Header Flags

| Bit | Name             | Description                                |
| --- | ---------------- | ------------------------------------------ |
| 0   | `LZ4_COMPRESSED` | Frames body is LZ4 compressed (whole-body) |
| 1   | `HAS_COUNT`      | Record count field is present in header    |
| 2–7 | Reserved         | Must be 0                                  |

### Total Header Size

- **Without record count**: 4 (magic) + 1 (version) + 1 (flags) + 2 (snapshot interval) = **8 bytes**
- **With record count**: 4 + 1 + 1 + 4 + 2 = **12 bytes**

---

## Schema Table

The schema table stores all unique field names found across all records. Fields are sorted alphabetically and each field is assigned a sequential u16 index starting from 0.

### Purpose

Instead of encoding the full field name string in every frame, each field reference uses a 2-byte index into this table. For a dataset with a field named `"cpu_temperature"` appearing in 25,000 records, only 2 bytes are used per reference instead of 15 bytes.

### Wire Format

```
Field Count: u16 LE (number of unique fields)
For each field:
  Name Length: u16 LE
  Name Bytes: UTF-8 string (Name Length bytes)
```

### Example

For fields `["temperature", "humidity", "device_id"]`, the schema table stores them sorted:

```
[0] device_id
[1] humidity
[2] temperature
```

---

## Frame Format

Each record in the stream is represented by exactly one frame. Frames are stored sequentially in the frames body.

### Wire Format

```
Frame Length: u32 LE (total frame size including type + field count + all fields)
Frame Type:  1 byte (0x01 = Snapshot, 0x02 = Delta)
Field Count: u16 LE (number of fields encoded in this frame)
For each field:
  Field Index: u16 LE (index into schema table)
  Extended Type ID: 1 byte (data type identifier)
  Value: variable bytes (type-dependent encoding)
```

### Frame Length

The `Frame Length` is the number of bytes from `Frame Type` through the last value byte (inclusive). It does NOT include the 4 bytes of the frame length field itself.

---

## Snapshot Frames

**Frame Type: `0x01`**

A snapshot frame contains ALL fields for the record. It represents a complete, self-contained state that does not depend on any previous frame.

### When Snapshots Are Written

- The **first record** (index 0) is always a snapshot
- Every record at index `i` where `i % snapshot_interval == 0` is a snapshot
- Default snapshot interval is **10**

### Purpose

Snapshots serve as synchronization points. If a reader needs to reconstruct the state at record N, it only needs to find the most recent snapshot at or before N and apply deltas forward. This limits the maximum "chain length" of deltas that must be applied.

### Example Snapshot Frame

For a record with 3 fields:

```
Frame Length: 45 bytes
Frame Type: 0x01 (Snapshot)
Field Count: 3

  Field Index: 0 (device_id)
  Type ID: 0x04 (String)
  String Length: 10 (u32 LE)
  String Bytes: "sensor-001"

  Field Index: 1 (humidity)
  Type ID: 0x03 (Float64)
  Value: 45.2 (8 bytes, f64 LE)

  Field Index: 2 (temperature)
  Type ID: 0x03 (Float64)
  Value: 22.5 (8 bytes, f64 LE)
```

---

## Delta Frames

**Frame Type: `0x02`**

A delta frame contains ONLY the fields that changed from the previous record. Unchanged fields are omitted entirely—they are inherited from the running state.

### How Deltas Are Computed

For each field in the current record:

1. If the field did not exist in the previous record → include it
2. If the field exists but has a different value → include it
3. If the field has the same value → omit it (zero cost)

### Delta Configuration

| Parameter         | Default | Description                                       |
| ----------------- | ------- | ------------------------------------------------- |
| Snapshot Interval | 10      | Full snapshot every N records                     |
| Max Chain Length  | 20      | Maximum consecutive deltas before forced snapshot |

### Example Delta Frame

If only `temperature` changed from the previous record:

```
Frame Length: 12 bytes
Frame Type: 0x02 (Delta)
Field Count: 1

  Field Index: 2 (temperature)
  Type ID: 0x03 (Float64)
  Value: 22.6 (8 bytes, f64 LE)
```

Compare: a snapshot of the same record would be ~45 bytes (all 3 fields). The delta is 12 bytes — a 73% reduction for this frame.

### Empty Deltas

If no fields changed between records, the delta frame has `Field Count: 0` and a frame length of just 3 bytes (type + field count). The record inherits the entire state from the previous record.

---

## Value Encoding (Extended Type IDs)

Each value is prefixed with a 1-byte type identifier:

| Type ID | Type          | Encoding                                        |
| ------- | ------------- | ----------------------------------------------- |
| `0x01`  | Null          | No value bytes                                  |
| `0x02`  | Boolean       | 1 byte: `0x00` = false, `0x01` = true           |
| `0x03`  | Float64       | 8 bytes: f64 little-endian                      |
| `0x04`  | String        | 4 bytes length (u32 LE) + UTF-8 bytes           |
| `0x05`  | Integer (i64) | 8 bytes: i64 little-endian                      |
| `0x06`  | Array         | 4 bytes length (u32 LE) + JSON string of array  |
| `0x07`  | Object        | 4 bytes length (u32 LE) + JSON string of object |

### Notes

- **Integers vs Floats**: JSON numbers without a decimal point are encoded as i64 (type `0x05`). Numbers with decimals are f64 (type `0x03`).
- **Nested structures**: Arrays and objects are serialized as JSON strings. This ensures perfect round-trip fidelity for arbitrary nested data.
- **Null handling**: Null values consume only 1 byte (the type ID).

---

## Compression

### Whole-Body LZ4

When compression is enabled (flag bit 0 set), the frames body is compressed as follows:

1. All frames are serialized sequentially into a contiguous byte buffer
2. The uncompressed size is written as a u32 LE prefix
3. The entire buffer is compressed as a single LZ4 block
4. The compressed bytes replace the uncompressed frames body

### Why Whole-Body?

Compressing all frames together (rather than per-frame) allows LZ4 to find patterns that span multiple frames. Since consecutive records often share similar field structures and values, cross-frame compression achieves significantly better ratios.

**Compression Comparison (25,957-record dataset):**

| Strategy       | Compressed Size | Ratio |
| -------------- | --------------- | ----- |
| Per-frame LZ4  | ~4.2 MB         | 60%   |
| Whole-body LZ4 | 1.3 MB          | 87.3% |

### Decompression

During decode, if the LZ4 flag is set:

1. Read the uncompressed size (u32 LE)
2. Read remaining bytes (before CRC32) as compressed data
3. Decompress to the expected uncompressed size
4. Parse frames from the decompressed buffer

---

## Checksum

### CRC32

The last 4 bytes of both MTS1 streams and legacy MTF packets are a CRC32 checksum (u32 LE, IEEE polynomial).

**For MTS1 streams**, the CRC32 covers all bytes from the magic to the end of the frames body (compressed or uncompressed), exclusive of the CRC32 field itself.

---

## Legacy MTF Packet Format

Used for encoding single JSON objects.

### Wire Layout

```
┌─────────────────────────────────────────────┐
│ HEADER (15 bytes)                           │
│   Version:  1 byte (0x01)                   │
│   Flags:    1 byte                          │
│     Bit 0: Compressed                       │
│     Bit 1: Delta encoded                    │
│   Reserved: 1 byte                          │
│   Timestamp: 8 bytes (i64 LE, millis)       │
│   Sequence:  4 bytes (u32 LE)               │
├─────────────────────────────────────────────┤
│ DEVICE ID                                   │
│   Length:  1 byte (u8)                       │
│   ID:     variable bytes (UTF-8 string)     │
├─────────────────────────────────────────────┤
│ UUID: 16 bytes (binary)                     │
├─────────────────────────────────────────────┤
│ FIELD-ENCODED PAYLOAD                       │
│   Field Count: 2 bytes (u16 LE)             │
│   For each field:                           │
│     Name Length: 2 bytes (u16 LE)           │
│     Name: UTF-8 bytes                       │
│     Type ID: 1 byte                         │
│     Value: variable bytes                   │
├─────────────────────────────────────────────┤
│ DYNAMIC PAYLOAD (optional)                  │
│   Length: 4 bytes (u32 LE)                   │
│   Data: JSON string bytes                   │
├─────────────────────────────────────────────┤
│ CRC32 CHECKSUM: 4 bytes (u32 LE)            │
└─────────────────────────────────────────────┘
```

### Key Differences from MTS1

| Feature              | MTS1 Stream | Legacy MTF         |
| -------------------- | ----------- | ------------------ |
| Multi-record         | Yes (array) | No (single object) |
| Schema table         | Yes         | No (names inline)  |
| Delta encoding       | Yes         | No                 |
| Device ID / UUID     | No          | Yes (in header)    |
| Timestamp / Sequence | No          | Yes (in header)    |

---

## Format Detection

The CLI auto-detects the format by reading the first 4 bytes:

```
Bytes 0-3 == "MTS1" → MTS1 stream format
Bytes 0   == 0x01   → Legacy MTF packet
```

All commands (`decode`, `inspect`, `verify`) perform this check automatically. No user flags are required.

---

## Compliance

### Encoder Requirements

1. First record in MTS1 stream MUST be a snapshot frame
2. Schema table fields MUST be sorted alphabetically
3. CRC32 MUST cover all bytes before the checksum
4. Record count in header MUST match actual frame count

### Decoder Requirements

1. MUST validate CRC32 checksum
2. MUST handle both compressed and uncompressed streams
3. MUST reconstruct full records from delta frames
4. MUST maintain running state across frames for delta application
