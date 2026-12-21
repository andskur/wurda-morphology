//! Binary `WURDATP\0` table pack encoder and decoder.
//!
//! Wire layout (little-endian integers, matching `WURDARP\0` and `WURDAPK\0`):
//! - Bytes `0..8`: magic `b"WURDATP\0"`
//! - Bytes `8..10`: `format_major` (`u16` LE, currently `1`)
//! - Bytes `10..12`: `format_minor` (`u16` LE, currently `0`)
//! - Bytes `12..14`: `content_version_len` (`u16` LE, > 0)
//! - Bytes `14..14 + content_version_len`: `content_version` UTF-8 bytes
//! - Next 32 bytes: SHA-256 digest of `payload`
//! - Next 4 bytes: `payload_len` (`u32` LE, capped at `MAX_PAYLOAD_LEN`)
//! - Remaining bytes: `postcard`-encoded `TablePackPayload`

use sha2::{Digest, Sha256};

use crate::error::MorphError;
use crate::tables::TablePackPayload;

/// 8-byte file magic identifying a compiled Wurda table pack.
pub const MAGIC: &[u8; 8] = b"WURDATP\0";

/// Current supported binary table pack major format version.
pub const FORMAT_MAJOR: u16 = 1;

/// Current binary table pack minor format version.
pub const FORMAT_MINOR: u16 = 1;

/// Maximum accepted payload size (16 MiB) to guard against malformed length headers.
pub const MAX_PAYLOAD_LEN: usize = 16 * 1024 * 1024;

/// Minimum header length in bytes: magic(8) + major(2) + minor(2) + ver_len(2) + sha256(32) + payload_len(4).
const MIN_HEADER_LEN: usize = 8 + 2 + 2 + 2 + 32 + 4;

/// Encodes a validated payload into a `WURDATP\0` binary table pack.
pub fn encode_table_pack(version: &str, payload: &TablePackPayload) -> Result<Vec<u8>, MorphError> {
    if version.is_empty() {
        return Err(MorphError::TablePack {
            detail: "field `version`: table pack version must not be empty".to_string(),
        });
    }
    let version_bytes = version.as_bytes();
    let version_len = u16::try_from(version_bytes.len()).map_err(|_| MorphError::TablePack {
        detail: "field `version`: table pack version exceeds 65535 bytes".to_string(),
    })?;

    if let Err((field, msg)) = payload.validate() {
        return Err(MorphError::TablePack {
            detail: format!("field `{field}`: {msg}"),
        });
    }

    let encoded_payload = postcard::to_allocvec(payload).map_err(|err| MorphError::TablePack {
        detail: format!("postcard encode failure: {err}"),
    })?;
    if encoded_payload.len() > MAX_PAYLOAD_LEN {
        return Err(MorphError::TablePack {
            detail: format!(
                "encoded payload size {} exceeds limit {MAX_PAYLOAD_LEN}",
                encoded_payload.len()
            ),
        });
    }
    let payload_len = u32::try_from(encoded_payload.len()).map_err(|_| MorphError::TablePack {
        detail: "encoded payload exceeds 4 GiB".to_string(),
    })?;
    let digest: [u8; 32] = Sha256::digest(&encoded_payload).into();

    let mut out = Vec::with_capacity(MIN_HEADER_LEN + version_bytes.len() + encoded_payload.len());
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&FORMAT_MAJOR.to_le_bytes());
    out.extend_from_slice(&FORMAT_MINOR.to_le_bytes());
    out.extend_from_slice(&version_len.to_le_bytes());
    out.extend_from_slice(version_bytes);
    out.extend_from_slice(&digest);
    out.extend_from_slice(&payload_len.to_le_bytes());
    out.extend_from_slice(&encoded_payload);
    Ok(out)
}

/// Decodes, verifies, and validates a `WURDATP\0` binary table pack from bytes.
pub fn decode_table_pack(bytes: &[u8]) -> Result<(String, TablePackPayload), MorphError> {
    if bytes.len() < MIN_HEADER_LEN {
        return Err(MorphError::TablePack {
            detail: format!(
                "truncated header: expected at least {MIN_HEADER_LEN} bytes, got {}",
                bytes.len()
            ),
        });
    }
    if &bytes[..8] != MAGIC {
        return Err(MorphError::TablePack {
            detail: "bad magic: expected WURDATP\\0".to_string(),
        });
    }

    let major = u16::from_le_bytes([bytes[8], bytes[9]]);
    let _minor = u16::from_le_bytes([bytes[10], bytes[11]]);
    if major != FORMAT_MAJOR {
        return Err(MorphError::TablePack {
            detail: format!("unsupported format major version {major} (expected {FORMAT_MAJOR})"),
        });
    }

    let version_len = usize::from(u16::from_le_bytes([bytes[12], bytes[13]]));
    if version_len == 0 {
        return Err(MorphError::TablePack {
            detail: "field `version`: table pack version must not be empty".to_string(),
        });
    }
    let version_end = 14 + version_len;
    if bytes.len() < version_end + 32 + 4 {
        return Err(MorphError::TablePack {
            detail: "truncated table pack header after version".to_string(),
        });
    }

    let version = core::str::from_utf8(&bytes[14..version_end])
        .map_err(|err| MorphError::TablePack {
            detail: format!("field `version`: invalid UTF-8: {err}"),
        })?
        .to_string();

    let hash_end = version_end + 32;
    let expected_hash = &bytes[version_end..hash_end];

    let payload_len = usize::try_from(u32::from_le_bytes([
        bytes[hash_end],
        bytes[hash_end + 1],
        bytes[hash_end + 2],
        bytes[hash_end + 3],
    ]))
    .map_err(|_| MorphError::TablePack {
        detail: "payload length overflows platform pointer width".to_string(),
    })?;
    if payload_len > MAX_PAYLOAD_LEN {
        return Err(MorphError::TablePack {
            detail: format!("payload length {payload_len} exceeds limit {MAX_PAYLOAD_LEN}"),
        });
    }

    let payload_start = hash_end + 4;
    let payload_bytes = &bytes[payload_start..];
    if payload_bytes.len() != payload_len {
        return Err(MorphError::TablePack {
            detail: format!(
                "payload length mismatch: header declares {payload_len} bytes, found {}",
                payload_bytes.len()
            ),
        });
    }

    let actual_hash: [u8; 32] = Sha256::digest(payload_bytes).into();
    if actual_hash.as_slice() != expected_hash {
        return Err(MorphError::TablePack {
            detail: "SHA-256 hash mismatch on table pack payload".to_string(),
        });
    }

    let payload: TablePackPayload =
        postcard::from_bytes(payload_bytes).map_err(|err| MorphError::TablePack {
            detail: format!("postcard decode failure: {err}"),
        })?;
    if let Err((field, msg)) = payload.validate() {
        return Err(MorphError::TablePack {
            detail: format!("field `{field}`: {msg}"),
        });
    }

    Ok((version, payload))
}
