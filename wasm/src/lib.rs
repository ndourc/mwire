//! Magenta Telemetry Format - WebAssembly Bindings
//!
//! Provides JavaScript/TypeScript bindings for MTF format.

use wasm_bindgen::prelude::*;
use serde::{Deserialize, Serialize};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

/// JavaScript-compatible telemetry data structure
#[wasm_bindgen]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsTelemetryData {
    device_id: String,
    uuid: String,
    timestamp: i64,
    sequence_number: u32,
    cpu_usage_percent: Option<u8>,
    cpu_temperature: Option<f32>,
    cpu_frequency: Option<u32>,
    memory_total: Option<f64>,
    memory_used: Option<f64>,
    memory_available: Option<f64>,
    swap_total: Option<f64>,
    swap_used: Option<f64>,
    disk_total: Option<f64>,
    disk_used: Option<f64>,
    disk_read_bytes: Option<f64>,
    disk_write_bytes: Option<f64>,
    network_rx_bytes: Option<f64>,
    network_tx_bytes: Option<f64>,
    network_rx_packets: Option<f64>,
    network_tx_packets: Option<f64>,
    uptime_seconds: Option<f64>,
    is_proxied: bool,
    is_delta: bool,
}

#[wasm_bindgen]
impl JsTelemetryData {
    #[wasm_bindgen(constructor)]
    pub fn new(device_id: String, uuid: String, timestamp: i64, sequence_number: u32) -> Self {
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
            is_proxied: false,
            is_delta: false,
        }
    }

    #[wasm_bindgen(getter)]
    pub fn device_id(&self) -> String {
        self.device_id.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn timestamp(&self) -> i64 {
        self.timestamp
    }

    #[wasm_bindgen(getter)]
    pub fn sequence_number(&self) -> u32 {
        self.sequence_number
    }

    /// Convert to JSON string
    #[wasm_bindgen(js_name = toJSON)]
    pub fn to_json(&self) -> Result<String, JsValue> {
        serde_json::to_string(self)
            .map_err(|e| JsValue::from_str(&format!("JSON serialization failed: {}", e)))
    }

    /// Create from JSON string
    #[wasm_bindgen(js_name = fromJSON)]
    pub fn from_json(json: &str) -> Result<JsTelemetryData, JsValue> {
        serde_json::from_str(json)
            .map_err(|e| JsValue::from_str(&format!("JSON parsing failed: {}", e)))
    }
}

/// Encode telemetry data to MTF binary format
#[wasm_bindgen]
pub fn encode(data: &JsTelemetryData, compression: Option<String>) -> Result<Vec<u8>, JsValue> {
    let compression_type = match compression.as_deref() {
        Some("lz4") => magenta_telemetry_core::CompressionType::Lz4,
        Some("none") | None => magenta_telemetry_core::CompressionType::None,
        Some(other) => {
            return Err(JsValue::from_str(&format!("Unknown compression type: {}", other)));
        }
    };

    let core_data = js_to_core(data, compression_type)?;
    
    magenta_telemetry_core::encode(&core_data)
        .map_err(|e| JsValue::from_str(&format!("Encoding failed: {}", e)))
}

/// Decode MTF binary format to telemetry data
#[wasm_bindgen]
pub fn decode(bytes: &[u8]) -> Result<JsTelemetryData, JsValue> {
    let core_data = magenta_telemetry_core::decode(bytes)
        .map_err(|e| JsValue::from_str(&format!("Decoding failed: {}", e)))?;
    
    Ok(core_to_js(&core_data))
}

/// Compute delta between two telemetry snapshots
#[wasm_bindgen(js_name = computeDelta)]
pub fn compute_delta(previous: &JsTelemetryData, current: &JsTelemetryData) -> Result<JsTelemetryData, JsValue> {
    let prev_core = js_to_core(previous, magenta_telemetry_core::CompressionType::None)?;
    let curr_core = js_to_core(current, magenta_telemetry_core::CompressionType::None)?;
    
    let delta_core = magenta_telemetry_core::compute_delta(&prev_core, &curr_core);
    
    Ok(core_to_js(&delta_core))
}

/// Apply delta to base snapshot
#[wasm_bindgen(js_name = applyDelta)]
pub fn apply_delta(base: &JsTelemetryData, delta: &JsTelemetryData) -> Result<JsTelemetryData, JsValue> {
    let base_core = js_to_core(base, magenta_telemetry_core::CompressionType::None)?;
    let delta_core = js_to_core(delta, magenta_telemetry_core::CompressionType::None)?;
    
    let result_core = magenta_telemetry_core::apply_delta(&base_core, &delta_core);
    
    Ok(core_to_js(&result_core))
}

/// Get format version
#[wasm_bindgen(js_name = getVersion)]
pub fn get_version() -> String {
    "1.0.0".to_string()
}

// Helper functions

fn js_to_core(
    js: &JsTelemetryData,
    compression: magenta_telemetry_core::CompressionType,
) -> Result<magenta_telemetry_core::TelemetryData, JsValue> {
    let uuid = parse_uuid(&js.uuid)?;

    let mut data = magenta_telemetry_core::TelemetryData::new(
        js.device_id.clone(),
        uuid,
        js.timestamp,
        js.sequence_number,
    );

    data.compression_type = compression;
    data.is_proxied = js.is_proxied;
    data.is_delta = js.is_delta;

    data.cpu_usage_percent = js.cpu_usage_percent;
    data.cpu_temperature = js.cpu_temperature;
    data.cpu_frequency = js.cpu_frequency;
    data.memory_total = js.memory_total.map(|v| v as u64);
    data.memory_used = js.memory_used.map(|v| v as u64);
    data.memory_available = js.memory_available.map(|v| v as u64);
    data.swap_total = js.swap_total.map(|v| v as u64);
    data.swap_used = js.swap_used.map(|v| v as u64);
    data.disk_total = js.disk_total.map(|v| v as u64);
    data.disk_used = js.disk_used.map(|v| v as u64);
    data.disk_read_bytes = js.disk_read_bytes.map(|v| v as u64);
    data.disk_write_bytes = js.disk_write_bytes.map(|v| v as u64);
    data.network_rx_bytes = js.network_rx_bytes.map(|v| v as u64);
    data.network_tx_bytes = js.network_tx_bytes.map(|v| v as u64);
    data.network_rx_packets = js.network_rx_packets.map(|v| v as u64);
    data.network_tx_packets = js.network_tx_packets.map(|v| v as u64);
    data.uptime_seconds = js.uptime_seconds.map(|v| v as u64);

    Ok(data)
}

fn core_to_js(core: &magenta_telemetry_core::TelemetryData) -> JsTelemetryData {
    JsTelemetryData {
        device_id: core.device_id.clone(),
        uuid: format_uuid(&core.uuid),
        timestamp: core.timestamp,
        sequence_number: core.sequence_number,
        cpu_usage_percent: core.cpu_usage_percent,
        cpu_temperature: core.cpu_temperature,
        cpu_frequency: core.cpu_frequency,
        memory_total: core.memory_total.map(|v| v as f64),
        memory_used: core.memory_used.map(|v| v as f64),
        memory_available: core.memory_available.map(|v| v as f64),
        swap_total: core.swap_total.map(|v| v as f64),
        swap_used: core.swap_used.map(|v| v as f64),
        disk_total: core.disk_total.map(|v| v as f64),
        disk_used: core.disk_used.map(|v| v as f64),
        disk_read_bytes: core.disk_read_bytes.map(|v| v as f64),
        disk_write_bytes: core.disk_write_bytes.map(|v| v as f64),
        network_rx_bytes: core.network_rx_bytes.map(|v| v as f64),
        network_tx_bytes: core.network_tx_bytes.map(|v| v as f64),
        network_rx_packets: core.network_rx_packets.map(|v| v as f64),
        network_tx_packets: core.network_tx_packets.map(|v| v as f64),
        uptime_seconds: core.uptime_seconds.map(|v| v as f64),
        is_proxied: core.is_proxied,
        is_delta: core.is_delta,
    }
}

fn parse_uuid(uuid_str: &str) -> Result<[u8; 16], JsValue> {
    let clean = uuid_str.replace("-", "");
    
    if clean.len() != 32 {
        return Err(JsValue::from_str("Invalid UUID format"));
    }

    let mut bytes = [0u8; 16];
    for i in 0..16 {
        let byte_str = &clean[i * 2..i * 2 + 2];
        bytes[i] = u8::from_str_radix(byte_str, 16)
            .map_err(|_| JsValue::from_str("Invalid hex in UUID"))?;
    }

    Ok(bytes)
}

fn format_uuid(uuid: &[u8; 16]) -> String {
    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        uuid[0], uuid[1], uuid[2], uuid[3],
        uuid[4], uuid[5],
        uuid[6], uuid[7],
        uuid[8], uuid[9],
        uuid[10], uuid[11], uuid[12], uuid[13], uuid[14], uuid[15]
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use wasm_bindgen_test::*;

    #[wasm_bindgen_test]
    fn test_encode_decode() {
        let mut data = JsTelemetryData::new(
            "test-device".to_string(),
            "a1b2c3d4-e5f6-0718-293a-4b5c6d7e8f90".to_string(),
            1735686690000,
            42,
        );
        
        data.cpu_usage_percent = Some(75);
        data.memory_used = Some(8589934592.0);

        let encoded = encode(&data, None).unwrap();
        let decoded = decode(&encoded).unwrap();

        assert_eq!(decoded.device_id, "test-device");
        assert_eq!(decoded.sequence_number, 42);
        assert_eq!(decoded.cpu_usage_percent, Some(75));
    }
}
