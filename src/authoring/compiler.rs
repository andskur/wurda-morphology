//! Shared TOML-to-`WURDATP\0` table pack compiler.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use unicode_normalization::UnicodeNormalization;

use crate::rules::{JunctionRule, RuleAction, RuleMode, validate_rule_classes};
use crate::tablepack::encode_table_pack;
use crate::tables::{
    AcceptedDifference, ClassInfo, ClassSlot, Ending, FemaleEndingWarning, FemaleRule,
    FirstElementRule, LanguageTable, NameRules, StemRule, TablePackPayload, validate_class,
};
use crate::tags::{Feature, FeatureDef, Gender, PartOfSpeech, Slot, TagSet, Value, ValueDef};

/// Error produced when compiling TOML sources into a `WURDATP\0` table pack.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompileError {
    /// Source file name where the error occurred.
    pub file: String,
    /// Offending field path inside the source file.
    pub field: String,
    /// Human-readable diagnostic message.
    pub message: String,
}

impl CompileError {
    /// Creates a compile error naming the offending file, field path, and message.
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
    /// Language tag matching the directory name (for example `gem-pro`).
    pub language: &'a str,
    /// Paradigm table `(file_name, toml_source)` pairs.
    pub tables: &'a [(&'a str, &'a str)],
    /// Junction rules `(file_name, toml_source)`.
    pub rules_file: (&'a str, &'a str),
    /// Accepted Wiktionary differences `(file_name, toml_source)`.
    pub accepted_file: (&'a str, &'a str),
    /// Optional name-compounding rules `(file_name, toml_source)`.
    pub names_file: Option<(&'a str, &'a str)>,
}

#[derive(Deserialize)]
struct RawManifestFile {
    format_version: u16,
    content_version: String,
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
    #[serde(default)]
    implied: bool,
    wiktionary: Vec<String>,
}

#[derive(Deserialize)]
struct RawRulesFile {
    format_version: u16,
    language: String,
    #[serde(default)]
    classes: BTreeMap<String, Vec<String>>,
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
    #[serde(default)]
    subclasses: Vec<String>,
    stem: RawStemRule,
    #[serde(default)]
    rules: Vec<String>,
    source: String,
    #[serde(default)]
    slots: BTreeMap<String, Vec<RawEnding>>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum RawEnding {
    Simple(String),
    Sourced {
        text: String,
        #[serde(default)]
        runic_text: Option<String>,
        source: String,
    },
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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawNamesFile {
    format_version: u16,
    language: String,
    #[serde(default)]
    first_element_rule: Vec<RawFirstElementRule>,
    #[serde(default)]
    female_rule: Vec<RawFemaleRule>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFirstElementRule {
    id: String,
    classes: Vec<String>,
    #[serde(default)]
    strip_stem_suffix: Option<String>,
    append: String,
    #[serde(default)]
    variant_strip_stem_suffix: Option<String>,
    #[serde(default)]
    variant_append: Option<String>,
    weak_evidence: bool,
    supporting_count: u32,
    total_count: u32,
    examples: Vec<String>,
    counter_examples: Vec<String>,
    #[serde(default)]
    note: Option<String>,
    sources: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFemaleEndingWarning {
    ending: String,
    message: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFemaleRule {
    id: String,
    source_ending: String,
    source_classes: Vec<String>,
    target_ending: String,
    target_class: String,
    #[serde(default)]
    note: Option<String>,
    #[serde(default)]
    warning_for_endings: Vec<RawFemaleEndingWarning>,
    sources: Vec<String>,
}

fn nfc(s: &str) -> String {
    s.nfc().collect()
}

/// Extracts `content_version` from a validated `manifest.toml` string.
pub fn parse_manifest(file: &str, src: &str) -> Result<String, CompileError> {
    let raw: RawManifestFile =
        toml::from_str(src).map_err(|e| CompileError::new(file, "toml", e.to_string()))?;
    if raw.format_version != 1 {
        return Err(CompileError::new(
            file,
            "format_version",
            format!("unsupported format_version {}", raw.format_version),
        ));
    }
    if raw.content_version.is_empty() {
        return Err(CompileError::new(
            file,
            "content_version",
            "content_version must not be empty",
        ));
    }
    Ok(nfc(&raw.content_version))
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
                implied: v.implied,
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

struct ParsedRules {
    classes: BTreeMap<String, Vec<String>>,
    rules: Vec<JunctionRule>,
}

fn parse_rules(file: &str, expected_lang: &str, src: &str) -> Result<ParsedRules, CompileError> {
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
    let classes: BTreeMap<String, Vec<String>> = raw
        .classes
        .into_iter()
        .map(|(k, v)| (k, v.into_iter().map(|s| nfc(&s)).collect()))
        .collect();
    validate_rule_classes("classes", &classes)
        .map_err(|(field, msg)| CompileError::new(file, field, msg))?;
    let mut rules = Vec::with_capacity(raw.rule.len());
    let mut seen_rule_ids = BTreeSet::new();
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
        rule.validate(&format!("rule[{ri}]"), &classes)
            .map_err(|(field, msg)| CompileError::new(file, field, msg))?;
        if !seen_rule_ids.insert(rule.id.clone()) {
            return Err(CompileError::new(
                file,
                format!("rule[{ri}].id"),
                format!("duplicate rule '{}'", rule.id),
            ));
        }
        rules.push(rule);
    }
    Ok(ParsedRules { classes, rules })
}

fn parse_table_file(
    file: &str,
    expected_lang: &str,
    src: &str,
    tags: &TagSet,
    rule_ids: &BTreeSet<&str>,
    seen_class_ids: &mut BTreeSet<String>,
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
        for (slot_str, raw_endings) in c.slots {
            let slot = Slot::parse(&slot_str).map_err(|msg| {
                CompileError::new(file, format!("class[{ci}].slots[{slot_str}]"), msg)
            })?;
            if slot.to_string() != slot_str {
                return Err(CompileError::new(
                    file,
                    format!("class[{ci}].slots[{slot_str}]"),
                    format!("slot '{slot_str}' must be in canonical UD order '{slot}'"),
                ));
            }
            let idx = tags.slot_index(pos, &slot).ok_or_else(|| {
                CompileError::new(
                    file,
                    format!("class[{ci}].slots[{slot_str}]"),
                    format!(
                        "slot '{slot}' is not defined in tags.slot_order.{}",
                        pos.as_str()
                    ),
                )
            })?;
            let endings = raw_endings
                .into_iter()
                .map(|e| match e {
                    RawEnding::Simple(text) => Ending {
                        text: nfc(&text),
                        runic_text: None,
                        source: None,
                    },
                    RawEnding::Sourced {
                        text,
                        runic_text,
                        source,
                    } => Ending {
                        text: nfc(&text),
                        runic_text: runic_text.map(|s| nfc(&s)),
                        source: Some(nfc(&source)),
                    },
                })
                .collect();
            indexed_slots.push((idx, ClassSlot { slot, endings }));
        }
        indexed_slots.sort_by_key(|(idx, _)| *idx);
        let slots = indexed_slots.into_iter().map(|(_, s)| s).collect();

        let class = ClassInfo {
            id: nfc(&c.id),
            pos,
            gender,
            lemma_ending: c.lemma_ending.map(|s| nfc(&s)),
            subclasses: c.subclasses.into_iter().map(|s| nfc(&s)).collect(),
            stem,
            rules: c.rules.into_iter().map(|r| nfc(&r)).collect(),
            source: nfc(&c.source),
            slots,
        };
        validate_class(&format!("class[{ci}]"), &class, rule_ids, tags)
            .map_err(|(field, msg)| CompileError::new(file, field, msg))?;
        if !seen_class_ids.insert(class.id.clone()) {
            return Err(CompileError::new(
                file,
                format!("class[{ci}].id"),
                format!("duplicate class '{}'", class.id),
            ));
        }
        classes.push(class);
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

fn parse_names(file: &str, expected_lang: &str, src: &str) -> Result<NameRules, CompileError> {
    let raw: RawNamesFile =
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
    let first_element_rules = raw
        .first_element_rule
        .into_iter()
        .map(|r| FirstElementRule {
            id: nfc(&r.id),
            classes: r.classes.into_iter().map(|c| nfc(&c)).collect(),
            strip_stem_suffix: r.strip_stem_suffix.map(|s| nfc(&s)),
            append: nfc(&r.append),
            variant_strip_stem_suffix: r.variant_strip_stem_suffix.map(|s| nfc(&s)),
            variant_append: r.variant_append.map(|s| nfc(&s)),
            weak_evidence: r.weak_evidence,
            supporting_count: r.supporting_count,
            total_count: r.total_count,
            examples: r.examples.into_iter().map(|e| nfc(&e)).collect(),
            counter_examples: r.counter_examples.into_iter().map(|c| nfc(&c)).collect(),
            note: r.note.map(|n| nfc(&n)),
            sources: r.sources.into_iter().map(|s| nfc(&s)).collect(),
        })
        .collect();
    let female_rules = raw
        .female_rule
        .into_iter()
        .map(|r| FemaleRule {
            id: nfc(&r.id),
            source_ending: nfc(&r.source_ending),
            source_classes: r.source_classes.into_iter().map(|c| nfc(&c)).collect(),
            target_ending: nfc(&r.target_ending),
            target_class: nfc(&r.target_class),
            note: r.note.map(|n| nfc(&n)),
            warning_for_endings: r
                .warning_for_endings
                .into_iter()
                .map(|w| FemaleEndingWarning {
                    ending: nfc(&w.ending),
                    message: nfc(&w.message),
                })
                .collect(),
            sources: r.sources.into_iter().map(|s| nfc(&s)).collect(),
        })
        .collect();
    let name_rules = NameRules {
        first_element_rules,
        female_rules,
    };
    name_rules
        .validate("names")
        .map_err(|(field, msg)| CompileError::new(file, field, msg))?;
    Ok(name_rules)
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
        let parsed_rules = parse_rules(lang.rules_file.0, lang.language, lang.rules_file.1)?;
        let rule_ids: BTreeSet<&str> = parsed_rules.rules.iter().map(|r| r.id.as_str()).collect();
        let accepted = parse_accepted(lang.accepted_file.0, lang.language, lang.accepted_file.1)?;
        let name_rules = match lang.names_file {
            Some((names_file, names_src)) => parse_names(names_file, lang.language, names_src)?,
            None => NameRules::default(),
        };
        let mut classes = Vec::new();
        let mut seen_class_ids = BTreeSet::new();
        for &(table_file, table_src) in lang.tables {
            classes.extend(parse_table_file(
                table_file,
                lang.language,
                table_src,
                &tags,
                &rule_ids,
                &mut seen_class_ids,
            )?);
        }
        if let Some((names_file, _)) = lang.names_file {
            for rule in &name_rules.first_element_rules {
                for cls in &rule.classes {
                    if !seen_class_ids.contains(cls.as_str()) {
                        return Err(CompileError::new(
                            names_file,
                            format!("{}.classes", rule.id),
                            format!("unknown class id '{cls}'"),
                        ));
                    }
                }
            }
            for rule in &name_rules.female_rules {
                for cls in &rule.source_classes {
                    if !seen_class_ids.contains(cls.as_str()) {
                        return Err(CompileError::new(
                            names_file,
                            format!("{}.source_classes", rule.id),
                            format!("unknown source class id '{cls}'"),
                        ));
                    }
                }
                if !seen_class_ids.contains(rule.target_class.as_str()) {
                    return Err(CompileError::new(
                        names_file,
                        format!("{}.target_class", rule.id),
                        format!("unknown target class id '{}'", rule.target_class),
                    ));
                }
            }
        }
        lang_tables.push(LanguageTable {
            language: lang.language.to_string(),
            classes,
            rule_classes: parsed_rules.classes,
            rules: parsed_rules.rules,
            accepted,
            name_rules,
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
