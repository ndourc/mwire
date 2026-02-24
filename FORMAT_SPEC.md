# Magenta Telemetry Format - Binary Specification v1.0

## Overview

The Magenta Telemetry Format (MTF) is a compact binary serialization format optimized for IoT telemetry data transmission in bandwidth-constrained environments. This document defines the wire format, encoding rules, and implementation requirements.

## Design Goals

1. **Minimal Size**: Reduce payload by 50-80% compared to JSON
2. **Fast Encoding/Decoding**: < 1ms for typical packets
3. **Schema Evolution**: Support adding new fields without breaking compatibility
4. **Zero-Copy**: Enable zero-copy deserialization where possible
5. **Self-Describing**: Include version and type information
6. **Integrity**: CRC32 checksum for error detection

## Packet Structure

### Overall Layout

```
┌─────────────────────────────────────────────────────────────┐
│ HEADER (Fixed 15 bytes)                                     │
├─────────────────────────────────────────────────────────────┤
│ VARIABLE DATA                                               │
├─────────────────────────────────────────────────────────────┤
│ CHECKSUM (4 bytes)                                          │
└─────────────────────────────────────────────────────────────┘
```

### Header Format (15 bytes)

All multi-byte integers are in **little-endian** byte order.

| Offset | Size | Field          | Type | Description                    |
|--------|------|----------------|------|--------------------------------|
| 0      | 1    | Version        | u8   | Format version (0x01)          |
| 1      | 1    | Flags          | u8   | Compression, delta, proxy bits |
| 2      | 8    | Timestamp      | i64  | Unix timestamp (milliseconds)  |
| 10     | 4    | Sequence       | u32  | Monotonic sequence number      |
| 14     | 1    | Device ID Len  | u8   | Length of device ID (0-255)    |

**Total: 15 bytes**

### Flags Byte (Offset 1)

```
Bit 7    6    5  │  4      │  3       │  2    1    0
┌────┬────┬────┬──┼────────┼──────────┼────┬────┬────┐
│ Compression   │  Delta  │  Proxied │ Reserved  │
│  Type (3)     │   (1)   │   (1)    │   (3)     │
└───────────────┴─────────┴──────────┴───────────┘
```

**Compression Type (bits 7-5)**:
- `000` (0): None
- `001` (1): LZ4
- `010-111` (2-7): Reserved for future use

**Delta Encoding (bit 4)**:
- `0`: Full telemetry data
- `1`: Delta-encoded (only changed fields)

**Proxied (bit 3)**:
- `0`: Direct from source device
- `1`: Forwarded by neighbor (LAN proxy)

**Reserved (bits 2-0)**: Must be set to 0

### Variable Data Section

Immediately following the header:

```
┌─────────────────────────────────────────────────────────────┐
│ Device ID (N bytes, UTF-8)                                  │
├─────────────────────────────────────────────────────────────┤
│ UUID (16 bytes, fixed)                                      │
├─────────────────────────────────────────────────────────────┤
│ Payload (M bytes)                                           │
│   ├─ Uncompressed: Field-encoded telemetry                 │
│   └─ Compressed: LZ4-compressed field data                 │
└─────────────────────────────────────────────────────────────┘
```

1. **Device ID**: Variable-length UTF-8 string (length from header byte 14)
2. **UUID**: Fixed 16-byte UUID (RFC 4122 format)
3. **Payload**: Field-encoded telemetry or compressed data

### Payload Encoding

The payload contains telemetry fields encoded in a compact binary format.

#### Field Encoding

Each field is encoded as:

```
┌────────────┬──────────────────┐
│ Field ID   │ Value            │
│ (1 byte)   │ (variable)       │
└────────────┴──────────────────┘
```

**Field ID Byte**:

```
Bit 7    6    5  │  4    3    2    1    0
┌────┬────┬────┬──┼────┬────┬────┬────┬────┐
│   Type        │      Field Number      │
│   (3 bits)    │       (5 bits)         │
└───────────────┴────────────────────────┘
```

**Type Indicators (bits 7-5)**:
- `000` (0): `u8` - 1 byte unsigned integer
- `001` (1): `u16` - 2 byte unsigned integer (LE)
- `010` (2): `u32` - 4 byte unsigned integer (LE)
- `011` (3): `u64` - 8 byte unsigned integer (LE)
- `100` (4): `f32` - 4 byte IEEE 754 float (LE)
- `101` (5): `f64` - 8 byte IEEE 754 double (LE)
- `110` (6): `bool` - 1 byte (0x00 or 0x01)
- `111` (7): Extended (see below)

**Field Number (bits 4-0)**: Field identifier (0-31)

#### Field Definitions

| Field # | Name                | Type | Description                |
|---------|---------------------|------|----------------------------|
| 0       | cpu_usage           | u8   | CPU usage (0-100%)         |
| 1       | cpu_temp            | f32  | CPU temp in Celsius        |
| 2       | cpu_freq            | u32  | CPU freq in MHz            |
| 3       | mem_total           | u64  | Total memory (bytes)       |
| 4       | mem_used            | u64  | Used memory (bytes)        |
| 5       | mem_available       | u64  | Available memory (bytes)   |
| 6       | swap_total          | u64  | Total swap (bytes)         |
| 7       | swap_used           | u64  | Used swap (bytes)          |
| 8       | disk_total          | u64  | Total disk space (bytes)   |
| 9       | disk_used           | u64  | Used disk space (bytes)    |
| 10      | disk_read_bytes     | u64  | Cumulative read (bytes)    |
| 11      | disk_write_bytes    | u64  | Cumulative write (bytes)   |
| 12      | net_rx_bytes        | u64  | Cumulative RX (bytes)      |
| 13      | net_tx_bytes        | u64  | Cumulative TX (bytes)      |
| 14      | net_rx_packets      | u64  | Cumulative RX packets      |
| 15      | net_tx_packets      | u64  | Cumulative TX packets      |
| 16      | uptime_seconds      | u64  | System uptime (seconds)    |
| 17-30   | Reserved            | -    | Future use                 |
| 31      | Extended field      | -    | See Extended Types         |

#### Extended Types (Type = 111)

When type bits are `111` and field number is 31, the next byte contains an extended type code:

```
┌────────────┬──────────────┬──────────────────┐
│ Field ID   │ Extended     │ Value            │
│ (0xFF)     │ Type (1 byte)│ (variable)       │
└────────────┴──────────────┴──────────────────┘
```

**Extended Type Codes**:
- `0x00`: Variable-length string (length-prefixed)
- `0x01`: Variable-length byte array
- `0x02`: Object (Nested structure) - Count-prefixed map of UTF-8 keys and dynamic values
- `0x03`: Array - Count-prefixed list of dynamic values
- `0x04`: Map - Key-value pairs
- `0x05`: List - Ordered sequence
- `0x06`: Null - Empty value
- `0x07`: Bool - Boolean value
- `0x08-0x0E`: Primitives (U8, U16, U32, U64, I64, F32, F64)
- `0x0F-0xFF`: Reserved

#### Optional Fields

Fields may be omitted. Decoders must handle missing fields gracefully by using default values.

### Delta Encoding

When the Delta flag (bit 4 of Flags) is set:

1. Only fields that changed since the last transmission are included
2. Unchanged fields are omitted
3. The decoder maintains state from the previous packet
4. First packet must be a full (non-delta) packet

**Delta Packet Workflow**:
```
Packet 1 (full): All fields present
Packet 2 (delta): Only cpu_usage, mem_used changed
Packet 3 (delta): Only cpu_temp changed
```

### Checksum (4 bytes)

The last 4 bytes of the packet contain a CRC32 checksum (little-endian) computed over:
- Header (15 bytes)
- Variable Data (device ID + UUID + payload)

**Algorithm**: CRC-32/ISO-HDLC (polynomial 0x04C11DB7)

Decoders **must** validate the checksum and reject packets with mismatches.

## Compression

When compression is enabled (Flags bits 7-5 = `001`):

1. The payload (field-encoded data) is compressed using **LZ4** block compression
2. The compressed data replaces the uncompressed payload
3. Device ID and UUID remain uncompressed
4. Checksum is computed over the compressed packet

**Compression Notes**:
- Use LZ4 block mode (not streaming)
- No compression level parameter; use LZ4 defaults
- Compression improves with larger payloads

## Size Analysis

### Example: Minimal Packet

```
Header:              15 bytes
Device ID ("dev01"): 5 bytes
UUID:                16 bytes
Payload:             ~25 bytes (typical 8-12 fields)
Checksum:            4 bytes
──────────────────────────────
Total:               ~65 bytes
```

**vs JSON**: ~450 bytes → **85% reduction**

### Example: Full Featured Packet (17 fields)

```
Header:              15 bytes
Device ID:           20 bytes
UUID:                16 bytes
Payload:             ~85 bytes
Checksum:            4 bytes
──────────────────────────────
Total:               ~140 bytes
```

**vs JSON**: ~1,200 bytes → **88% reduction**

### With LZ4 Compression

```
Compressed payload:  ~45 bytes (typical)
──────────────────────────────
Total:               ~100 bytes
```

**vs JSON**: ~1,200 bytes → **91% reduction**

## Implementation Requirements

### Encoders MUST:
1. Set version to 0x01
2. Use little-endian byte order
3. Compute and append CRC32 checksum
4. Respect flag bits
5. Validate field types match definitions
6. Enforce field number range (0-31)

### Decoders MUST:
1. Verify version is supported
2. Parse flags correctly
3. Validate CRC32 checksum
4. Handle missing fields (use defaults)
5. Support decompression if compression flag set
6. Maintain state for delta decoding

### Compatibility Rules:
1. New fields may be added (field numbers 17-30)
2. Field types must not change
3. Header structure must remain fixed
4. Old decoders ignore unknown fields
5. Version bump required for breaking changes

## Example Packet

**Telemetry**:
- Device ID: "magenta-001"
- Timestamp: 1735686690000
- CPU usage: 45%
- Memory used: 8GiB (8589934592 bytes)

**Binary (hex dump)**:

```
01                      # Version 1
20                      # Flags: LZ4 compression
00 B0 8C 94 93 01 00 00 # Timestamp: 1735686690000
2A 00 00 00             # Sequence: 42
0B                      # Device ID length: 11

6D 61 67 65 6E 74 61 2D # Device ID: "magenta-001"
30 30 31

A1 B2 C3 D4 E5 F6 07 18 # UUID
29 3A 4B 5C 6D 7E 8F 90

[Compressed Payload]    # LZ4-compressed field data

12 34 56 78             # CRC32 checksum
```

## Future Extensions

Potential future additions (non-breaking):
- Field numbers 17-30: Additional metrics
- Extended types: Nested telemetry, arrays
- Compression: Zstd, Brotli options
- Encryption: Optional payload encryption

## Security Considerations

1. **No built-in encryption**: Use TLS/QUIC for transport security
2. **Checksum is not cryptographic**: CRC32 detects corruption, not tampering
3. **No authentication**: Implement at transport or application layer
4. **DoS prevention**: Enforce max packet size (recommended: 64KB)

## References

- LZ4: https://github.com/lz4/lz4
- CRC-32: ISO 3309, ITU-T V.42
- UUID: RFC 4122
- IEEE 754: Floating-point standard

---

**Document Version**: 1.0  
**Last Updated**: 2026-02-25  
**Status**: Draft Specification
