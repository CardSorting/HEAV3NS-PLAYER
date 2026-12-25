// [LAYER: PLUMBING]
//! Sovereign binary-only WAL frame codec (`HPLR\x01`, CRC32-sealed) aligned with HEAV3NS-FLOW's
//! zero-plain-JSON-on-disk invariant and 4-case strict crash recovery semantics.
//!
//! Frame layout (little-endian):
//!   [0..4]   magic = b"HPLR"
//!   [4]      version = 0x01
//!   [5]      flags = 0x00 (reserved)
//!   [6..8]   kind: u16
//!   [8..16]  seq: u64
//!   [16..24] timestamp_ms: u64
//!   [24..28] payload_len: u32 (bounded <= MAX_FRAME_PAYLOAD_BYTES)
//!   [28..32] crc32: u32 over header[0..28] || payload
//!   [32..]   payload bytes (binary-encoded record)

use crate::plumbing::crc32::crc32_ieee;

pub const WAL_MAGIC: [u8; 4] = *b"HPLR";
pub const WAL_VERSION: u8 = 0x01;
pub const WAL_HEADER_LEN: usize = 32;
pub const MAX_FRAME_PAYLOAD_BYTES: usize = 4 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawWalFrame {
    pub kind: u16,
    pub seq: u64,
    pub timestamp_ms: u64,
    pub payload: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WalReplayOutcome {
    Clean {
        frames: Vec<RawWalFrame>,
        valid_bytes: usize,
    },
    TornTailRecovered {
        frames: Vec<RawWalFrame>,
        valid_bytes: usize,
        dropped_tail_bytes: usize,
    },
    CorruptMidStream {
        offset: usize,
        reason: String,
    },
}

/// Encodes one CRC32-sealed binary `HPLR\x01` frame.
pub fn encode_wal_frame(kind: u16, seq: u64, timestamp_ms: u64, payload: &[u8]) -> Result<Vec<u8>, String> {
    if payload.len() > MAX_FRAME_PAYLOAD_BYTES {
        return Err(format!(
            "WAL_FRAME_TOO_LARGE: {} bytes exceeds cap {}",
            payload.len(),
            MAX_FRAME_PAYLOAD_BYTES
        ));
    }
    let mut buf = Vec::with_capacity(WAL_HEADER_LEN + payload.len());
    buf.extend_from_slice(&WAL_MAGIC);
    buf.push(WAL_VERSION);
    buf.push(0);
    buf.extend_from_slice(&kind.to_le_bytes());
    buf.extend_from_slice(&seq.to_le_bytes());
    buf.extend_from_slice(&timestamp_ms.to_le_bytes());
    buf.extend_from_slice(&(payload.len() as u32).to_le_bytes());

    let mut crc_input = Vec::with_capacity(28 + payload.len());
    crc_input.extend_from_slice(&buf[..28]);
    crc_input.extend_from_slice(payload);
    let checksum = crc32_ieee(&crc_input);
    buf.extend_from_slice(&checksum.to_le_bytes());
    buf.extend_from_slice(payload);
    Ok(buf)
}

/// Decodes a WAL byte stream with 4-case strict crash recovery:
/// 1. All frames valid -> `Clean`
/// 2. Truncated header or payload at EOF -> `TornTailRecovered` (safe snip)
/// 3. Bad checksum on the final frame (power cut mid-write) -> `TornTailRecovered`
/// 4. Bad magic/version or bad checksum followed by more valid data -> `CorruptMidStream` (fail closed!)
pub fn decode_wal_stream(bytes: &[u8]) -> WalReplayOutcome {
    let mut frames = Vec::new();
    let mut offset = 0usize;

    while offset < bytes.len() {
        let remaining = bytes.len() - offset;
        if remaining < WAL_HEADER_LEN {
            // Torn header at EOF — safe tail snip
            return WalReplayOutcome::TornTailRecovered {
                frames,
                valid_bytes: offset,
                dropped_tail_bytes: remaining,
            };
        }

        let hdr = &bytes[offset..offset + WAL_HEADER_LEN];
        if hdr[0..4] != WAL_MAGIC {
            // If we have not seen any frames yet or there are bytes after a single header, fail closed
            return WalReplayOutcome::CorruptMidStream {
                offset,
                reason: "WAL_BAD_MAGIC".to_string(),
            };
        }
        if hdr[4] != WAL_VERSION {
            return WalReplayOutcome::CorruptMidStream {
                offset,
                reason: format!("WAL_UNSUPPORTED_VERSION: {}", hdr[4]),
            };
        }

        let kind = u16::from_le_bytes([hdr[6], hdr[7]]);
        let seq = u64::from_le_bytes([
            hdr[8], hdr[9], hdr[10], hdr[11], hdr[12], hdr[13], hdr[14], hdr[15],
        ]);
        let timestamp_ms = u64::from_le_bytes([
            hdr[16], hdr[17], hdr[18], hdr[19], hdr[20], hdr[21], hdr[22], hdr[23],
        ]);
        let payload_len = u32::from_le_bytes([hdr[24], hdr[25], hdr[26], hdr[27]]) as usize;
        let expected_crc = u32::from_le_bytes([hdr[28], hdr[29], hdr[30], hdr[31]]);

        if payload_len > MAX_FRAME_PAYLOAD_BYTES {
            return WalReplayOutcome::CorruptMidStream {
                offset,
                reason: format!("WAL_PAYLOAD_LEN_OVERFLOW: {payload_len}"),
            };
        }

        let frame_end = offset.saturating_add(WAL_HEADER_LEN).saturating_add(payload_len);
        if frame_end > bytes.len() {
            // Truncated payload at EOF — torn tail recovery
            return WalReplayOutcome::TornTailRecovered {
                frames,
                valid_bytes: offset,
                dropped_tail_bytes: bytes.len() - offset,
            };
        }

        let payload = &bytes[offset + WAL_HEADER_LEN..frame_end];
        let mut crc_input = Vec::with_capacity(28 + payload.len());
        crc_input.extend_from_slice(&hdr[..28]);
        crc_input.extend_from_slice(payload);
        let actual_crc = crc32_ieee(&crc_input);

        if actual_crc != expected_crc {
            // Is this the very last frame in the file (possible torn flush at tail) or mid-stream corruption?
            if frame_end == bytes.len() {
                return WalReplayOutcome::TornTailRecovered {
                    frames,
                    valid_bytes: offset,
                    dropped_tail_bytes: bytes.len() - offset,
                };
            }
            return WalReplayOutcome::CorruptMidStream {
                offset,
                reason: format!(
                    "WAL_CRC_MISMATCH: expected={expected_crc:#010x} actual={actual_crc:#010x}"
                ),
            };
        }

        frames.push(RawWalFrame {
            kind,
            seq,
            timestamp_ms,
            payload: payload.to_vec(),
        });
        offset = frame_end;
    }

    WalReplayOutcome::Clean {
        frames,
        valid_bytes: offset,
    }
}
