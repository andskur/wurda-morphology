use std::collections::BTreeMap;

use serde::Deserialize;
use unicode_normalization::UnicodeNormalization;

use crate::rules::{JunctionRule, RuleAction, RuleMode};
use crate::tablepack::encode_table_pack;
use crate::tables::{
    AcceptedDifference, ClassInfo, ClassSlot, LanguageTable, StemRule, TablePackPayload,
};
use crate::tags::{Feature, FeatureDef, Gender, PartOfSpeech, Slot, TagSet, Value, ValueDef};

/// Error produced when compiling TOML sources into a `WURDATP\0` table pack.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompileError {
    pub file: String,
    pub field: String,
    pub message: String,
}

impl CompileError {
    pub fn new(
        file: impl Into<String>,
        field: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            file: file.into(),
            field: field.into(),
            message: message.into(),
        }
    }
}

/// Raw TOML inputs for one language directory.
pub struct LanguageSources<'a> {
    pub language: &'a str,
    pub tables: &'a [(&'a str, &'a str)],
    pub rules_file: (&'a str, &'a str),
    pub accepted_file: (&'a str, &'a str),
}

#[derive(Deserialize)]
struct RawTagsFile {
    format_version: u16,
    #[serde(default)]
    ignored_wiktionary_tags: Vec<String>,
    feature: Vec<RawFeature>,
    slot_order: BTreeMap<String, Vec<String>>,
}

#[derive(Deserialize)]
struct RawFeature {
    id: String,
    #[serde(default)]
    local: bool,
    value: Vec<RawValue>,
}

#[derive(Deserialize)]
struct RawValue {
    id: String,
    wiktionary: Vec<String>,
}

#[derive(Deserialize)]
struct RawRulesFile {
    format_version: u16,
    language: String,
    rule: Vec<RawRule>,
}

#[derive(Deserialize)]
struct RawRule {
    id: String,
    description: Option<String>,
    #[serde(rename = "match")]
    match_pattern: String,
    #[serde(default)]
    left_context: String,
    #[serde(default)]
    right_context: String,
    action: RawRuleAction,
    mode: RuleMode,
    sources: Vec<String>,
    examples: Vec<String>,
}

#[derive(Deserialize)]
struct RawRuleAction {
    replace: String,
}

#[derive(Deserialize)]
struct RawTableFile {
    format_version: u16,
    language: String,
    class: Vec<RawClass>,
}

#[derive(Deserialize)]
struct RawClass {
    id: String,
    pos: String,
    gender: Option<String>,
    lemma_ending: Option<String>,
    stem: RawStemRule,
    #[serde(default)]
    rules: Vec<String>,
    source: String,
    #[serde(default)]
    slots: BTreeMap<String, Vec<String>>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum RawStemRule {
    Strip { strip: String },
    StripAny { strip_any: Vec<String> },
    PrincipalParts { principal_parts: u8 },
    FullOverride { full_override: bool },
}

#[derive(Deserialize)]
struct RawAcceptedFile {
    format_version: u16,
    language: String,
    accepted: Vec<RawAccepted>,
}

#[derive(Deserialize)]
struct RawAccepted {
    entry_id: String,
    slot: String,
    wurda_forms: Vec<String>,
    wiktionary_forms: Vec<String>,
    reason: String,
    reviewer: String,
    date: String,
}

fn nfc(s: &str) -> String {
    s.nfc().collect()
}

fn parse_tags(file: &str, src: &str) -> Result<TagSet, CompileError> {
    let raw: RawTagsFile =
        toml::from_str(src).map_err(|e| CompileError::new(file, "toml", e.to_string()))?;
    if raw.format_version != 1 {
        return Err(CompileError::new(
            file,
            "format_version",
            format!("unsupported format_version {}", raw.format_version),
        ));
    }

    let mut features = Vec::with_capacity(raw.feature.len());
    for (fi, f) in raw.feature.into_iter().enumerate() {
        let feat = Feature::parse(&f.id).ok_or_else(|| {
            CompileError::new(
                file,
                format!("feature[{fi}].id"),
                format!("unknown feature '{}'", f.id),
            )
        })?;
        let mut values = Vec::with_capacity(f.value.len());
        for (vi, v) in f.value.into_iter().enumerate() {
            let val = Value::parse_for(feat, &v.id).ok_or_else(|| {
                CompileError::new(
                    file,
                    format!("feature[{fi}].value[{vi}].id"),
                    format!("invalid value '{}' for feature '{}'", v.id, feat.as_str()),
                )
            })?;
            values.push(ValueDef {
                id: val,
                wiktionary: v.wiktionary.into_iter().map(|w| nfc(&w)).collect(),
            });
        }
        features.push(FeatureDef {
            id: feat,
            local: f.local,
            values,
        });
    }

    let mut slot_order = BTreeMap::new();
    for (pos_key, raw_slots) in raw.slot_order {
        let pos = PartOfSpeech::parse(&pos_key).ok_or_else(|| {
            CompileError::new(
                file,
                format!("slot_order.{pos_key}"),
                format!("unknown part of speech '{pos_key}'"),
            )
        })?;
        let mut parsed_slots = Vec::with_capacity(raw_slots.len());
        for (si, raw_slot) in raw_slots.into_iter().enumerate() {
            let slot = Slot::parse(&raw_slot).map_err(|msg| {
                CompileError::new(file, format!("slot_order.{pos_key}[{si}]"), msg)
            })?;
            if slot.to_string() != raw_slot {
                return Err(CompileError::new(
                    file,
                    format!("slot_order.{pos_key}[{si}]"),
                    format!("slot '{raw_slot}' must be in canonical UD order '{slot}'"),
                ));
            }
            parsed_slots.push(slot);
        }
        slot_order.insert(pos, parsed_slots);
    }

    let tag_set = TagSet {
        format_version: raw.format_version,
        ignored_wiktionary_tags: raw
            .ignored_wiktionary_tags
            .into_iter()
            .map(|t| nfc(&t))
            .collect(),
        features,
        slot_order,
    };
    tag_set
        .validate("tags")
        .map_err(|(field, msg)| CompileError::new(file, field, msg))?;
    Ok(tag_set)
}

fn parse_rules(
    file: &str,
    expected_lang: &str,
    src: &str,
) -> Result<Vec<JunctionRule>, CompileError> {
    let raw: RawRulesFile =
        toml::from_str(src).map_err(|e| CompileError::new(file, "toml", e.to_string()))?;
    if raw.format_version != 1 {
        return Err(CompileError::new(
            file,
            "format_version",
            format!("unsupported format_version {}", raw.format_version),
        ));
    }
    if raw.language != expected_lang {
        return Err(CompileError::new(
            file,
            "language",
            format!(
                "language '{}' does not match directory language '{expected_lang}'",
                raw.language
            ),
        ));
    }
    let mut rules = Vec::with_capacity(raw.rule.len());
    for (ri, r) in raw.rule.into_iter().enumerate() {
        let rule = JunctionRule {
            id: nfc(&r.id),
            description: r.description.map(|d| nfc(&d)),
            match_pattern: nfc(&r.match_pattern),
            left_context: nfc(&r.left_context),
            right_context: nfc(&r.right_context),
            action: RuleAction::Replace {
                replace: nfc(&r.action.replace),
            },
            mode: r.mode,
            sources: r.sources.into_iter().map(|s| nfc(&s)).collect(),
            examples: r.examples.into_iter().map(|e| nfc(&e)).collect(),
        };
        rule.validate(&format!("rule[{ri}]"))
            .map_err(|(field, msg)| CompileError::new(file, field, msg))?;
        rules.push(rule);
    }
    Ok(rules)
}

fn parse_table_file(
    file: &str,
    expected_lang: &str,
    src: &str,
    tags: &TagSet,
) -> Result<Vec<ClassInfo>, CompileError> {
    let raw: RawTableFile =
        toml::from_str(src).map_err(|e| CompileError::new(file, "toml", e.to_string()))?;
    if raw.format_version != 1 {
        return Err(CompileError::new(
            file,
            "format_version",
            format!("unsupported format_version {}", raw.format_version),
        ));
    }
    if raw.language != expected_lang {
        return Err(CompileError::new(
            file,
            "language",
            format!(
                "language '{}' does not match directory language '{expected_lang}'",
                raw.language
            ),
        ));
    }

    let mut classes = Vec::with_capacity(raw.class.len());
    for (ci, c) in raw.class.into_iter().enumerate() {
        let pos = PartOfSpeech::parse(&c.pos).ok_or_else(|| {
            CompileError::new(
                file,
                format!("class[{ci}].pos"),
                format!("unknown part of speech '{}'", c.pos),
            )
        })?;
        let gender = match c.gender {
            Some(ref g) => Some(Gender::parse(g).ok_or_else(|| {
                CompileError::new(
                    file,
                    format!("class[{ci}].gender"),
                    format!("unknown gender '{g}'"),
                )
            })?),
            None => None,
        };
        let stem = match c.stem {
            RawStemRule::Strip { strip } => StemRule::Strip { strip: nfc(&strip) },
            RawStemRule::StripAny { strip_any } => StemRule::StripAny {
                strip_any: strip_any.into_iter().map(|s| nfc(&s)).collect(),
            },
            RawStemRule::PrincipalParts { principal_parts } => StemRule::PrincipalParts {
                count: principal_parts,
            },
            RawStemRule::FullOverride { full_override } => {
                if !full_override {
                    return Err(CompileError::new(
                        file,
                        format!("class[{ci}].stem.full_override"),
                        "full_override must be true",
                    ));
                }
                StemRule::FullOverride
            }
        };

        let mut indexed_slots = Vec::with_capacity(c.slots.len());
        for (slot_str, endings) in c.slots {
            let slot = Slot::parse(&slot_str).map_err(|msg| {
                CompileError::new(file, format!("class[{ci}].slots.{slot_str}"), msg)
            })?;
            if slot.to_string() != slot_str {
                return Err(CompileError::new(
                    file,
                    format!("class[{ci}].slots.{slot_str}"),
                    format!("slot '{slot_str}' must be in canonical UD order '{slot}'"),
                ));
            }
            let idx = tags.slot_index(pos, &slot).ok_or_else(|| {
                CompileError::new(
                    file,
                    format!("class[{ci}].slots.{slot_str}"),
                    format!(
                        "slot '{slot}' is not defined in tags.slot_order.{}",
                        pos.as_str()
                    ),
                )
            })?;
            let normalized_endings = endings.into_iter().map(|e| nfc(&e)).collect();
            indexed_slots.push((
                idx,
                ClassSlot {
                    slot,
                    endings: normalized_endings,
                },
            ));
        }
        indexed_slots.sort_by_key(|(idx, _)| *idx);
        let slots = indexed_slots.into_iter().map(|(_, s)| s).collect();

        classes.push(ClassInfo {
            id: nfc(&c.id),
            pos,
            gender,
            lemma_ending: c.lemma_ending.map(|s| nfc(&s)),
            stem,
            rules: c.rules.into_iter().map(|r| nfc(&r)).collect(),
            source: nfc(&c.source),
            slots,
        });
    }
    Ok(classes)
}

fn parse_accepted(
    file: &str,
    expected_lang: &str,
    src: &str,
) -> Result<Vec<AcceptedDifference>, CompileError> {
    let raw: RawAcceptedFile =
        toml::from_str(src).map_err(|e| CompileError::new(file, "toml", e.to_string()))?;
    if raw.format_version != 1 {
        return Err(CompileError::new(
            file,
            "format_version",
            format!("unsupported format_version {}", raw.format_version),
        ));
    }
    if raw.language != expected_lang {
        return Err(CompileError::new(
            file,
            "language",
            format!(
                "language '{}' does not match directory language '{expected_lang}'",
                raw.language
            ),
        ));
    }
    let mut accepted = Vec::with_capacity(raw.accepted.len());
    for (ai, a) in raw.accepted.into_iter().enumerate() {
        let slot = Slot::parse(&a.slot)
            .map_err(|msg| CompileError::new(file, format!("accepted[{ai}].slot"), msg))?;
        accepted.push(AcceptedDifference {
            entry_id: nfc(&a.entry_id),
            slot,
            wurda_forms: a.wurda_forms.into_iter().map(|s| nfc(&s)).collect(),
            wiktionary_forms: a.wiktionary_forms.into_iter().map(|s| nfc(&s)).collect(),
            reason: nfc(&a.reason),
            reviewer: nfc(&a.reviewer),
            date: a.date,
        });
    }
    Ok(accepted)
}

/// Compiles `tags.toml` and language TOML sources into a `WURDATP\0` table pack.
pub fn compile_sources(
    version: &str,
    tags_file: &str,
    tags_src: &str,
    languages: &[LanguageSources<'_>],
) -> Result<Vec<u8>, CompileError> {
    let tags = parse_tags(tags_file, tags_src)?;
    let mut lang_tables = Vec::with_capacity(languages.len());
    for lang in languages {
        let rules = parse_rules(lang.rules_file.0, lang.language, lang.rules_file.1)?;
        let accepted = parse_accepted(lang.accepted_file.0, lang.language, lang.accepted_file.1)?;
        let mut classes = Vec::new();
        for &(table_file, table_src) in lang.tables {
            classes.extend(parse_table_file(
                table_file,
                lang.language,
                table_src,
                &tags,
            )?);
        }
        lang_tables.push(LanguageTable {
            language: lang.language.to_string(),
            classes,
            rules,
            accepted,
        });
    }
    lang_tables.sort_by(|a, b| a.language.cmp(&b.language));

    let payload = TablePackPayload {
        format_version: 1,
        tags,
        languages: lang_tables,
    };
    payload
        .validate()
        .map_err(|(field, msg)| CompileError::new("table_pack", field, msg))?;
    encode_table_pack(version, &payload)
        .map_err(|err| CompileError::new("table_pack", "pack", err.to_string()))
}
