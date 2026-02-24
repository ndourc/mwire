//! Magenta Telemetry Format - Binary Decoder
//!
//! Decodes MTF binary format into TelemetryData.

use crate::types::{CompressionType, TelemetryData, TypeId, ExtendedTypeId, MtfValue};
use crate::compression;

const VERSION: u8 = 0x01;

/// Decode MTF binary format into telemetry data
pub fn decode(bytes: &[u8]) -> Result<TelemetryData, String> {
    if bytes.len() < 19 {
        return Err("Packet too small (minimum 19 bytes)".to_string());
    }

    // Verify checksum
    let data_len = bytes.len() - 4;
    let expected_checksum = u32::from_le_bytes([
        bytes[data_len],
        bytes[data_len + 1],
        bytes[data_len + 2],
        bytes[data_len + 3],
    ]);
    
    let actual_checksum = crc32fast::hash(&bytes[..data_len]);
    if expected_checksum != actual_checksum {
        return Err(format!(
            "Checksum mismatch: expected {:08x}, got {:08x}",
            expected_checksum, actual_checksum
        ));
    }

    // Parse header
    let mut offset = 0;
    let (header, device_id_len) = decode_header(bytes, &mut offset)?;

    // Parse device ID
    if offset + device_id_len > data_len {
        return Err("Invalid device ID length".to_string());
    }
    
    let device_id = String::from_utf8(bytes[offset..offset + device_id_len].to_vec())
        .map_err(|e| format!("Invalid UTF-8 in device ID: {}", e))?;
    offset += device_id_len;

    // Parse UUID
    if offset + 16 > data_len {
        return Err("Packet truncated (missing UUID)".to_string());
    }
    
    let mut uuid = [0u8; 16];
    uuid.copy_from_slice(&bytes[offset..offset + 16]);
    offset += 16;

    // Parse payload
    let payload_bytes = &bytes[offset..data_len];
    
    // Decompress if needed
    let decompressed_payload = if header.compression_type == CompressionType::Lz4 {
        compression::decompress_lz4(payload_bytes)?
    } else {
        payload_bytes.to_vec()
    };

    // Decode fields from payload
    let mut telemetry = TelemetryData::new(
        device_id,
        uuid,
        header.timestamp,
        header.sequence_number,
    );

    telemetry.compression_type = header.compression_type;
    telemetry.is_delta = header.is_delta;
    telemetry.is_proxied = header.is_proxied;

    decode_payload(&decompressed_payload, &mut telemetry)?;

    Ok(telemetry)
}

/// Header information parsed from packet
struct Header {
    timestamp: i64,
    sequence_number: u32,
    compression_type: CompressionType,
    is_delta: bool,
    is_proxied: bool,
}

/// Decode the 15-byte header
fn decode_header(bytes: &[u8], offset: &mut usize) -> Result<(Header, usize), String> {
    // Version
    let version = bytes[0];
    if version != VERSION {
        return Err(format!("Unsupported version: {}", version));
    }

    // Flags
    let flags = bytes[1];
    let compression_bits = (flags >> 5) & 0b111;
    let compression_type = CompressionType::from_bits(compression_bits)?;
    let is_delta = (flags & 0b0001_0000) != 0;
    let is_proxied = (flags & 0b0000_1000) != 0;

    // Timestamp
    let timestamp = i64::from_le_bytes([
        bytes[2], bytes[3], bytes[4], bytes[5],
        bytes[6], bytes[7], bytes[8], bytes[9],
    ]);

    // Sequence number
    let sequence_number = u32::from_le_bytes([
        bytes[10], bytes[11], bytes[12], bytes[13],
    ]);

    // Device ID length
    let device_id_len = bytes[14] as usize;

    *offset = 15;

    Ok((
        Header {
            timestamp,
            sequence_number,
            compression_type,
            is_delta,
            is_proxied,
        },
        device_id_len,
    ))
}

/// Decode payload fields into telemetry data
fn decode_payload(payload: &[u8], telemetry: &mut TelemetryData) -> Result<(), String> {
    let mut offset = 0;

    while offset < payload.len() {
        if offset + 1 > payload.len() {
            break; // End of payload
        }

        // Read field byte
        let field_byte = payload[offset];
        offset += 1;

        let (type_bits, field_num) = TypeId::decode_field_byte(field_byte);

        match type_bits {
            0 => {
                // U8
                if offset + 1 > payload.len() {
                    return Err("Truncated u8 field".to_string());
                }
                let value = payload[offset];
                offset += 1;
                set_u8_field(telemetry, field_num, value);
            }
            2 => {
                // U32
                if offset + 4 > payload.len() {
                    return Err("Truncated u32 field".to_string());
                }
                let value = u32::from_le_bytes([
                    payload[offset],
                    payload[offset + 1],
                    payload[offset + 2],
                    payload[offset + 3],
                ]);
                offset += 4;
                set_u32_field(telemetry, field_num, value);
            }
            3 => {
                // U64
                if offset + 8 > payload.len() {
                    return Err("Truncated u64 field".to_string());
                }
                let value = u64::from_le_bytes([
                    payload[offset],
                    payload[offset + 1],
                    payload[offset + 2],
                    payload[offset + 3],
                    payload[offset + 4],
                    payload[offset + 5],
                    payload[offset + 6],
                    payload[offset + 7],
                ]);
                offset += 8;
                set_u64_field(telemetry, field_num, value);
            }
            4 => {
                // F32
                if offset + 4 > payload.len() {
                    return Err("Truncated f32 field".to_string());
                }
                let value = f32::from_le_bytes([
                    payload[offset],
                    payload[offset + 1],
                    payload[offset + 2],
                    payload[offset + 3],
                ]);
                offset += 4;
                set_f32_field(telemetry, field_num, value);
            }
            7 => {
                // Extended
                let value = decode_value_recursive(payload, &mut offset)?;
                set_extended_field(telemetry, field_num, value);
            }
            _ => {
                return Err(format!("Unsupported type: {}", type_bits));
            }
        }
    }

    Ok(())
}

/// Set u8 field value
fn set_u8_field(telemetry: &mut TelemetryData, field_num: u8, value: u8) {
    match field_num {
        0 => telemetry.cpu_usage_percent = Some(value),
        _ => {} // Unknown field, ignore
    }
}

/// Set u32 field value
fn set_u32_field(telemetry: &mut TelemetryData, field_num: u8, value: u32) {
    match field_num {
        2 => telemetry.cpu_frequency = Some(value),
        _ => {} // Unknown field, ignore
    }
}

/// Set u64 field value
fn set_u64_field(telemetry: &mut TelemetryData, field_num: u8, value: u64) {
    match field_num {
        3 => telemetry.memory_total = Some(value),
        4 => telemetry.memory_used = Some(value),
        5 => telemetry.memory_available = Some(value),
        6 => telemetry.swap_total = Some(value),
        7 => telemetry.swap_used = Some(value),
        8 => telemetry.disk_total = Some(value),
        9 => telemetry.disk_used = Some(value),
        10 => telemetry.disk_read_bytes = Some(value),
        11 => telemetry.disk_write_bytes = Some(value),
        12 => telemetry.network_rx_bytes = Some(value),
        13 => telemetry.network_tx_bytes = Some(value),
        14 => telemetry.network_rx_packets = Some(value),
        15 => telemetry.network_tx_packets = Some(value),
        16 => telemetry.uptime_seconds = Some(value),
        _ => {} // Unknown field, ignore
    }
}

/// Set f32 field value
fn set_f32_field(telemetry: &mut TelemetryData, field_num: u8, value: f32) {
    match field_num {
        1 => telemetry.cpu_temperature = Some(value),
        _ => {} // Unknown field, ignore
    }
}

/// Set extended field value
fn set_extended_field(telemetry: &mut TelemetryData, field_num: u8, value: MtfValue) {
    match field_num {
        31 => {
            // Merge dynamic value into payload
            let json_val = serde_json::Value::from(value);
            if let serde_json::Value::Object(map) = json_val {
                for (k, v) in map {
                    telemetry.payload.insert(k, v);
                }
            } else {
                // If it's not an object (e.g. an array), we need a key to store it
                // since TelemetryData.payload is a Map (flattened).
                // Usually root arrays are handled by putting them under "items" or similar.
                telemetry.payload.insert("_data".to_string(), json_val);
            }
        }
        _ => {} // Unknown field, ignore
    }
}

/// Recursively decode an MtfValue
fn decode_value_recursive(payload: &[u8], offset: &mut usize) -> Result<MtfValue, String> {
    if *offset >= payload.len() {
        return Err("Truncated dynamic value head".to_string());
    }

    let type_byte = payload[*offset];
    *offset += 1;
    let type_id = ExtendedTypeId::from_u8(type_byte)?;

    match type_id {
        ExtendedTypeId::Null => Ok(MtfValue::Null),
        ExtendedTypeId::Bool => {
            if *offset + 1 > payload.len() { return Err("Truncated bool".to_string()); }
            let val = payload[*offset] != 0;
            *offset += 1;
            Ok(MtfValue::Bool(val))
        }
        ExtendedTypeId::U8 => {
            if *offset + 1 > payload.len() { return Err("Truncated u8".to_string()); }
            let val = payload[*offset];
            *offset += 1;
            Ok(MtfValue::U8(val))
        }
        ExtendedTypeId::U16 => {
            if *offset + 2 > payload.len() { return Err("Truncated u16".to_string()); }
            let val = u16::from_le_bytes([payload[*offset], payload[*offset+1]]);
            *offset += 2;
            Ok(MtfValue::U16(val))
        }
        ExtendedTypeId::U32 => {
            if *offset + 4 > payload.len() { return Err("Truncated u32".to_string()); }
            let val = u32::from_le_bytes([
                payload[*offset], payload[*offset+1], payload[*offset+2], payload[*offset+3]
            ]);
            *offset += 4;
            Ok(MtfValue::U32(val))
        }
        ExtendedTypeId::U64 => {
            if *offset + 8 > payload.len() { return Err("Truncated u64".to_string()); }
            let val = u64::from_le_bytes(payload[*offset..*offset+8].try_into().unwrap());
            *offset += 8;
            Ok(MtfValue::U64(val))
        }
        ExtendedTypeId::I64 => {
            if *offset + 8 > payload.len() { return Err("Truncated i64".to_string()); }
            let val = i64::from_le_bytes(payload[*offset..*offset+8].try_into().unwrap());
            *offset += 8;
            Ok(MtfValue::I64(val))
        }
        ExtendedTypeId::F32 => {
            if *offset + 4 > payload.len() { return Err("Truncated f32".to_string()); }
            let val = f32::from_le_bytes(payload[*offset..*offset+4].try_into().unwrap());
            *offset += 4;
            Ok(MtfValue::F32(val))
        }
        ExtendedTypeId::F64 => {
            if *offset + 8 > payload.len() { return Err("Truncated f64".to_string()); }
            let val = f64::from_le_bytes(payload[*offset..*offset+8].try_into().unwrap());
            *offset += 8;
            Ok(MtfValue::F64(val))
        }
        ExtendedTypeId::String => {
            if *offset + 4 > payload.len() { return Err("Truncated string len".to_string()); }
            let len = u32::from_le_bytes(payload[*offset..*offset+4].try_into().unwrap()) as usize;
            *offset += 4;
            if *offset + len > payload.len() { return Err("Truncated string data".to_string()); }
            let s = String::from_utf8(payload[*offset..*offset+len].to_vec())
                .map_err(|e| format!("Invalid UTF-8 in dynamic string: {}", e))?;
            *offset += len;
            Ok(MtfValue::String(s))
        }
        ExtendedTypeId::Binary => {
            if *offset + 4 > payload.len() { return Err("Truncated binary len".to_string()); }
            let len = u32::from_le_bytes(payload[*offset..*offset+4].try_into().unwrap()) as usize;
            *offset += 4;
            if *offset + len > payload.len() { return Err("Truncated binary data".to_string()); }
            let b = payload[*offset..*offset+len].to_vec();
            *offset += len;
            Ok(MtfValue::Binary(b))
        }
        ExtendedTypeId::Array => {
            if *offset + 4 > payload.len() { return Err("Truncated array len".to_string()); }
            let len = u32::from_le_bytes(payload[*offset..*offset+4].try_into().unwrap()) as usize;
            *offset += 4;
            let mut arr = Vec::with_capacity(len);
            for _ in 0..len {
                arr.push(decode_value_recursive(payload, offset)?);
            }
            Ok(MtfValue::Array(arr))
        }
        ExtendedTypeId::Object => {
            if *offset + 4 > payload.len() { return Err("Truncated object count".to_string()); }
            let count = u32::from_le_bytes(payload[*offset..*offset+4].try_into().unwrap()) as usize;
            *offset += 4;
            let mut obj = std::collections::HashMap::with_capacity(count);
            for _ in 0..count {
                // Decode key
                if *offset + 4 > payload.len() { return Err("Truncated key len".to_string()); }
                let key_len = u32::from_le_bytes(payload[*offset..*offset+4].try_into().unwrap()) as usize;
                *offset += 4;
                if *offset + key_len > payload.len() { return Err("Truncated key data".to_string()); }
                let key = String::from_utf8(payload[*offset..*offset+key_len].to_vec())
                    .map_err(|e| format!("Invalid UTF-8 in object key: {}", e))?;
                *offset += key_len;
                // Decode value
                let val = decode_value_recursive(payload, offset)?;
                obj.insert(key, val);
            }
            Ok(MtfValue::Object(obj))
        }
        ExtendedTypeId::Map | ExtendedTypeId::List => {
            Err("Map/List types not yet implemented (use Object/Array)".to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encoder;

    #[test]
    fn test_decode_sample() {
        let data = TelemetryData::sample();
        let encoded = encoder::encode(&data).unwrap();
        
        let decoded = decode(&encoded).unwrap();
        
        assert_eq!(decoded.device_id, data.device_id);
        assert_eq!(decoded.uuid, data.uuid);
        assert_eq!(decoded.timestamp, data.timestamp);
        assert_eq!(decoded.sequence_number, data.sequence_number);
        assert_eq!(decoded.cpu_usage_percent, data.cpu_usage_percent);
        assert_eq!(decoded.memory_used, data.memory_used);
    }

    #[test]
    fn test_decode_with_compression() {
        let mut data = TelemetryData::sample();
        data.compression_type = CompressionType::Lz4;
        
        let encoded = encoder::encode(&data).unwrap();
        let decoded = decode(&encoded).unwrap();
        
        assert_eq!(decoded.compression_type, CompressionType::Lz4);
        assert_eq!(decoded.cpu_usage_percent, data.cpu_usage_percent);
    }

    #[test]
    fn test_decode_flags() {
        let mut data = TelemetryData::sample();
        data.is_delta = true;
        data.is_proxied = true;
        
        let encoded = encoder::encode(&data).unwrap();
        let decoded = decode(&encoded).unwrap();
        
        assert_eq!(decoded.is_delta, true);
        assert_eq!(decoded.is_proxied, true);
    }

    #[test]
    fn test_decode_invalid_checksum() {
        let data = TelemetryData::sample();
        let mut encoded = encoder::encode(&data).unwrap();
        
        // Corrupt checksum
        let len = encoded.len();
        encoded[len - 1] ^= 0xFF;
        
        let result = decode(&encoded);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Checksum mismatch"));
    }

    #[test]
    fn test_decode_truncated() {
        let data = TelemetryData::sample();
        let encoded = encoder::encode(&data).unwrap();
        
        // Truncate packet
        let truncated = &encoded[..10];
        
        let result = decode(truncated);
        assert!(result.is_err());
    }

    #[test]
    fn test_roundtrip() {
        let original = TelemetryData::sample();
        let encoded = encoder::encode(&original).unwrap();
        let decoded = decode(&encoded).unwrap();
        
        // Verify all fields match
        assert_eq!(decoded.device_id, original.device_id);
        assert_eq!(decoded.timestamp, original.timestamp);
        assert_eq!(decoded.cpu_usage_percent, original.cpu_usage_percent);
        assert_eq!(decoded.cpu_temperature, original.cpu_temperature);
        assert_eq!(decoded.memory_total, original.memory_total);
        assert_eq!(decoded.disk_used, original.disk_used);
        assert_eq!(decoded.network_rx_bytes, original.network_rx_bytes);
    }
}
