//! Binary `WURDATP\0` table pack encoder and decoder.
//!
//! Wire layout (little-endian integers, matching `WURDARP\0` and `WURDAPK\0`):
//! - Bytes `0..8`: magic `b"WURDATP\0"`
//! - Bytes `8..10`: `format_major` (`u16` LE, currently `1`)
//! - Bytes `10..12`: `format_minor` (`u16` LE, currently `2`; `0` omits `name_rules` and `runic_text`; `1` omits `runic_text`)
//! - Bytes `12..14`: `content_version_len` (`u16` LE, > 0)
//! - Bytes `14..14 + content_version_len`: `content_version` UTF-8 bytes
//! - Next 32 bytes: SHA-256 digest of `payload`
//! - Next 4 bytes: `payload_len` (`u32` LE, capped at `MAX_PAYLOAD_LEN`)
//! - Remaining bytes: `postcard`-encoded `TablePackPayload`

use std::collections::BTreeMap;

use serde::Deserialize;
#[cfg(test)]
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::error::MorphError;
use crate::rules::JunctionRule;
use crate::tables::{
    AcceptedDifference, ClassInfo, ClassSlot, Ending, LanguageTable, NameRules, StemRule,
    TablePackPayload,
};
use crate::tags::{Gender, PartOfSpeech, Slot, TagSet};

#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize))]
struct EndingV1_1 {
    text: String,
    source: Option<String>,
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize))]
struct ClassSlotV1_1 {
    slot: Slot,
    endings: Vec<EndingV1_1>,
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize))]
struct ClassInfoV1_1 {
    id: String,
    pos: PartOfSpeech,
    gender: Option<Gender>,
    lemma_ending: Option<String>,
    subclasses: Vec<String>,
    stem: StemRule,
    rules: Vec<String>,
    source: String,
    slots: Vec<ClassSlotV1_1>,
}

impl From<ClassInfoV1_1> for ClassInfo {
    fn from(v: ClassInfoV1_1) -> Self {
        Self {
            id: v.id,
            pos: v.pos,
            gender: v.gender,
            lemma_ending: v.lemma_ending,
            subclasses: v.subclasses,
            stem: v.stem,
            rules: v.rules,
            source: v.source,
            slots: v
                .slots
                .into_iter()
                .map(|cs| ClassSlot {
                    slot: cs.slot,
                    endings: cs
                        .endings
                        .into_iter()
                        .map(|e| Ending {
                            text: e.text,
                            runic_text: None,
                            source: e.source,
                        })
                        .collect(),
                })
                .collect(),
        }
    }
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize))]
struct LanguageTableV1_0 {
    language: String,
    classes: Vec<ClassInfoV1_1>,
    rule_classes: BTreeMap<String, Vec<String>>,
    rules: Vec<JunctionRule>,
    accepted: Vec<AcceptedDifference>,
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize))]
struct TablePackPayloadV1_0 {
    format_version: u16,
    tags: TagSet,
    languages: Vec<LanguageTableV1_0>,
}

impl From<TablePackPayloadV1_0> for TablePackPayload {
    fn from(v0: TablePackPayloadV1_0) -> Self {
        Self {
            format_version: v0.format_version,
            tags: v0.tags,
            languages: v0
                .languages
                .into_iter()
                .map(|l| LanguageTable {
                    language: l.language,
                    classes: l.classes.into_iter().map(Into::into).collect(),
                    rule_classes: l.rule_classes,
                    rules: l.rules,
                    accepted: l.accepted,
                    name_rules: NameRules::default(),
                })
                .collect(),
        }
    }
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize))]
struct LanguageTableV1_1 {
    language: String,
    classes: Vec<ClassInfoV1_1>,
    rule_classes: BTreeMap<String, Vec<String>>,
    rules: Vec<JunctionRule>,
    accepted: Vec<AcceptedDifference>,
    name_rules: NameRules,
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize))]
struct TablePackPayloadV1_1 {
    format_version: u16,
    tags: TagSet,
    languages: Vec<LanguageTableV1_1>,
}

impl From<TablePackPayloadV1_1> for TablePackPayload {
    fn from(v1: TablePackPayloadV1_1) -> Self {
        Self {
            format_version: v1.format_version,
            tags: v1.tags,
            languages: v1
                .languages
                .into_iter()
                .map(|l| LanguageTable {
                    language: l.language,
                    classes: l.classes.into_iter().map(Into::into).collect(),
                    rule_classes: l.rule_classes,
                    rules: l.rules,
                    accepted: l.accepted,
                    name_rules: l.name_rules,
                })
                .collect(),
        }
    }
}

/// 8-byte file magic identifying a compiled Wurda table pack.
pub const MAGIC: &[u8; 8] = b"WURDATP\0";

/// Current supported binary table pack major format version.
pub const FORMAT_MAJOR: u16 = 1;

/// Current binary table pack minor format version.
pub const FORMAT_MINOR: u16 = 2;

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
    let minor = u16::from_le_bytes([bytes[10], bytes[11]]);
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

    let payload: TablePackPayload = match minor {
        0 => {
            let v0: TablePackPayloadV1_0 =
                postcard::from_bytes(payload_bytes).map_err(|err| MorphError::TablePack {
                    detail: format!("postcard decode failure (v1.0): {err}"),
                })?;
            v0.into()
        }
        1 => {
            let v1: TablePackPayloadV1_1 =
                postcard::from_bytes(payload_bytes).map_err(|err| MorphError::TablePack {
                    detail: format!("postcard decode failure (v1.1): {err}"),
                })?;
            v1.into()
        }
        _ => postcard::from_bytes(payload_bytes).map_err(|err| MorphError::TablePack {
            detail: format!("postcard decode failure: {err}"),
        })?,
    };
    if let Err((field, msg)) = payload.validate() {
        return Err(MorphError::TablePack {
            detail: format!("field `{field}`: {msg}"),
        });
    }

    Ok((version, payload))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strip_runic(classes: &[ClassInfo]) -> Vec<ClassInfoV1_1> {
        classes
            .iter()
            .map(|c| ClassInfoV1_1 {
                id: c.id.clone(),
                pos: c.pos,
                gender: c.gender,
                lemma_ending: c.lemma_ending.clone(),
                subclasses: c.subclasses.clone(),
                stem: c.stem.clone(),
                rules: c.rules.clone(),
                source: c.source.clone(),
                slots: c
                    .slots
                    .iter()
                    .map(|cs| ClassSlotV1_1 {
                        slot: cs.slot.clone(),
                        endings: cs
                            .endings
                            .iter()
                            .map(|e| EndingV1_1 {
                                text: e.text.clone(),
                                source: e.source.clone(),
                            })
                            .collect(),
                    })
                    .collect(),
            })
            .collect()
    }

    #[test]
    fn decodes_minor_0_pack_with_empty_name_rules_and_no_runic_text() {
        let builtin = crate::Morphology::builtin();
        let (_, payload) = decode_table_pack(crate::BUILTIN_PACK).expect("decode builtin");
        let v0 = TablePackPayloadV1_0 {
            format_version: payload.format_version,
            tags: payload.tags.clone(),
            languages: payload
                .languages
                .iter()
                .map(|l| LanguageTableV1_0 {
                    language: l.language.clone(),
                    classes: strip_runic(&l.classes),
                    rule_classes: l.rule_classes.clone(),
                    rules: l.rules.clone(),
                    accepted: l.accepted.clone(),
                })
                .collect(),
        };
        let encoded_payload = postcard::to_allocvec(&v0).expect("encode v1.0 payload");
        let version = builtin.table_pack_version().as_bytes();
        let digest: [u8; 32] = Sha256::digest(&encoded_payload).into();
        let mut pack = Vec::new();
        pack.extend_from_slice(MAGIC);
        pack.extend_from_slice(&FORMAT_MAJOR.to_le_bytes());
        pack.extend_from_slice(&0u16.to_le_bytes());
        pack.extend_from_slice(&(version.len() as u16).to_le_bytes());
        pack.extend_from_slice(version);
        pack.extend_from_slice(&digest);
        pack.extend_from_slice(&(encoded_payload.len() as u32).to_le_bytes());
        pack.extend_from_slice(&encoded_payload);

        let loaded = crate::Morphology::from_table_pack(&pack).expect("load v1.0 pack");
        let rules = loaded.name_rules("gem-pro").expect("name_rules");
        assert!(rules.first_element_rules.is_empty());
        assert!(rules.female_rules.is_empty());
        let non_a = loaded.class("non", "noun.a.m").expect("non noun.a.m");
        assert!(
            non_a
                .slots
                .iter()
                .flat_map(|s| &s.endings)
                .all(|e| e.runic_text.is_none())
        );
    }

    #[test]
    fn decodes_minor_1_pack_with_name_rules_and_no_runic_text() {
        let builtin = crate::Morphology::builtin();
        let (_, payload) = decode_table_pack(crate::BUILTIN_PACK).expect("decode builtin");
        let v1 = TablePackPayloadV1_1 {
            format_version: payload.format_version,
            tags: payload.tags.clone(),
            languages: payload
                .languages
                .iter()
                .map(|l| LanguageTableV1_1 {
                    language: l.language.clone(),
                    classes: strip_runic(&l.classes),
                    rule_classes: l.rule_classes.clone(),
                    rules: l.rules.clone(),
                    accepted: l.accepted.clone(),
                    name_rules: l.name_rules.clone(),
                })
                .collect(),
        };
        let encoded_payload = postcard::to_allocvec(&v1).expect("encode v1.1 payload");
        let version = builtin.table_pack_version().as_bytes();
        let digest: [u8; 32] = Sha256::digest(&encoded_payload).into();
        let mut pack = Vec::new();
        pack.extend_from_slice(MAGIC);
        pack.extend_from_slice(&FORMAT_MAJOR.to_le_bytes());
        pack.extend_from_slice(&1u16.to_le_bytes());
        pack.extend_from_slice(&(version.len() as u16).to_le_bytes());
        pack.extend_from_slice(version);
        pack.extend_from_slice(&digest);
        pack.extend_from_slice(&(encoded_payload.len() as u32).to_le_bytes());
        pack.extend_from_slice(&encoded_payload);

        let loaded = crate::Morphology::from_table_pack(&pack).expect("load v1.1 pack");
        assert!(
            !loaded
                .name_rules("gem-pro")
                .expect("name_rules")
                .first_element_rules
                .is_empty()
        );
        let non_a = loaded.class("non", "noun.a.m").expect("non noun.a.m");
        assert!(
            non_a
                .slots
                .iter()
                .flat_map(|s| &s.endings)
                .all(|e| e.runic_text.is_none())
        );
    }
}
