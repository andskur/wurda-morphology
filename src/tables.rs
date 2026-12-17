use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use unicode_normalization::is_nfc;

use crate::rules::JunctionRule;
use crate::tags::{Gender, PartOfSpeech, Slot, TagSet};

/// Summary metadata for a language present in a table pack.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LanguageInfo {
    pub id: String,
    pub class_count: usize,
}

/// How a class derives its stem or signals principal parts or full overrides.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum StemRule {
    Strip { strip: String },
    StripAny { strip_any: Vec<String> },
    PrincipalParts { count: u8 },
    FullOverride,
}

/// One ordered slot and its endings inside a paradigm class table.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ClassSlot {
    pub slot: Slot,
    pub endings: Vec<String>,
}

/// Inflection class definition loaded from a language paradigm table.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ClassInfo {
    pub id: String,
    pub pos: PartOfSpeech,
    pub gender: Option<Gender>,
    pub lemma_ending: Option<String>,
    pub stem: StemRule,
    pub rules: Vec<String>,
    pub source: String,
    pub slots: Vec<ClassSlot>,
}

/// Accepted discrepancy between Wurda generation and Wiktionary tables.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AcceptedDifference {
    pub entry_id: String,
    pub slot: Slot,
    pub wurda_forms: Vec<String>,
    pub wiktionary_forms: Vec<String>,
    pub reason: String,
    pub reviewer: String,
    pub date: String,
}

/// Complete compiled table bundle for a single language.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LanguageTable {
    pub language: String,
    pub classes: Vec<ClassInfo>,
    pub rules: Vec<JunctionRule>,
    pub accepted: Vec<AcceptedDifference>,
}

/// Root payload stored inside a `WURDATP\0` table pack.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TablePackPayload {
    pub format_version: u16,
    pub tags: TagSet,
    pub languages: Vec<LanguageTable>,
}

impl TablePackPayload {
    /// Validates payload consistency, returning `(field_path, detail)` on error.
    pub fn validate(&self) -> Result<(), (String, String)> {
        if self.format_version != 1 {
            return Err((
                "format_version".to_string(),
                format!("unsupported format_version {}", self.format_version),
            ));
        }
        self.tags.validate("tags")?;
        if self.languages.is_empty() {
            return Err((
                "languages".to_string(),
                "table pack must contain at least one language".to_string(),
            ));
        }
        let mut seen_langs = BTreeSet::new();
        for (li, lang) in self.languages.iter().enumerate() {
            let lprefix = format!("languages[{li}]");
            if lang.language.is_empty() {
                return Err((
                    format!("{lprefix}.language"),
                    "language id must not be empty".to_string(),
                ));
            }
            if !seen_langs.insert(lang.language.as_str()) {
                return Err((
                    format!("{lprefix}.language"),
                    format!("duplicate language '{}'", lang.language),
                ));
            }
            validate_language_table(&lprefix, lang, &self.tags)?;
        }
        Ok(())
    }
}

fn validate_language_table(
    prefix: &str,
    lang: &LanguageTable,
    tags: &TagSet,
) -> Result<(), (String, String)> {
    let mut rule_ids = BTreeSet::new();
    for (ri, rule) in lang.rules.iter().enumerate() {
        let rprefix = format!("{prefix}.rules[{ri}]");
        rule.validate(&rprefix)?;
        if !rule_ids.insert(rule.id.as_str()) {
            return Err((
                format!("{rprefix}.id"),
                format!("duplicate rule '{}'", rule.id),
            ));
        }
    }

    if lang.classes.is_empty() {
        return Err((
            format!("{prefix}.classes"),
            "language must define at least one class".to_string(),
        ));
    }
    let mut class_ids = BTreeSet::new();
    for (ci, class) in lang.classes.iter().enumerate() {
        let cprefix = format!("{prefix}.classes[{ci}]");
        validate_class(&cprefix, class, &rule_ids, tags)?;
        if !class_ids.insert(class.id.as_str()) {
            return Err((
                format!("{cprefix}.id"),
                format!("duplicate class '{}'", class.id),
            ));
        }
    }

    for (ai, acc) in lang.accepted.iter().enumerate() {
        let aprefix = format!("{prefix}.accepted[{ai}]");
        if acc.entry_id.is_empty() {
            return Err((
                format!("{aprefix}.entry_id"),
                "entry_id must not be empty".to_string(),
            ));
        }
        if let Err(msg) = acc.slot.validate() {
            return Err((format!("{aprefix}.slot"), msg));
        }
        if acc.reason.is_empty() || acc.reviewer.is_empty() || acc.date.is_empty() {
            return Err((
                format!("{aprefix}.reason"),
                "accepted difference requires non-empty reason, reviewer, and date".to_string(),
            ));
        }
    }
    Ok(())
}

fn validate_class(
    prefix: &str,
    class: &ClassInfo,
    rule_ids: &BTreeSet<&str>,
    tags: &TagSet,
) -> Result<(), (String, String)> {
    if class.id.is_empty() || !is_nfc(&class.id) {
        return Err((
            format!("{prefix}.id"),
            "class id must be non-empty and Unicode NFC".to_string(),
        ));
    }
    if class.source.is_empty() {
        return Err((
            format!("{prefix}.source"),
            "class source must not be empty".to_string(),
        ));
    }
    for (ei, ending) in class
        .slots
        .iter()
        .flat_map(|s| s.endings.iter())
        .enumerate()
    {
        if !is_nfc(ending) {
            return Err((
                format!("{prefix}.slots[{ei}]"),
                format!("ending '{ending}' must be Unicode NFC"),
            ));
        }
    }
    match &class.stem {
        StemRule::Strip { strip } => {
            if strip.is_empty() {
                return Err((
                    format!("{prefix}.stem.strip"),
                    "strip ending must not be empty".to_string(),
                ));
            }
            if let Some(ending) = &class.lemma_ending
                && ending != strip
            {
                return Err((
                    format!("{prefix}.lemma_ending"),
                    format!("lemma_ending '{ending}' does not match stem.strip '{strip}'"),
                ));
            }
        }
        StemRule::StripAny { strip_any } => {
            if strip_any.is_empty() || strip_any.iter().any(String::is_empty) {
                return Err((
                    format!("{prefix}.stem.strip_any"),
                    "strip_any must contain non-empty endings".to_string(),
                ));
            }
        }
        StemRule::PrincipalParts { count } => {
            if *count != 3 && *count != 4 {
                return Err((
                    format!("{prefix}.stem.principal_parts"),
                    format!("principal_parts must be 3 or 4, got {count}"),
                ));
            }
        }
        StemRule::FullOverride => {}
    }

    for (ri, rule_id) in class.rules.iter().enumerate() {
        if !rule_ids.contains(rule_id.as_str()) {
            return Err((
                format!("{prefix}.rules[{ri}]"),
                format!("unknown junction rule '{rule_id}'"),
            ));
        }
    }

    let mut seen_slots = BTreeSet::new();
    for (si, entry) in class.slots.iter().enumerate() {
        let sprefix = format!("{prefix}.slots[{si}]");
        if let Err(msg) = entry.slot.validate() {
            return Err((sprefix, msg));
        }
        if !seen_slots.insert(&entry.slot) {
            return Err((sprefix, format!("duplicate slot '{}'", entry.slot)));
        }
        if tags.slot_index(class.pos, &entry.slot).is_none() {
            return Err((
                sprefix,
                format!(
                    "slot '{}' is not listed in tags.slot_order.{}",
                    entry.slot,
                    class.pos.as_str()
                ),
            ));
        }
    }
    Ok(())
}

/// Origin of a generated or overridden inflected form.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Origin {
    Generated,
    Override,
}

/// Single inflected form produced by generation or override.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Form {
    pub text: String,
    pub origin: Origin,
    pub rules: Vec<String>,
}

/// One slot row in a generated paradigm; empty `forms` means defective.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Row {
    pub slot: Slot,
    pub forms: Vec<Form>,
}

/// Generated inflectional paradigm for a lemma.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Paradigm {
    pub lemma: String,
    pub class: String,
    pub table_version: String,
    pub rows: Vec<Row>,
}

/// Per-lemma override stored in lexicon data.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Override {
    Forms { slot: Slot, forms: Vec<String> },
    Add { slot: Slot, form: String },
    Defective { slot: Slot },
    Full { rows: Vec<Row> },
}

/// Principal part stems for strong and preterite-present verbs.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PrincipalParts {
    pub present: String,
    pub past_sing: String,
    pub past_plur: String,
    pub past_participle: String,
}
