# MTF Format Specification v1.0

**MTS-1: Magenta Telemetry Specification Version 1.0**

---

## Abstract

MTF (Magenta Telemetry Format) is a compact, efficient binary serialization format designed for time-series telemetry data. This specification defines the MTS-1 binary wire format, encoding rules, and implementation requirements.

---

## Table of Contents

1. [Design Goals](#design-goals)
2. [Binary Format](#binary-format)
3. [Field Encoding](#field-encoding)
4. [Compression](#compression)
5. [Checksums](#checksums)
6. [Framed Streams](#framed-streams)
7. [Implementation Notes](#implementation-notes)

---

## Design Goals

### Primary Objectives

1. **Compact**: Minimize wire size for network transmission and storage
2. **Fast**: Efficient encode/decode performance
3. **Reliable**: Built-in integrity verification
4. **Extensible**: Support future enhancements
5. **Simple**: Easy to implement and debug

### Non-Goals

- Cross-language schema definition (use JSON for that)
- RPC framework (use gRPC/Thrift for that)
- Complex nested structures (optimized for flat telemetry)

---

## Binary Format

### Packet Structure

Every MTF packet consists of three sections:

```
┌─────────────────────────────────┐
│ HEADER (15 bytes, fixed)        │
├─────────────────────────────────┤
│ VARIABLE DATA (N bytes)         │
├─────────────────────────────────┤
│ CHECKSUM (4 bytes, fixed)       │
└─────────────────────────────────┘
```

**Total Size:** 19 + N bytes (minimum 19 bytes for empty payload)

---

## Header Format (15 bytes)

All multi-byte integers are in **little-endian** byte order.

| Offset | Size | Type | Field | Description |
|--------|------|------|-------|-------------|
| 0 | 1 | u8 | Version | Format version (0x01 for MTS-1) |
| 1 | 1 | u8 | Flags | Compression, delta, proxied flags |
| 2 | 8 | i64 | Timestamp | Unix time in milliseconds (little-endian) |
| 10 | 4 | u32 | Sequence | Packet sequence number (little-endian) |
| 14 | 1 | u8 | Device ID Length | Length of device ID string (0-255) |

**Total: 15 bytes**

#### Version Byte (Offset 0)

- **Value:** `0x01` for MTS-1
- **Purpose:** Format version identification
- **Future:** `0x02` for MTS-2, etc.

#### Flags Byte (Offset 1)

```
Bit:  7   6   5   4   3   2   1   0
     ┌───┬───┬───┬───┬───┬───┬───┬───┐
     │ C │ C │ C │ D │ P │ 0 │ 0 │ 0 │
     └───┴───┴───┴───┴───┴───┴───┴───┘
      └─────┘   │   │   └─────────┘
    Compression │   │     Reserved
          Delta │   │      (Must be 0)
                │   Proxied
```

**Compression (bits 7-5):**
- `000` (0) = None
- `001` (1) = LZ4
- `010-111` = Reserved for future use

**Delta (bit 4):**
- `0` = Full data
- `1` = Delta encoded (difference from previous)

**Proxied (bit 3):**
- `0` = Direct from device
- `1` = Forwarded through proxy

**Reserved (bits 2-0):**
- Must be `0` in MTS-1

#### Timestamp (Offset 2-9)

- **Type:** Signed 64-bit integer (i64)
- **Encoding:** Little-endian
- **Unit:** Milliseconds since Unix epoch (1970-01-01 00:00:00 UTC)
- **Range:** -292,277,026,596 to +292,277,026,596 (approx. ±292 billion years)

**Example:**
```
Timestamp: 1735686690000
Hex: 00 40 E2 01 94 01 00 00
```

#### Sequence Number (Offset 10-13)

- **Type:** Unsigned 32-bit integer (u32)
- **Encoding:** Little-endian  
- **Range:** 0 to 4,294,967,295
- **Purpose:** Detect packet loss, ordering

**Rollover behavior:** Wraps to 0 after reaching maximum value.

#### Device ID Length (Offset 14)

- **Type:** Unsigned 8-bit integer (u8)
- **Range:** 0 to 255
- **Purpose:** Indicates length of following device ID string

---

### Variable Data Section

Immediately follows the header. Contains:

1. **Device ID** (variable length)
2. **UUID** (16 bytes)
3. **Payload** (variable length, field-encoded)

#### Device ID

- **Encoding:** UTF-8 string
- **Length:** Specified in header byte 14
- **Max Length:** 255 bytes
- **Validation:** Must be valid UTF-8

**Example:**
```
Device ID: "sensor-001" (10 bytes)
Hex: 73 65 6E 73 6F 72 2D 30 30 31
```

#### UUID

- **Size:** 16 bytes (fixed)
- **Encoding:** Binary (not hex string)
- **Format:** Standard UUID structure
- **Byte Order:** Big-endian (network order)

**Example:**
```
UUID: a1b2c3d4-e5f6-0718-293a-4b5c6d7e8f90
Hex: A1 B2 C3 D4 E5 F6 07 18 29 3A 4B 5C 6D 7E 8F 90
```

#### Payload (Field-Encoded Data)

Variable-length section containing telemetry fields.

See [Field Encoding](#field-encoding) section below.

---

### Checksum Section (4 bytes)

- **Algorithm:** CRC32
- **Encoding:** Little-endian u32
- **Coverage:** Entire packet from offset 0 to end of payload
- **Exclusion:** The checksum itself is NOT included in calculation

**Calculation:**
```
data = packet[0..packet.len() - 4]  // All except checksum
checksum = CRC32(data)
packet[packet.len() - 4..] = checksum.to_le_bytes()
```

**Verification:**
```
expected = u32::from_le_bytes(packet[packet.len() - 4..])
actual = CRC32(packet[0..packet.len() - 4])
valid = (expected == actual)
```

---

## Field Encoding

### Field Byte Format

Each field in the payload consists of:
1. **Field Byte** (1 byte) - Encodes type and field number
2. **Value** (N bytes) - Actual data value

**Field Byte Structure:**
```
Bit:  7   6   5   4   3   2   1   0
     ┌───┬───┬───┬───┬───┬───┬───┬───┐
     │ T │ T │ T │ F │ F │ F │ F │ F │
     └───┴───┴───┴───┴───┴───┴───┴───┘
      └─────┘   └─────────────────┘
        Type       Field Number
```

**Type ID (bits 7-5):**
- `000` (0) = u8 (1 byte value)
- `001` (1) = u16 (2 bytes) - Reserved
- `010` (2) = u32 (4 bytes)
- `011` (3) = u64 (8 bytes)
- `100` (4) = f32 (4 bytes)
- `101` (5) = f64 (8 bytes) - Reserved
- `110` (6) = bool (1 byte) - Reserved
- `111` (7) = Extended (future use)

**Field Number (bits 4-0):**
- Range: 0-31
- Identifies which telemetry field

### Field Definitions

| Field # | Name | Type | Unit |
|---------|------|------|------|
| 0 | CPU Usage | u8 | Percent (0-100) |
| 1 | CPU Temperature | f32 | Celsius |
| 2 | CPU Frequency | u32 | MHz |
| 3 | Memory Total | u64 | Bytes |
| 4 | Memory Used | u64 | Bytes |
| 5 | Memory Available | u64 | Bytes |
| 6 | Swap Total | u64 | Bytes |
| 7 | Swap Used | u64 | Bytes |
| 8 | Disk Total | u64 | Bytes |
| 9 | Disk Used | u64 | Bytes |
| 10 | Disk Read Bytes | u64 | Bytes (cumulative) |
| 11 | Disk Write Bytes | u64 | Bytes (cumulative) |
| 12 | Network RX Bytes | u64 | Bytes (cumulative) |
| 13 | Network TX Bytes | u64 | Bytes (cumulative) |
| 14 | Network RX Packets | u64 | Count (cumulative) |
| 15 | Network TX Packets | u64 | Count (cumulative) |
| 16 | Uptime | u64 | Seconds |
| 17-31 | Reserved | - | Future use |

### Encoding Examples

**CPU Usage (45%):**
```
Field Byte: 0b00000000 (Type 0, Field 0)
Value: 0x2D (45)
Total: 2 bytes
Hex: 00 2D
```

**CPU Temperature (65.5°C):**
```
Field Byte: 0b10000001 (Type 4, Field 1)
Value: 0x42833333 (65.5 as f32)
Total: 5 bytes
Hex: 81 33 33 83 42
```

**Memory Used (8,589,934,592 bytes = 8GB):**
```
Field Byte: 0b01100100 (Type 3, Field 4)
Value: 0x0000000200000000 (8GB as u64)
Total: 9 bytes
Hex: 64 00 00 00 00 02 00 00 00
```

### Sparse Encoding

**Key Feature:** Only present fields are encoded.

Missing/null fields are **not** encoded at all, saving space.

**Example:**
```json
{
  "cpu_usage_percent": 45,
  "memory_used": 8589934592
}
```

**Payload (11 bytes):**
```
00 2D                    // CPU Usage: 45
64 00 00 00 00 02 00 00 00  // Memory Used: 8GB
```

---

## Compression

### LZ4 Compression

**When enabled:**
- Compression flag set in header (bits 7-5 = 001)
- **Only payload is compressed** (not header or checksum)
- Device ID and UUID remain uncompressed

**Structure with compression:**
```
┌─────────────────────────────────┐
│ HEADER (15 bytes, uncompressed) │
├─────────────────────────────────┤
│ Device ID (uncompressed)        │
│ UUID (16 bytes, uncompressed)   │
│ COMPRESSED PAYLOAD              │
├─────────────────────────────────┤
│ CHECKSUM (4 bytes)              │
└─────────────────────────────────┘
```

**Compression Process:**
1. Encode fields normally
2. Compress payload with LZ4 block compression
3. Replace uncompressed payload with compressed
4. Set compression flag in header
5. Compute checksum over entire packet

**Decompression:**
1. Read and validate header
2. Extract compressed payload
3. Decompress with LZ4
4. Decode fields from decompressed payload

**Benefits:**
- Typical 30-50% additional size reduction
- Very fast decompression (~500 MB/s)
- No schema required

---

## Checksums

### CRC32 Algorithm

**Implementation:** `CRC-32` (IEEE 802.3)

**Polynomial:** `0xEDB88320` (reversed)

**Properties:**
- Detects all single-bit errors
- Detects all double-bit errors
- Detects any odd number of errors
- Detects all burst errors up to 32 bits
- 99.9999% detection for longer bursts

**Library:** `crc32fast` (hardware-accelerated when available)

**Placement:** Last 4 bytes of packet

**Validation:**
```rust
let expected = u32::from_le_bytes(packet[len-4..len]);
let actual = crc32fast::hash(&packet[0..len-4]);
if expected != actual {
    return Err("Checksum mismatch");
}
```

---

## Framed Streams

For multiple packets in a single file/stream:

**Frame Format:**
```
┌──────────────────┐
│ Length (2 bytes) │  ← Frame header
├──────────────────┤
│ MTF Packet       │  ← Complete packet with checksum
└──────────────────┘
```

**Length Prefix:**
- Type: u16 (little-endian)
- Value: Size of following MTF packet in bytes
- Max packet size: 65,535 bytes

**Example Stream:**
```
[Length: 137][Packet 1: 137 bytes]
[Length: 141][Packet 2: 141 bytes]
[Length: 139][Packet 3: 139 bytes]
...
```

**Reading:**
```rust
loop {
    // Read length
    let len = read_u16_le()?;
    
    // Read packet
    let packet = read_bytes(len)?;
    
    // Decode
    let telemetry = decode(&packet)?;
}
```

---

## Implementation Notes

### Endianness

**Little-endian** is used throughout for:
- Multi-byte integers (u16, u32, u64, i64)
- Floating-point (f32, f64)
- Length prefixes
- Checksums

**Exception:** UUIDs use network byte order (big-endian) as per RFC 4122.

### Alignment

No alignment requirements. Packets can be byte-aligned.

### Version Negotiation

Decoders MUST:
1. Check version byte (offset 0)
2. Reject unsupported versions with clear error
3. Suggested error: `"Unsupported version: 0xXX"`

Encoders MUST:
1. Always emit version `0x01` for MTS-1
2. Document any non-standard extensions

### Error Handling

Implementations SHOULD provide clear errors for:
- Checksum mismatches
- Invalid version
- Truncated packets
- Invalid UTF-8 in device ID
- Unknown compression types
- Out-of-range field values

### Performance Considerations

**Optimization opportunities:**
1. Reuse buffers for encode/decode
2. Use SIMD for checksum (crc32fast does this)
3. Batch processing for streams
4. Memory-map large files

**Typical performance:**
- Encode: 50,000-100,000 records/sec
- Decode: 100,000-150,000 records/sec
- Throughput depends on field count and types

---

## Extensions (Non-Normative)

### Delta Encoding

When delta flag is set:
- Numeric fields contain difference from previous value
- First packet in stream must be full (not delta)
- Decoder maintains previous state

**Example:**
```
Packet 1 (full): memory_used = 8GB
Packet 2 (delta): memory_used = +100MB (decode as 8.1GB)
Packet 3 (delta): memory_used = -50MB (decode as 8.05GB)
```

### Proxied Flag

Indicates packet was forwarded through intermediary.

Use cases:
- Edge gateway forwarding sensor data
- Cloud ingestion proxy
- Protocol translation

---

## Compliance

### Minimal Compliance

Implementations MUST support:
- MTS-1 version (0x01)
- No compression
- All defined field types
- CRC32 checksum validation

Implementations MAY support:
- LZ4 compression
- Delta encoding
- Proxied flag
- Reserved fields

### Full Compliance

Full MTS-1 compliance requires:
- ✅ Read and write version 0x01
- ✅ Support compression flag (None and LZ4)
- ✅ Validate checksums
- ✅ Handle all field types (u8, u32, u64, f32)
- ✅ Support variable-length device IDs (0-255 bytes)
- ✅ Preserve UUIDs correctly
- ✅ Generate proper error messages

---

## Security Considerations

1. **Checksum is NOT cryptographic** - Use HMAC for authentication
2. **No encryption** - Apply TLS or encrypt payload separately
3. **No access control** - Implement at application layer
4. **Device ID spoofing** - Verify identity separately
5. **DoS via large packets** - Enforce size limits (suggest 64KB max)

---

## References

- CRC-32: IEEE 802.3
- LZ4: https://lz4.org/
- UUID: RFC 4122
- UTF-8: RFC 3629

---

**Specification Version:** 1.0  
**Date:** 2026-02-02  
**Status:** Production

---

## Changelog

### Version 1.0 (2026-02-02)
- Initial specification
- Defined packet structure
- Field encoding rules
- Compression support
- Framed streams
