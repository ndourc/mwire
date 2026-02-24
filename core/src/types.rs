//! Magenta Telemetry Format - Core Data Types
//!
//! This module defines the core data structures for telemetry collection.

use serde::{Serialize, Deserialize};

/// Compression algorithm types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CompressionType {
    /// No compression
    #[default]
    None = 0,
    /// LZ4 block compression
    Lz4 = 1,
}

impl CompressionType {
    /// Convert from u8 bits (bits 7-5 of flags byte)
    pub fn from_bits(bits: u8) -> Result<Self, String> {
        match bits {
            0 => Ok(CompressionType::None),
            1 => Ok(CompressionType::Lz4),
            _ => Err(format!("Unknown compression type: {}", bits)),
        }
    }

    /// Convert to u8 bits for flags byte
    pub fn to_bits(self) -> u8 {
        self as u8
    }
}

/// Telemetry data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryData {
    // Identity
    pub device_id: String,
    #[serde(deserialize_with = "deserialize_uuid")]
    pub uuid: [u8; 16],
    pub timestamp: i64,  // Unix timestamp in milliseconds
    pub sequence_number: u32,

    // Flags
    #[serde(default)]
    pub is_proxied: bool,
    #[serde(default)]
    pub is_delta: bool,
    #[serde(default)]
    pub compression_type: CompressionType,
    
    // CPU Metrics
    pub cpu_usage_percent: Option<u8>,       // 0-100
    pub cpu_temperature: Option<f32>,        // Celsius
    pub cpu_frequency: Option<u32>,          // MHz
    
    // Memory Metrics
    pub memory_total: Option<u64>,           // bytes
    pub memory_used: Option<u64>,            // bytes
    pub memory_available: Option<u64>,       // bytes
    pub swap_total: Option<u64>,             // bytes
    pub swap_used: Option<u64>,              // bytes
    
    // Disk Metrics
    pub disk_total: Option<u64>,             // bytes
    pub disk_used: Option<u64>,              // bytes
    pub disk_read_bytes: Option<u64>,        // cumulative
    pub disk_write_bytes: Option<u64>,       // cumulative
    
    // Network Metrics
    pub network_rx_bytes: Option<u64>,       // cumulative
    pub network_tx_bytes: Option<u64>,       // cumulative
    pub network_rx_packets: Option<u64>,     // cumulative
    pub network_tx_packets: Option<u64>,     // cumulative
    
    // System
    pub uptime_seconds: Option<u64>,
    
    // Dynamic payload for arbitrary JSON data
    #[serde(flatten)]
    pub payload: std::collections::HashMap<String, serde_json::Value>,

}

impl TelemetryData {
    /// Create a new telemetry data instance with required fields
    pub fn new(device_id: String, uuid: [u8; 16], timestamp: i64, sequence_number: u32) -> Self {
        Self {
            device_id,
            uuid,
            timestamp,
            sequence_number,
            cpu_usage_percent: None,
            cpu_temperature: None,
            cpu_frequency: None,
            memory_total: None,
            memory_used: None,
            memory_available: None,
            swap_total: None,
            swap_used: None,
            disk_total: None,
            disk_used: None,
            disk_read_bytes: None,
            disk_write_bytes: None,
            network_rx_bytes: None,
            network_tx_bytes: None,
            network_rx_packets: None,
            network_tx_packets: None,
            uptime_seconds: None,
            payload: std::collections::HashMap::new(),
            is_proxied: false,
            is_delta: false,
            compression_type: CompressionType::None,
        }
    }

    /// Create default instance with sample data (for testing)
    pub fn sample() -> Self {
        let mut uuid = [0u8; 16];
        uuid.copy_from_slice(&[
            0xA1, 0xB2, 0xC3, 0xD4, 0xE5, 0xF6, 0x07, 0x18,
            0x29, 0x3A, 0x4B, 0x5C, 0x6D, 0x7E, 0x8F, 0x90,
        ]);

        let mut data = Self::new(
            "magenta-001".to_string(),
            uuid,
            1735686690000,
            42,
        );

        data.cpu_usage_percent = Some(45);
        data.cpu_temperature = Some(65.5);
        data.cpu_frequency = Some(2400);
        data.memory_total = Some(17179869184); // 16GB
        data.memory_used = Some(8589934592);   // 8GB
        data.memory_available = Some(8589934592);
        data.swap_total = Some(4294967296);    // 4GB
        data.swap_used = Some(1073741824);     // 1GB
        data.disk_total = Some(1099511627776); // 1TB
        data.disk_used = Some(549755813888);   // 500GB
        data.disk_read_bytes = Some(12345678901);
        data.disk_write_bytes = Some(98765432109);
        data.network_rx_bytes = Some(1234567890);
        data.network_tx_bytes = Some(987654321);
        data.network_rx_packets = Some(123456);
        data.network_tx_packets = Some(98765);
        data.uptime_seconds = Some(864000); // 10 days

        data
    }

    /// Builder pattern: set CPU usage
    pub fn with_cpu_usage(mut self, percent: u8) -> Self {
        self.cpu_usage_percent = Some(percent.min(100));
        self
    }

    /// Builder pattern: set CPU temperature
    pub fn with_cpu_temp(mut self, temp: f32) -> Self {
        self.cpu_temperature = Some(temp);
        self
    }

    /// Builder pattern: set memory usage
    pub fn with_memory(mut self, total: u64, used: u64, available: u64) -> Self {
        self.memory_total = Some(total);
        self.memory_used = Some(used);
        self.memory_available = Some(available);
        self
    }

    /// Builder pattern: enable compression
    pub fn with_compression(mut self, compression: CompressionType) -> Self {
        self.compression_type = compression;
        self
    }

    /// Builder pattern: mark as proxied
    pub fn with_proxied(mut self, proxied: bool) -> Self {
        self.is_proxied = proxied;
        self
    }

    /// Builder pattern: mark as delta
    pub fn with_delta(mut self, delta: bool) -> Self {
        self.is_delta = delta;
        self
    }
}

/// Field identifiers for payload encoding
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum FieldId {
    CpuUsage = 0,
    CpuTemp = 1,
    CpuFreq = 2,
    MemTotal = 3,
    MemUsed = 4,
    MemAvailable = 5,
    SwapTotal = 6,
    SwapUsed = 7,
    DiskTotal = 8,
    DiskUsed = 9,
    DiskReadBytes = 10,
    DiskWriteBytes = 11,
    NetRxBytes = 12,
    NetTxBytes = 13,
    NetRxPackets = 14,
    NetTxPackets = 15,
    UptimeSeconds = 16,
    DynamicPayload = 31,
}

/// Type identifiers for field encoding
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TypeId {
    U8 = 0,
    U16 = 1,
    U32 = 2,
    U64 = 3,
    F32 = 4,
    F64 = 5,
    Bool = 6,
    Extended = 7,
}

/// Extended type identifiers for container types and complex primitives
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum ExtendedTypeId {
    String = 0x00,
    Binary = 0x01,
    Object = 0x02,
    Array = 0x03,
    Map = 0x04,
    List = 0x05,
    Null = 0x06,
    Bool = 0x07,
    U8 = 0x08,
    U16 = 0x09,
    U32 = 0x0A,
    U64 = 0x0B,
    I64 = 0x0C,
    F32 = 0x0D,
    F64 = 0x0E,
}

impl ExtendedTypeId {
    pub fn from_u8(v: u8) -> Result<Self, String> {
        match v {
            0x00 => Ok(ExtendedTypeId::String),
            0x01 => Ok(ExtendedTypeId::Binary),
            0x02 => Ok(ExtendedTypeId::Object),
            0x03 => Ok(ExtendedTypeId::Array),
            0x04 => Ok(ExtendedTypeId::Map),
            0x05 => Ok(ExtendedTypeId::List),
            0x06 => Ok(ExtendedTypeId::Null),
            0x07 => Ok(ExtendedTypeId::Bool),
            0x08 => Ok(ExtendedTypeId::U8),
            0x09 => Ok(ExtendedTypeId::U16),
            0x0A => Ok(ExtendedTypeId::U32),
            0x0B => Ok(ExtendedTypeId::U64),
            0x0C => Ok(ExtendedTypeId::I64),
            0x0D => Ok(ExtendedTypeId::F32),
            0x0E => Ok(ExtendedTypeId::F64),
            _ => Err(format!("Unknown extended type: 0x{:02x}", v)),
        }
    }
}

/// Dynamic value for supporting arbitrary JSON structures
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum MtfValue {
    Null,
    Bool(bool),
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
    I64(i64),
    F32(f32),
    F64(f64),
    String(String),
    Binary(Vec<u8>),
    Array(Vec<MtfValue>),
    Object(std::collections::HashMap<String, MtfValue>),
}


impl From<serde_json::Value> for MtfValue {
    fn from(value: serde_json::Value) -> Self {
        match value {
            serde_json::Value::Null => MtfValue::Null,
            serde_json::Value::Bool(v) => MtfValue::Bool(v),
            serde_json::Value::Number(n) => {
                if let Some(i) = n.as_u64() {
                    if i <= u8::MAX as u64 { MtfValue::U8(i as u8) }
                    else if i <= u16::MAX as u64 { MtfValue::U16(i as u16) }
                    else if i <= u32::MAX as u64 { MtfValue::U32(i as u32) }
                    else { MtfValue::U64(i) }
                } else if let Some(i) = n.as_i64() {
                    MtfValue::I64(i)
                } else {
                    MtfValue::F64(n.as_f64().unwrap_or(0.0))
                }
            }
            serde_json::Value::String(s) => MtfValue::String(s),
            serde_json::Value::Array(a) => MtfValue::Array(a.into_iter().map(MtfValue::from).collect()),
            serde_json::Value::Object(o) => {
                let mut map = std::collections::HashMap::new();
                for (k, v) in o {
                    map.insert(k, MtfValue::from(v));
                }
                MtfValue::Object(map)
            }
        }
    }
}

impl From<MtfValue> for serde_json::Value {
    fn from(value: MtfValue) -> Self {
        match value {
            MtfValue::Null => serde_json::Value::Null,
            MtfValue::Bool(v) => serde_json::Value::Bool(v),
            MtfValue::U8(v) => serde_json::Value::Number(v.into()),
            MtfValue::U16(v) => serde_json::Value::Number(v.into()),
            MtfValue::U32(v) => serde_json::Value::Number(v.into()),
            MtfValue::U64(v) => serde_json::Value::Number(v.into()),
            MtfValue::I64(v) => serde_json::Value::Number(v.into()),
            MtfValue::F32(v) => serde_json::json!(v),
            MtfValue::F64(v) => serde_json::json!(v),
            MtfValue::String(s) => serde_json::Value::String(s),
            MtfValue::Binary(v) => {
                // For JSON, we represent binary as a hex string or similar
                // We'll use hex for now.
                let mut s = String::with_capacity(v.len() * 2);
                for b in v {
                    s.push_str(&format!("{:02x}", b));
                }
                serde_json::Value::String(s)
            }
            MtfValue::Array(a) => serde_json::Value::Array(a.into_iter().map(serde_json::Value::from).collect()),
            MtfValue::Object(o) => {
                let mut map = serde_json::Map::new();
                for (k, v) in o {
                    map.insert(k, serde_json::Value::from(v));
                }
                serde_json::Value::Object(map)
            }
        }
    }
}

impl TypeId {
    /// Encode field ID byte from type and field number
    pub fn encode_field_byte(self, field_num: u8) -> u8 {
        debug_assert!(field_num < 32, "Field number must be < 32");
        ((self as u8) << 5) | (field_num & 0x1F)
    }

    /// Decode field ID byte into type and field number
    pub fn decode_field_byte(byte: u8) -> (u8, u8) {
        let type_bits = byte >> 5;
        let field_num = byte & 0x1F;
        (type_bits, field_num)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compression_type_conversion() {
        assert_eq!(CompressionType::from_bits(0).unwrap(), CompressionType::None);
        assert_eq!(CompressionType::from_bits(1).unwrap(), CompressionType::Lz4);
        assert!(CompressionType::from_bits(2).is_err());
    }

    #[test]
    fn test_field_id_encoding() {
        let byte = TypeId::U8.encode_field_byte(5);
        assert_eq!(byte, 0b00000101); // Type 0, field 5

        let byte = TypeId::F32.encode_field_byte(12);
        assert_eq!(byte, 0b10001100); // Type 4, field 12

        let (type_bits, field_num) = TypeId::decode_field_byte(0b10001100);
        assert_eq!(type_bits, 4);
        assert_eq!(field_num, 12);
    }

    #[test]
    fn test_telemetry_builder() {
        let uuid = [0u8; 16];
        let data = TelemetryData::new("test".to_string(), uuid, 1234567890, 1)
            .with_cpu_usage(75)
            .with_cpu_temp(55.5)
            .with_compression(CompressionType::Lz4)
            .with_proxied(true);

        assert_eq!(data.cpu_usage_percent, Some(75));
        assert_eq!(data.cpu_temperature, Some(55.5));
        assert_eq!(data.compression_type, CompressionType::Lz4);
        assert_eq!(data.is_proxied, true);
    }

    #[test]
    fn test_sample_data() {
        let sample = TelemetryData::sample();
        assert_eq!(sample.device_id, "magenta-001");
        assert_eq!(sample.sequence_number, 42);
        assert!(sample.cpu_usage_percent.is_some());
        assert!(sample.memory_used.is_some());
    }
}

fn deserialize_uuid<'de, D>(deserializer: D) -> Result<[u8; 16], D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::de::{Visitor, Error};
    struct UuidVisitor;

    impl<'de> Visitor<'de> for UuidVisitor {
        type Value = [u8; 16];

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("a UUID string or a 16-byte array")
        }

        fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
        where
            E: Error,
        {
            let clean = v.replace("-", "");
            if clean.len() != 32 {
                return Err(E::custom("UUID string must be 32 hex characters (ignoring hyphens)"));
            }

            let mut bytes = [0u8; 16];
            for i in 0..16 {
                let byte_str = &clean[i * 2..i * 2 + 2];
                bytes[i] = u8::from_str_radix(byte_str, 16)
                    .map_err(|_| E::custom("Invalid hex in UUID string"))?;
            }
            Ok(bytes)
        }

        fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
        where
            A: serde::de::SeqAccess<'de>,
        {
            let mut bytes = [0u8; 16];
            for i in 0..16 {
                bytes[i] = seq.next_element()?.ok_or_else(|| Error::invalid_length(i, &self))?;
            }
            Ok(bytes)
        }
    }

    deserializer.deserialize_any(UuidVisitor)
}
