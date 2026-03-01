//! MTS1 Stream Format — Schema-Table + Delta Encoding
//!
//! A binary format optimized for arrays of homogeneous objects (tabular data).
//! Field names are stored ONCE in a schema table at the start of the stream,
//! then referenced by compact u16 indices in each frame. Delta encoding
//! further reduces size by only encoding fields that changed between records.
//!
//! # Wire Format
//!
//! ```text
//! STREAM HEADER
//!   [4]  Magic: "MTS1"
//!   [1]  Version: 0x01
//!   [1]  Flags: bit 0 = LZ4 compressed frames, bit 4 = has record count
//!   [4]  Record count (u32 LE)  — present if FLAG_HAS_COUNT set
//!   [2]  Snapshot interval (u16 LE)
//!
//! SCHEMA TABLE
//!   [2]  Field count (u16 LE)
//!   For each field:
//!     [2]  Name length (u16 LE)
//!     [N]  Name bytes (UTF-8)
//!
//! FRAMES (repeated per record)
//!   [4]  Frame length (u32 LE) — length of frame body
//!   [1]  Frame type: 0x01 = snapshot, 0x02 = delta
//!   [2]  Field count (u16 LE) — fields in this frame
//!   For each field:
//!     [2]  Field index (u16 LE) — into schema table
//!     [...]  Value (ExtendedTypeId encoding)
//!
//! FOOTER
//!   [4]  CRC32 (u32 LE) of all preceding bytes
//! ```

use crate::compression;
use crate::delta::{apply_record_delta, compute_record_delta, DeltaConfig};
use crate::types::{ExtendedTypeId, MtfValue};
use std::collections::HashMap;

const STREAM_MAGIC: [u8; 4] = *b"MTS1";
const STREAM_VERSION: u8 = 0x01;

const FRAME_SNAPSHOT: u8 = 0x01;
const FRAME_DELTA: u8 = 0x02;

const FLAG_LZ4: u8 = 0x01;
const FLAG_HAS_COUNT: u8 = 0x10;

// ─── Configuration ──────────────────────────────────────────────────────────

/// Configuration for stream encoding
#[derive(Debug, Clone)]
pub struct StreamConfig {
    /// Apply LZ4 compression to individual frames
    pub compress: bool,
    /// Delta encoding parameters
    pub delta: DeltaConfig,
}

impl Default for StreamConfig {
    fn default() -> Self {
        Self {
            compress: false,
            delta: DeltaConfig::default(),
        }
    }
}

// ─── Schema Table ───────────────────────────────────────────────────────────

/// Schema table mapping field names ↔ compact u16 indices.
/// Built once from the full record set, then referenced by every frame.
#[derive(Debug, Clone)]
pub struct SchemaTable {
    /// Ordered list of field names (index = field id)
    pub fields: Vec<String>,
    /// Reverse lookup: name → index
    pub index_map: HashMap<String, u16>,
}

impl SchemaTable {
    /// Build schema table by scanning all records for unique field names.
    /// Field names are sorted alphabetically for deterministic encoding.
    pub fn from_records(records: &[HashMap<String, MtfValue>]) -> Self {
        let mut seen: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        for record in records {
            for key in record.keys() {
                seen.insert(key.clone());
            }
        }

        let fields: Vec<String> = seen.into_iter().collect();
        let index_map: HashMap<String, u16> = fields
            .iter()
            .enumerate()
            .map(|(i, name)| (name.clone(), i as u16))
            .collect();

        SchemaTable { fields, index_map }
    }

    /// Encode schema table into binary buffer.
    pub fn encode(&self, buffer: &mut Vec<u8>) {
        buffer.extend_from_slice(&(self.fields.len() as u16).to_le_bytes());
        for name in &self.fields {
            let name_bytes = name.as_bytes();
            buffer.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
            buffer.extend_from_slice(name_bytes);
        }
    }

    /// Decode schema table from binary data at the given offset.
    pub fn decode(bytes: &[u8], offset: &mut usize) -> Result<Self, String> {
        if *offset + 2 > bytes.len() {
            return Err("Truncated schema table header".into());
        }
        let field_count = u16::from_le_bytes([bytes[*offset], bytes[*offset + 1]]) as usize;
        *offset += 2;

        let mut fields = Vec::with_capacity(field_count);
        let mut index_map = HashMap::with_capacity(field_count);

        for i in 0..field_count {
            if *offset + 2 > bytes.len() {
                return Err("Truncated schema field name length".into());
            }
            let name_len = u16::from_le_bytes([bytes[*offset], bytes[*offset + 1]]) as usize;
            *offset += 2;

            if *offset + name_len > bytes.len() {
                return Err("Truncated schema field name data".into());
            }
            let name = String::from_utf8(bytes[*offset..*offset + name_len].to_vec())
                .map_err(|e| format!("Invalid UTF-8 in schema field name: {}", e))?;
            *offset += name_len;

            index_map.insert(name.clone(), i as u16);
            fields.push(name);
        }

        Ok(SchemaTable { fields, index_map })
    }
}

// ─── Value Encoding ─────────────────────────────────────────────────────────

/// Encode a single MtfValue using the ExtendedTypeId encoding.
fn encode_value(buffer: &mut Vec<u8>, value: &MtfValue) {
    match value {
        MtfValue::Null => {
            buffer.push(ExtendedTypeId::Null as u8);
        }
        MtfValue::Bool(v) => {
            buffer.push(ExtendedTypeId::Bool as u8);
            buffer.push(if *v { 1 } else { 0 });
        }
        MtfValue::U8(v) => {
            buffer.push(ExtendedTypeId::U8 as u8);
            buffer.push(*v);
        }
        MtfValue::U16(v) => {
            buffer.push(ExtendedTypeId::U16 as u8);
            buffer.extend_from_slice(&v.to_le_bytes());
        }
        MtfValue::U32(v) => {
            buffer.push(ExtendedTypeId::U32 as u8);
            buffer.extend_from_slice(&v.to_le_bytes());
        }
        MtfValue::U64(v) => {
            buffer.push(ExtendedTypeId::U64 as u8);
            buffer.extend_from_slice(&v.to_le_bytes());
        }
        MtfValue::I64(v) => {
            buffer.push(ExtendedTypeId::I64 as u8);
            buffer.extend_from_slice(&v.to_le_bytes());
        }
        MtfValue::F32(v) => {
            buffer.push(ExtendedTypeId::F32 as u8);
            buffer.extend_from_slice(&v.to_le_bytes());
        }
        MtfValue::F64(v) => {
            buffer.push(ExtendedTypeId::F64 as u8);
            buffer.extend_from_slice(&v.to_le_bytes());
        }
        MtfValue::String(v) => {
            buffer.push(ExtendedTypeId::String as u8);
            let bytes = v.as_bytes();
            buffer.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
            buffer.extend_from_slice(bytes);
        }
        MtfValue::Binary(v) => {
            buffer.push(ExtendedTypeId::Binary as u8);
            buffer.extend_from_slice(&(v.len() as u32).to_le_bytes());
            buffer.extend_from_slice(v);
        }
        MtfValue::Array(v) => {
            buffer.push(ExtendedTypeId::Array as u8);
            buffer.extend_from_slice(&(v.len() as u32).to_le_bytes());
            for item in v {
                encode_value(buffer, item);
            }
        }
        MtfValue::Object(v) => {
            buffer.push(ExtendedTypeId::Object as u8);
            buffer.extend_from_slice(&(v.len() as u32).to_le_bytes());
            // Sort keys for deterministic output
            let mut keys: Vec<&String> = v.keys().collect();
            keys.sort();
            for key in keys {
                let val = &v[key];
                let key_bytes = key.as_bytes();
                buffer.extend_from_slice(&(key_bytes.len() as u32).to_le_bytes());
                buffer.extend_from_slice(key_bytes);
                encode_value(buffer, val);
            }
        }
    }
}

/// Decode a single MtfValue from binary data at the given offset.
fn decode_value(bytes: &[u8], offset: &mut usize) -> Result<MtfValue, String> {
    if *offset >= bytes.len() {
        return Err("Truncated value".into());
    }

    let type_byte = bytes[*offset];
    *offset += 1;
    let type_id = ExtendedTypeId::from_u8(type_byte)?;

    match type_id {
        ExtendedTypeId::Null => Ok(MtfValue::Null),
        ExtendedTypeId::Bool => {
            if *offset >= bytes.len() {
                return Err("Truncated bool".into());
            }
            let val = bytes[*offset] != 0;
            *offset += 1;
            Ok(MtfValue::Bool(val))
        }
        ExtendedTypeId::U8 => {
            if *offset >= bytes.len() {
                return Err("Truncated u8".into());
            }
            let val = bytes[*offset];
            *offset += 1;
            Ok(MtfValue::U8(val))
        }
        ExtendedTypeId::U16 => {
            if *offset + 2 > bytes.len() {
                return Err("Truncated u16".into());
            }
            let val = u16::from_le_bytes([bytes[*offset], bytes[*offset + 1]]);
            *offset += 2;
            Ok(MtfValue::U16(val))
        }
        ExtendedTypeId::U32 => {
            if *offset + 4 > bytes.len() {
                return Err("Truncated u32".into());
            }
            let val = u32::from_le_bytes(bytes[*offset..*offset + 4].try_into().unwrap());
            *offset += 4;
            Ok(MtfValue::U32(val))
        }
        ExtendedTypeId::U64 => {
            if *offset + 8 > bytes.len() {
                return Err("Truncated u64".into());
            }
            let val = u64::from_le_bytes(bytes[*offset..*offset + 8].try_into().unwrap());
            *offset += 8;
            Ok(MtfValue::U64(val))
        }
        ExtendedTypeId::I64 => {
            if *offset + 8 > bytes.len() {
                return Err("Truncated i64".into());
            }
            let val = i64::from_le_bytes(bytes[*offset..*offset + 8].try_into().unwrap());
            *offset += 8;
            Ok(MtfValue::I64(val))
        }
        ExtendedTypeId::F32 => {
            if *offset + 4 > bytes.len() {
                return Err("Truncated f32".into());
            }
            let val = f32::from_le_bytes(bytes[*offset..*offset + 4].try_into().unwrap());
            *offset += 4;
            Ok(MtfValue::F32(val))
        }
        ExtendedTypeId::F64 => {
            if *offset + 8 > bytes.len() {
                return Err("Truncated f64".into());
            }
            let val = f64::from_le_bytes(bytes[*offset..*offset + 8].try_into().unwrap());
            *offset += 8;
            Ok(MtfValue::F64(val))
        }
        ExtendedTypeId::String => {
            if *offset + 4 > bytes.len() {
                return Err("Truncated string length".into());
            }
            let len = u32::from_le_bytes(bytes[*offset..*offset + 4].try_into().unwrap()) as usize;
            *offset += 4;
            if *offset + len > bytes.len() {
                return Err("Truncated string data".into());
            }
            let s = String::from_utf8(bytes[*offset..*offset + len].to_vec())
                .map_err(|e| format!("Invalid UTF-8: {}", e))?;
            *offset += len;
            Ok(MtfValue::String(s))
        }
        ExtendedTypeId::Binary => {
            if *offset + 4 > bytes.len() {
                return Err("Truncated binary length".into());
            }
            let len = u32::from_le_bytes(bytes[*offset..*offset + 4].try_into().unwrap()) as usize;
            *offset += 4;
            if *offset + len > bytes.len() {
                return Err("Truncated binary data".into());
            }
            let b = bytes[*offset..*offset + len].to_vec();
            *offset += len;
            Ok(MtfValue::Binary(b))
        }
        ExtendedTypeId::Array => {
            if *offset + 4 > bytes.len() {
                return Err("Truncated array length".into());
            }
            let len = u32::from_le_bytes(bytes[*offset..*offset + 4].try_into().unwrap()) as usize;
            *offset += 4;
            let mut arr = Vec::with_capacity(len);
            for _ in 0..len {
                arr.push(decode_value(bytes, offset)?);
            }
            Ok(MtfValue::Array(arr))
        }
        ExtendedTypeId::Object => {
            if *offset + 4 > bytes.len() {
                return Err("Truncated object count".into());
            }
            let count =
                u32::from_le_bytes(bytes[*offset..*offset + 4].try_into().unwrap()) as usize;
            *offset += 4;
            let mut obj = HashMap::with_capacity(count);
            for _ in 0..count {
                if *offset + 4 > bytes.len() {
                    return Err("Truncated key length".into());
                }
                let key_len =
                    u32::from_le_bytes(bytes[*offset..*offset + 4].try_into().unwrap()) as usize;
                *offset += 4;
                if *offset + key_len > bytes.len() {
                    return Err("Truncated key data".into());
                }
                let key = String::from_utf8(bytes[*offset..*offset + key_len].to_vec())
                    .map_err(|e| format!("Invalid UTF-8: {}", e))?;
                *offset += key_len;
                let val = decode_value(bytes, offset)?;
                obj.insert(key, val);
            }
            Ok(MtfValue::Object(obj))
        }
        ExtendedTypeId::Map | ExtendedTypeId::List => Err("Map/List types not implemented".into()),
    }
}

// ─── Stream Encoder ─────────────────────────────────────────────────────────

/// Encode an array of records into the MTS1 stream format.
///
/// Records are `HashMap<String, MtfValue>` representing flat JSON objects.
/// The encoder:
/// 1. Builds a schema table from all unique field names
/// 2. Writes stream header + schema table
/// 3. Emits each record as a snapshot or delta frame
/// 4. Appends CRC32 footer
pub fn encode_stream(
    records: &[HashMap<String, MtfValue>],
    config: &StreamConfig,
) -> Result<Vec<u8>, String> {
    if records.is_empty() {
        return Err("No records to encode".into());
    }

    let mut buffer = Vec::with_capacity(records.len() * 128);

    // Build schema table (sorted alphabetically for determinism)
    let schema = SchemaTable::from_records(records);

    // ── Stream header ──
    buffer.extend_from_slice(&STREAM_MAGIC);
    buffer.push(STREAM_VERSION);

    let mut flags: u8 = 0;
    if config.compress {
        flags |= FLAG_LZ4;
    }
    flags |= FLAG_HAS_COUNT;
    buffer.push(flags);

    // Record count
    buffer.extend_from_slice(&(records.len() as u32).to_le_bytes());

    // Snapshot interval
    buffer.extend_from_slice(&config.delta.snapshot_interval.to_le_bytes());

    // Schema table
    schema.encode(&mut buffer);

    // ── Encode frames into a contiguous body ──
    let mut frames_body = Vec::with_capacity(records.len() * 128);
    let mut previous: Option<&HashMap<String, MtfValue>> = None;
    let mut delta_chain_len: u16 = 0;

    for (i, record) in records.iter().enumerate() {
        let is_snapshot = i == 0
            || delta_chain_len >= config.delta.snapshot_interval
            || delta_chain_len >= config.delta.max_chain_length;

        let (frame_type, frame_fields): (u8, HashMap<String, MtfValue>) = if is_snapshot {
            delta_chain_len = 0;
            (FRAME_SNAPSHOT, record.clone())
        } else {
            delta_chain_len += 1;
            let delta = compute_record_delta(previous.unwrap(), record, &config.delta);
            (FRAME_DELTA, delta)
        };

        // Encode frame body into temporary buffer
        let mut frame_data = Vec::with_capacity(64);
        frame_data.push(frame_type);
        frame_data.extend_from_slice(&(frame_fields.len() as u16).to_le_bytes());

        // Sort field keys for deterministic output
        let mut keys: Vec<&String> = frame_fields.keys().collect();
        keys.sort();
        for key in keys {
            let value = &frame_fields[key];
            let field_idx = schema
                .index_map
                .get(key)
                .ok_or_else(|| format!("Field '{}' not in schema table", key))?;
            frame_data.extend_from_slice(&field_idx.to_le_bytes());
            encode_value(&mut frame_data, value);
        }

        // Write frame length + body (uncompressed) into the frames blob
        frames_body.extend_from_slice(&(frame_data.len() as u32).to_le_bytes());
        frames_body.extend_from_slice(&frame_data);

        previous = Some(record);
    }

    // ── Compress entire frames body as one block (much more effective) ──
    let final_body = if config.compress {
        compression::compress_lz4(&frames_body)?
    } else {
        frames_body
    };
    buffer.extend_from_slice(&final_body);

    // ── CRC32 footer ──
    let checksum = crc32fast::hash(&buffer);
    buffer.extend_from_slice(&checksum.to_le_bytes());

    Ok(buffer)
}

// ─── Stream Decoder ─────────────────────────────────────────────────────────

/// Check if bytes begin with the MTS1 stream magic.
pub fn is_stream_format(bytes: &[u8]) -> bool {
    bytes.len() >= 4 && bytes[0..4] == STREAM_MAGIC
}

/// Decode an MTS1 stream into a vector of fully reconstructed records.
///
/// Every record in the output is a complete `HashMap<String, MtfValue>`
/// with all fields present, regardless of whether the source frame was
/// a snapshot or delta.
pub fn decode_stream(bytes: &[u8]) -> Result<Vec<HashMap<String, MtfValue>>, String> {
    if bytes.len() < 12 {
        return Err("Stream too short".into());
    }

    // ── Verify CRC ──
    let data_len = bytes.len() - 4;
    let expected_crc = u32::from_le_bytes(bytes[data_len..].try_into().unwrap());
    let actual_crc = crc32fast::hash(&bytes[..data_len]);
    if expected_crc != actual_crc {
        return Err(format!(
            "Stream CRC mismatch: expected {:08x}, got {:08x}",
            expected_crc, actual_crc
        ));
    }

    let mut offset = 0;

    // ── Magic ──
    if &bytes[offset..offset + 4] != &STREAM_MAGIC {
        return Err("Not an MTS1 stream".into());
    }
    offset += 4;

    // ── Version ──
    let version = bytes[offset];
    if version != STREAM_VERSION {
        return Err(format!("Unsupported stream version: {}", version));
    }
    offset += 1;

    // ── Flags ──
    let flags = bytes[offset];
    let is_compressed = (flags & FLAG_LZ4) != 0;
    let has_count = (flags & FLAG_HAS_COUNT) != 0;
    offset += 1;

    // ── Record count ──
    let record_count = if has_count {
        if offset + 4 > data_len {
            return Err("Truncated record count".into());
        }
        let count = u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap()) as usize;
        offset += 4;
        Some(count)
    } else {
        None
    };

    // ── Snapshot interval ──
    if offset + 2 > data_len {
        return Err("Truncated snapshot interval".into());
    }
    let _snapshot_interval = u16::from_le_bytes([bytes[offset], bytes[offset + 1]]);
    offset += 2;

    // ── Schema table ──
    let schema = SchemaTable::decode(bytes, &mut offset)?;

    // ── Decompress entire frames body if compressed ──
    let frames_blob = if is_compressed {
        compression::decompress_lz4(&bytes[offset..data_len])?
    } else {
        bytes[offset..data_len].to_vec()
    };

    // ── Decode frames ──
    let mut records = Vec::with_capacity(record_count.unwrap_or(256));
    let mut current_state: HashMap<String, MtfValue> = HashMap::new();
    let mut fblob_offset: usize = 0;

    while fblob_offset < frames_blob.len() {
        // Frame length
        if fblob_offset + 4 > frames_blob.len() {
            break;
        }
        let frame_len = u32::from_le_bytes(
            frames_blob[fblob_offset..fblob_offset + 4]
                .try_into()
                .unwrap(),
        ) as usize;
        fblob_offset += 4;

        if fblob_offset + frame_len > frames_blob.len() {
            return Err("Truncated frame data".into());
        }

        let frame_data = &frames_blob[fblob_offset..fblob_offset + frame_len];
        fblob_offset += frame_len;

        // Parse frame
        let mut foffset = 0;

        if foffset >= frame_data.len() {
            return Err("Empty frame".into());
        }
        let frame_type = frame_data[foffset];
        foffset += 1;

        if foffset + 2 > frame_data.len() {
            return Err("Truncated frame field count".into());
        }
        let field_count =
            u16::from_le_bytes([frame_data[foffset], frame_data[foffset + 1]]) as usize;
        foffset += 2;

        // Read fields
        let mut frame_fields = HashMap::with_capacity(field_count);
        // We need an owned copy for decode_value which takes &[u8]
        let frame_owned = frame_data.to_vec();
        for _ in 0..field_count {
            if foffset + 2 > frame_owned.len() {
                return Err("Truncated field index".into());
            }
            let field_idx =
                u16::from_le_bytes([frame_owned[foffset], frame_owned[foffset + 1]]) as usize;
            foffset += 2;

            if field_idx >= schema.fields.len() {
                return Err(format!("Field index {} out of range", field_idx));
            }
            let field_name = &schema.fields[field_idx];
            let value = decode_value(&frame_owned, &mut foffset)?;
            frame_fields.insert(field_name.clone(), value);
        }

        // Apply frame to running state
        match frame_type {
            FRAME_SNAPSHOT => {
                current_state = frame_fields;
            }
            FRAME_DELTA => {
                current_state = apply_record_delta(&current_state, &frame_fields);
            }
            _ => return Err(format!("Unknown frame type: 0x{:02x}", frame_type)),
        }

        records.push(current_state.clone());
    }

    Ok(records)
}

// ─── Frame-Level Inspection ─────────────────────────────────────────────────

/// Metadata for a single frame within an MTS1 stream.
#[derive(Debug, Clone)]
pub struct FrameInfo {
    /// 1-based record index
    pub record_number: usize,
    /// Byte offset of this frame within the (decompressed) frames blob
    pub blob_offset: usize,
    /// Frame body size in bytes (excluding the 4-byte length prefix)
    pub frame_size: usize,
    /// Frame type: "snapshot" or "delta"
    pub frame_type: String,
    /// Number of fields encoded in this frame
    pub encoded_field_count: usize,
    /// The fully reconstructed record (with delta applied)
    pub record: HashMap<String, MtfValue>,
    /// Only the fields that were explicitly in this frame (for deltas, shows what changed)
    pub frame_fields: HashMap<String, MtfValue>,
}

/// Walk an MTS1 stream and return per-frame inspection data.
/// Returns (StreamInfo, Vec<FrameInfo>).
pub fn inspect_stream(bytes: &[u8]) -> Result<(StreamInfo, Vec<FrameInfo>), String> {
    if bytes.len() < 12 {
        return Err("Stream too short".into());
    }

    // CRC check
    let data_len = bytes.len() - 4;
    let expected_crc = u32::from_le_bytes(bytes[data_len..].try_into().unwrap());
    let actual_crc = crc32fast::hash(&bytes[..data_len]);
    if expected_crc != actual_crc {
        return Err(format!(
            "Stream CRC mismatch: expected {:08x}, got {:08x}",
            expected_crc, actual_crc
        ));
    }

    let mut offset = 0;

    if &bytes[offset..offset + 4] != &STREAM_MAGIC {
        return Err("Not an MTS1 stream".into());
    }
    offset += 4;

    let version = bytes[offset];
    if version != STREAM_VERSION {
        return Err(format!("Unsupported stream version: {}", version));
    }
    offset += 1;

    let flags = bytes[offset];
    let is_compressed = (flags & FLAG_LZ4) != 0;
    let has_count = (flags & FLAG_HAS_COUNT) != 0;
    offset += 1;

    let record_count = if has_count {
        let count = u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap());
        offset += 4;
        Some(count)
    } else {
        None
    };

    let snapshot_interval = u16::from_le_bytes([bytes[offset], bytes[offset + 1]]);
    offset += 2;

    let schema = SchemaTable::decode(bytes, &mut offset)?;

    let info = StreamInfo {
        version,
        compressed: is_compressed,
        record_count,
        snapshot_interval,
        schema_fields: schema.fields.clone(),
        total_bytes: bytes.len(),
    };

    // Decompress frames blob
    let frames_blob = if is_compressed {
        compression::decompress_lz4(&bytes[offset..data_len])?
    } else {
        bytes[offset..data_len].to_vec()
    };

    // Walk frames
    let mut frames = Vec::with_capacity(record_count.unwrap_or(256) as usize);
    let mut current_state: HashMap<String, MtfValue> = HashMap::new();
    let mut fblob_offset: usize = 0;
    let mut record_number: usize = 0;

    while fblob_offset < frames_blob.len() {
        if fblob_offset + 4 > frames_blob.len() {
            break;
        }
        let frame_start = fblob_offset;
        let frame_len = u32::from_le_bytes(
            frames_blob[fblob_offset..fblob_offset + 4]
                .try_into()
                .unwrap(),
        ) as usize;
        fblob_offset += 4;

        if fblob_offset + frame_len > frames_blob.len() {
            return Err("Truncated frame data".into());
        }

        let frame_data = &frames_blob[fblob_offset..fblob_offset + frame_len];
        fblob_offset += frame_len;

        let mut foffset = 0;
        if foffset >= frame_data.len() {
            return Err("Empty frame".into());
        }
        let frame_type_byte = frame_data[foffset];
        foffset += 1;

        if foffset + 2 > frame_data.len() {
            return Err("Truncated frame field count".into());
        }
        let field_count =
            u16::from_le_bytes([frame_data[foffset], frame_data[foffset + 1]]) as usize;
        foffset += 2;

        let mut frame_fields = HashMap::with_capacity(field_count);
        let frame_owned = frame_data.to_vec();
        for _ in 0..field_count {
            if foffset + 2 > frame_owned.len() {
                return Err("Truncated field index".into());
            }
            let field_idx =
                u16::from_le_bytes([frame_owned[foffset], frame_owned[foffset + 1]]) as usize;
            foffset += 2;
            if field_idx >= schema.fields.len() {
                return Err(format!("Field index {} out of range", field_idx));
            }
            let field_name = &schema.fields[field_idx];
            let value = decode_value(&frame_owned, &mut foffset)?;
            frame_fields.insert(field_name.clone(), value);
        }

        let frame_type_str = match frame_type_byte {
            FRAME_SNAPSHOT => "snapshot",
            FRAME_DELTA => "delta",
            _ => "unknown",
        };

        match frame_type_byte {
            FRAME_SNAPSHOT => {
                current_state = frame_fields.clone();
            }
            FRAME_DELTA => {
                current_state = apply_record_delta(&current_state, &frame_fields);
            }
            _ => return Err(format!("Unknown frame type: 0x{:02x}", frame_type_byte)),
        }

        record_number += 1;
        frames.push(FrameInfo {
            record_number,
            blob_offset: frame_start,
            frame_size: frame_len,
            frame_type: frame_type_str.to_string(),
            encoded_field_count: field_count,
            record: current_state.clone(),
            frame_fields,
        });
    }

    Ok((info, frames))
}

/// Return stream metadata without decoding all frames.
pub fn stream_info(bytes: &[u8]) -> Result<StreamInfo, String> {
    if bytes.len() < 12 {
        return Err("Stream too short".into());
    }

    let mut offset = 0;

    if &bytes[offset..offset + 4] != &STREAM_MAGIC {
        return Err("Not an MTS1 stream".into());
    }
    offset += 4;

    let version = bytes[offset];
    offset += 1;

    let flags = bytes[offset];
    let compressed = (flags & FLAG_LZ4) != 0;
    let has_count = (flags & FLAG_HAS_COUNT) != 0;
    offset += 1;

    let record_count = if has_count {
        let count = u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap());
        offset += 4;
        Some(count)
    } else {
        None
    };

    let snapshot_interval = u16::from_le_bytes([bytes[offset], bytes[offset + 1]]);
    offset += 2;

    let schema = SchemaTable::decode(bytes, &mut offset)?;

    Ok(StreamInfo {
        version,
        compressed,
        record_count,
        snapshot_interval,
        schema_fields: schema.fields,
        total_bytes: bytes.len(),
    })
}

/// Metadata about an MTS1 stream.
#[derive(Debug)]
pub struct StreamInfo {
    pub version: u8,
    pub compressed: bool,
    pub record_count: Option<u32>,
    pub snapshot_interval: u16,
    pub schema_fields: Vec<String>,
    pub total_bytes: usize,
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn make_record(pairs: &[(&str, MtfValue)]) -> HashMap<String, MtfValue> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect()
    }

    #[test]
    fn test_schema_table_roundtrip() {
        let records = vec![
            make_record(&[
                ("name", MtfValue::String("Alice".into())),
                ("age", MtfValue::U8(30)),
            ]),
            make_record(&[
                ("name", MtfValue::String("Bob".into())),
                ("city", MtfValue::String("NYC".into())),
            ]),
        ];

        let schema = SchemaTable::from_records(&records);
        assert_eq!(schema.fields.len(), 3); // age, city, name (sorted)

        let mut buf = Vec::new();
        schema.encode(&mut buf);

        let mut offset = 0;
        let decoded = SchemaTable::decode(&buf, &mut offset).unwrap();
        assert_eq!(decoded.fields, schema.fields);
        assert_eq!(offset, buf.len());
    }

    #[test]
    fn test_stream_roundtrip_no_delta() {
        let records = vec![
            make_record(&[("x", MtfValue::U32(1)), ("y", MtfValue::String("a".into()))]),
            make_record(&[("x", MtfValue::U32(2)), ("y", MtfValue::String("b".into()))]),
            make_record(&[("x", MtfValue::U32(3)), ("y", MtfValue::String("c".into()))]),
        ];

        // snapshot_interval = 100 → all snapshots
        let mut config = StreamConfig::default();
        config.delta.snapshot_interval = 100;

        let encoded = encode_stream(&records, &config).unwrap();
        let decoded = decode_stream(&encoded).unwrap();

        assert_eq!(decoded.len(), 3);
        assert_eq!(decoded[0].get("x"), Some(&MtfValue::U32(1)));
        assert_eq!(decoded[1].get("x"), Some(&MtfValue::U32(2)));
        assert_eq!(decoded[2].get("y"), Some(&MtfValue::String("c".into())));
    }

    #[test]
    fn test_stream_roundtrip_with_delta() {
        let records = vec![
            make_record(&[
                ("a", MtfValue::String("same".into())),
                ("b", MtfValue::U32(1)),
            ]),
            make_record(&[
                ("a", MtfValue::String("same".into())),
                ("b", MtfValue::U32(2)),
            ]),
            make_record(&[
                ("a", MtfValue::String("same".into())),
                ("b", MtfValue::U32(3)),
            ]),
        ];

        let mut config = StreamConfig::default();
        config.delta.snapshot_interval = 10;

        let encoded = encode_stream(&records, &config).unwrap();
        let decoded = decode_stream(&encoded).unwrap();

        assert_eq!(decoded.len(), 3);
        // All records should have both fields fully reconstructed
        for (i, rec) in decoded.iter().enumerate() {
            assert_eq!(rec.get("a"), Some(&MtfValue::String("same".into())));
            assert_eq!(rec.get("b"), Some(&MtfValue::U32((i + 1) as u32)));
        }
    }

    #[test]
    fn test_stream_with_compression() {
        let records = vec![
            make_record(&[("data", MtfValue::String("hello world hello world".into()))]),
            make_record(&[("data", MtfValue::String("hello world hello world".into()))]),
        ];

        let mut config = StreamConfig::default();
        config.compress = true;

        let encoded = encode_stream(&records, &config).unwrap();
        assert!(is_stream_format(&encoded));

        let decoded = decode_stream(&encoded).unwrap();
        assert_eq!(decoded.len(), 2);
        assert_eq!(
            decoded[0].get("data"),
            Some(&MtfValue::String("hello world hello world".into()))
        );
    }

    #[test]
    fn test_stream_snapshot_interval() {
        // Create 25 records; with snapshot_interval=5, records 0,5,10,15,20 are snapshots
        let mut records = Vec::new();
        for i in 0..25u32 {
            records.push(make_record(&[
                ("seq", MtfValue::U32(i)),
                ("fixed", MtfValue::String("constant".into())),
            ]));
        }

        let mut config = StreamConfig::default();
        config.delta.snapshot_interval = 5;

        let encoded = encode_stream(&records, &config).unwrap();
        let decoded = decode_stream(&encoded).unwrap();

        assert_eq!(decoded.len(), 25);
        for (i, rec) in decoded.iter().enumerate() {
            assert_eq!(rec.get("seq"), Some(&MtfValue::U32(i as u32)));
            assert_eq!(rec.get("fixed"), Some(&MtfValue::String("constant".into())));
        }
    }

    #[test]
    fn test_stream_delta_size_savings() {
        // Records with one changing and one constant field
        let mut records = Vec::new();
        for i in 0..100u32 {
            records.push(make_record(&[
                ("counter", MtfValue::U32(i)),
                ("label", MtfValue::String("unchanged-value".into())),
            ]));
        }

        // All snapshots (interval = 1 → every record is a full snapshot)
        let mut all_snap_config = StreamConfig::default();
        all_snap_config.delta.snapshot_interval = 1;
        all_snap_config.delta.max_chain_length = 1;
        let all_snap = encode_stream(&records, &all_snap_config).unwrap();

        // With delta (interval = 50 → mostly deltas)
        let mut delta_config = StreamConfig::default();
        delta_config.delta.snapshot_interval = 50;
        delta_config.delta.max_chain_length = 50;
        let with_delta = encode_stream(&records, &delta_config).unwrap();

        // Delta stream should be smaller
        assert!(
            with_delta.len() < all_snap.len(),
            "Delta stream ({}) should be smaller than all-snapshot stream ({})",
            with_delta.len(),
            all_snap.len()
        );
    }

    #[test]
    fn test_is_stream_format() {
        assert!(is_stream_format(b"MTS1rest of data"));
        assert!(!is_stream_format(b"\x01\x00rest"));
        assert!(!is_stream_format(b"MT"));
    }

    #[test]
    fn test_stream_info() {
        let records = vec![make_record(&[
            ("x", MtfValue::U32(1)),
            ("y", MtfValue::U32(2)),
        ])];
        let config = StreamConfig::default();
        let encoded = encode_stream(&records, &config).unwrap();

        let info = stream_info(&encoded).unwrap();
        assert_eq!(info.version, 0x01);
        assert_eq!(info.record_count, Some(1));
        assert_eq!(info.schema_fields.len(), 2);
        assert!(info.schema_fields.contains(&"x".to_string()));
        assert!(info.schema_fields.contains(&"y".to_string()));
    }

    #[test]
    fn test_empty_records() {
        let records: Vec<HashMap<String, MtfValue>> = vec![];
        let result = encode_stream(&records, &StreamConfig::default());
        assert!(result.is_err());
    }

    #[test]
    fn test_nested_values_in_stream() {
        let nested = MtfValue::Object({
            let mut m = HashMap::new();
            m.insert("inner".into(), MtfValue::String("deep".into()));
            m
        });
        let records = vec![
            make_record(&[("flat", MtfValue::U32(1)), ("nested", nested.clone())]),
            make_record(&[("flat", MtfValue::U32(2)), ("nested", nested.clone())]),
        ];

        let config = StreamConfig::default();
        let encoded = encode_stream(&records, &config).unwrap();
        let decoded = decode_stream(&encoded).unwrap();

        assert_eq!(decoded.len(), 2);
        assert_eq!(decoded[1].get("flat"), Some(&MtfValue::U32(2)));
        // Nested object should round-trip
        if let Some(MtfValue::Object(obj)) = decoded[0].get("nested") {
            assert_eq!(obj.get("inner"), Some(&MtfValue::String("deep".into())));
        } else {
            panic!("Expected nested object");
        }
    }
}
