//! Paradigm table data structures, override model, and payload validation.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use unicode_normalization::is_nfc;

use crate::rules::{JunctionRule, validate_rule_classes};
use crate::tags::{Gender, PartOfSpeech, Slot, TagSet};

/// Rule describing how to derive a guessed first-element compounding form from a class stem.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FirstElementRule {
    /// Stable rule identifier (for example `gem.name.first.a`).
    pub id: String,
    /// Inflection class IDs matched by this rule.
    pub classes: Vec<String>,
    /// Optional suffix stripped from the derived class stem before appending `append`.
    pub strip_stem_suffix: Option<String>,
    /// Suffix appended to the stem to produce the primary guessed compounding form.
    pub append: String,
    /// Optional suffix stripped from the derived class stem for the variant form.
    pub variant_strip_stem_suffix: Option<String>,
    /// Optional suffix appended for the variant compounding form (for example `ja`-stem `i`).
    pub variant_append: Option<String>,
    /// Marks rules with weak empirical support (such as `n`-stems).
    pub weak_evidence: bool,
    /// Number of attested elements matching this rule in the reference extract.
    pub supporting_count: u32,
    /// Total attested elements evaluated for this rule group.
    pub total_count: u32,
    /// Supporting element examples printed in warnings.
    pub examples: Vec<String>,
    /// Counter-example elements printed in warnings.
    pub counter_examples: Vec<String>,
    /// Optional explanatory note printed in warnings.
    pub note: Option<String>,
    /// Linguistic source citations for this rule.
    pub sources: Vec<String>,
}

/// Optional ending-specific warning emitted by a female gender-switch rule.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FemaleEndingWarning {
    /// Ending lemma without leading hyphen (for example `munduz`).
    pub ending: String,
    /// Warning message explaining the attested gap or caveat.
    pub message: String,
}

/// Rule describing how to derive a feminine second-element ending from a masculine ending.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FemaleRule {
    /// Stable rule identifier (for example `gem.name.female.a`).
    pub id: String,
    /// Source masculine nominative ending (for example `az`).
    pub source_ending: String,
    /// Source masculine inflection class IDs matched by this rule.
    pub source_classes: Vec<String>,
    /// Target feminine nominative ending (for example `ō`).
    pub target_ending: String,
    /// Target feminine inflection class ID (for example `noun.o.f`).
    pub target_class: String,
    /// Optional explanatory note printed in warnings.
    pub note: Option<String>,
    /// Optional ending-specific warnings (for example `munduz` Rosseland gap).
    pub warning_for_endings: Vec<FemaleEndingWarning>,
    /// Linguistic source citations for this rule.
    pub sources: Vec<String>,
}

/// Compiled name-compounding rule tables for a single language.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct NameRules {
    /// Rules for guessing first-element compounding forms when unattested.
    pub first_element_rules: Vec<FirstElementRule>,
    /// Rules for deriving feminine second-element endings from masculine ones.
    pub female_rules: Vec<FemaleRule>,
}

impl NameRules {
    /// Validates rule table entries, returning `(field_path, detail)` on error.
    pub fn validate(&self, prefix: &str) -> Result<(), (String, String)> {
        let mut seen_first = BTreeSet::new();
        for (i, rule) in self.first_element_rules.iter().enumerate() {
            let rp = format!("{prefix}.first_element_rules[{i}]");
            if rule.id.is_empty() || !is_nfc(&rule.id) {
                return Err((format!("{rp}.id"), "rule id must be non-empty NFC".into()));
            }
            if !seen_first.insert(rule.id.as_str()) {
                return Err((format!("{rp}.id"), format!("duplicate rule '{}'", rule.id)));
            }
            if rule.classes.is_empty() {
                return Err((
                    format!("{rp}.classes"),
                    "rule must list at least one class".into(),
                ));
            }
            if rule.append.is_empty() || !is_nfc(&rule.append) {
                return Err((
                    format!("{rp}.append"),
                    "append must be non-empty NFC".into(),
                ));
            }
            if rule.sources.is_empty() {
                return Err((
                    format!("{rp}.sources"),
                    "rule must list at least one source".into(),
                ));
            }
            if rule.supporting_count > rule.total_count {
                return Err((
                    format!("{rp}.supporting_count"),
                    "supporting_count must not exceed total_count".into(),
                ));
            }
        }

        let mut seen_female = BTreeSet::new();
        for (i, rule) in self.female_rules.iter().enumerate() {
            let rp = format!("{prefix}.female_rules[{i}]");
            if rule.id.is_empty() || !is_nfc(&rule.id) {
                return Err((format!("{rp}.id"), "rule id must be non-empty NFC".into()));
            }
            if !seen_female.insert(rule.id.as_str()) {
                return Err((format!("{rp}.id"), format!("duplicate rule '{}'", rule.id)));
            }
            if rule.source_ending.is_empty() || rule.target_ending.is_empty() {
                return Err((
                    format!("{rp}.source_ending"),
                    "source_ending and target_ending must be non-empty".into(),
                ));
            }
            if rule.source_classes.is_empty() {
                return Err((
                    format!("{rp}.source_classes"),
                    "female rule must list at least one source_class".into(),
                ));
            }
            if rule.target_class.is_empty() {
                return Err((
                    format!("{rp}.target_class"),
                    "target_class must be non-empty".into(),
                ));
            }
            if rule.sources.is_empty() {
                return Err((
                    format!("{rp}.sources"),
                    "rule must list at least one source".into(),
                ));
            }
        }
        Ok(())
    }
}

/// Summary metadata for a language present in a table pack.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LanguageInfo {
    /// Language tag (for example `gem-pro`).
    pub id: String,
    /// Number of inflection classes loaded for this language.
    pub class_count: usize,
}

/// How a class derives its stem or signals principal parts or full overrides.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum StemRule {
    /// Strip a single expected lemma ending.
    Strip {
        /// Expected lemma ending stripped to obtain the stem.
        strip: String,
    },
    /// Strip whichever expected lemma ending matches from a closed list.
    StripAny {
        /// Candidate lemma endings stripped to obtain the stem.
        strip_any: Vec<String>,
    },
    /// Require explicit principal part stems (`3` or `4`) from lexicon input.
    PrincipalParts {
        /// Number of principal part stems required (`3` for `verb.pp`, `4` for strong verbs).
        count: u8,
    },
    /// Paradigm is supplied completely via per-lemma full overrides.
    FullOverride,
}

/// One slot ending with optional per-ending provenance source and runic etymological form.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Ending {
    /// Ending text appended to the stem (may be empty for zero-ending slots).
    pub text: String,
    /// Optional etymological runic ending (for example `"ʀ"` where display text is `"r"`).
    #[serde(default)]
    pub runic_text: Option<String>,
    /// Optional source overriding the enclosing class `source` for this ending.
    pub source: Option<String>,
}

/// One ordered slot and its endings inside a paradigm class table.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ClassSlot {
    /// Canonical inflectional slot.
    pub slot: Slot,
    /// Endings in deterministic display order (first is primary).
    pub endings: Vec<Ending>,
}

/// Inflection class definition loaded from a language paradigm table.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ClassInfo {
    /// Wurda class identifier (for example `noun.a.n`).
    pub id: String,
    /// Part of speech for this class.
    pub pos: PartOfSpeech,
    /// Fixed grammatical gender when intrinsic to the class.
    pub gender: Option<Gender>,
    /// Expected lemma ending when a single canonical ending applies.
    pub lemma_ending: Option<String>,
    /// Subclass labels attached to this class (for example `7a`..`7e` on `verb.st.7`).
    pub subclasses: Vec<String>,
    /// Rule determining how stems or principal parts are obtained.
    pub stem: StemRule,
    /// Ordered junction rule IDs applied by this class.
    pub rules: Vec<String>,
    /// Primary linguistic source for this class table.
    pub source: String,
    /// Ordered slots and endings for this class.
    pub slots: Vec<ClassSlot>,
}

/// Accepted discrepancy between Wurda generation and Wiktionary tables.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AcceptedDifference {
    /// Lexicon entry identifier.
    pub entry_id: String,
    /// Slot where the difference occurs.
    pub slot: Slot,
    /// Forms generated by Wurda.
    pub wurda_forms: Vec<String>,
    /// Forms attested in Wiktionary's table.
    pub wiktionary_forms: Vec<String>,
    /// Written rationale for accepting the difference.
    pub reason: String,
    /// Reviewer name or handle.
    pub reviewer: String,
    /// ISO-8601 review date (`YYYY-MM-DD`).
    pub date: String,
}

/// Complete compiled table bundle for a single language.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LanguageTable {
    /// Language tag (for example `gem-pro`).
    pub language: String,
    /// Inflection classes for this language.
    pub classes: Vec<ClassInfo>,
    /// Declared letter classes used by junction rule contexts.
    pub rule_classes: BTreeMap<String, Vec<String>>,
    /// Ordered junction rules for this language.
    pub rules: Vec<JunctionRule>,
    /// Accepted Wiktionary comparison differences for this language.
    pub accepted: Vec<AcceptedDifference>,
    /// Data-driven name-compounding rule tables for this language.
    #[serde(default)]
    pub name_rules: NameRules,
}

/// Root payload stored inside a `WURDATP\0` table pack.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TablePackPayload {
    /// Payload schema version (`1`).
    pub format_version: u16,
    /// Tag set definitions and per-POS slot orders.
    pub tags: TagSet,
    /// Language table bundles in deterministic order.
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
            if lang.language.is_empty() || !is_nfc(&lang.language) {
                return Err((
                    format!("{lprefix}.language"),
                    "language id must be non-empty and Unicode NFC".to_string(),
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
    validate_rule_classes(&format!("{prefix}.rule_classes"), &lang.rule_classes)?;

    let mut rule_ids = BTreeSet::new();
    for (ri, rule) in lang.rules.iter().enumerate() {
        let rprefix = format!("{prefix}.rules[{ri}]");
        rule.validate(&rprefix, &lang.rule_classes)?;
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
        if acc.entry_id.is_empty() || !is_nfc(&acc.entry_id) {
            return Err((
                format!("{aprefix}.entry_id"),
                "entry_id must be non-empty and Unicode NFC".to_string(),
            ));
        }
        if let Err(msg) = acc.slot.validate() {
            return Err((format!("{aprefix}.slot"), msg));
        }
        for (fi, form) in acc.wurda_forms.iter().enumerate() {
            if !is_nfc(form) {
                return Err((
                    format!("{aprefix}.wurda_forms[{fi}]"),
                    format!("form '{form}' must be Unicode NFC"),
                ));
            }
        }
        for (fi, form) in acc.wiktionary_forms.iter().enumerate() {
            if !is_nfc(form) {
                return Err((
                    format!("{aprefix}.wiktionary_forms[{fi}]"),
                    format!("form '{form}' must be Unicode NFC"),
                ));
            }
        }
        if acc.reason.is_empty() {
            return Err((
                format!("{aprefix}.reason"),
                "accepted difference reason must not be empty".to_string(),
            ));
        }
        if acc.reviewer.is_empty() {
            return Err((
                format!("{aprefix}.reviewer"),
                "accepted difference reviewer must not be empty".to_string(),
            ));
        }
        if acc.date.is_empty() {
            return Err((
                format!("{aprefix}.date"),
                "accepted difference date must not be empty".to_string(),
            ));
        }
    }
    lang.name_rules.validate(&format!("{prefix}.name_rules"))?;
    Ok(())
}

/// Validates a single class against declared rules and tag set slot order.
pub fn validate_class(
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
    if let Some(ending) = &class.lemma_ending
        && (ending.is_empty() || !is_nfc(ending))
    {
        return Err((
            format!("{prefix}.lemma_ending"),
            "lemma_ending must be non-empty and Unicode NFC".to_string(),
        ));
    }
    let mut seen_subclasses = BTreeSet::new();
    for (si, sub) in class.subclasses.iter().enumerate() {
        if sub.is_empty() || !is_nfc(sub) {
            return Err((
                format!("{prefix}.subclasses[{si}]"),
                "subclass label must be non-empty and Unicode NFC".to_string(),
            ));
        }
        if !seen_subclasses.insert(sub.as_str()) {
            return Err((
                format!("{prefix}.subclasses[{si}]"),
                format!("duplicate subclass '{sub}'"),
            ));
        }
    }

    match &class.stem {
        StemRule::Strip { strip } => {
            if !is_nfc(strip) {
                return Err((
                    format!("{prefix}.stem.strip"),
                    "strip ending must be Unicode NFC".to_string(),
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
            if strip_any.is_empty() {
                return Err((
                    format!("{prefix}.stem.strip_any"),
                    "strip_any must contain at least one ending".to_string(),
                ));
            }
            for (si, ending) in strip_any.iter().enumerate() {
                if ending.is_empty() || !is_nfc(ending) {
                    return Err((
                        format!("{prefix}.stem.strip_any[{si}]"),
                        "strip_any ending must be non-empty and Unicode NFC".to_string(),
                    ));
                }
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
    for entry in &class.slots {
        let slot_name = entry.slot.to_string();
        let spath = format!("{prefix}.slots[{slot_name}]");
        if let Err(msg) = entry.slot.validate() {
            return Err((spath, msg));
        }
        if !seen_slots.insert(&entry.slot) {
            return Err((spath, format!("duplicate slot '{slot_name}'")));
        }
        if tags.slot_index(class.pos, &entry.slot).is_none() {
            return Err((
                spath,
                format!(
                    "slot '{slot_name}' is not listed in tags.slot_order.{}",
                    class.pos.as_str()
                ),
            ));
        }
        if entry.endings.is_empty() {
            return Err((spath, "slot endings list must not be empty".to_string()));
        }
        for (ei, ending) in entry.endings.iter().enumerate() {
            if !is_nfc(&ending.text) {
                return Err((
                    format!("{prefix}.slots[{slot_name}][{ei}]"),
                    format!("ending '{}' must be Unicode NFC", ending.text),
                ));
            }
            if let Some(rt) = &ending.runic_text
                && !is_nfc(rt)
            {
                return Err((
                    format!("{prefix}.slots[{slot_name}][{ei}].runic_text"),
                    format!("ending runic_text '{rt}' must be Unicode NFC"),
                ));
            }
            if let Some(src) = &ending.source
                && src.is_empty()
            {
                return Err((
                    format!("{prefix}.slots[{slot_name}][{ei}].source"),
                    "ending source must not be empty".to_string(),
                ));
            }
        }
    }
    Ok(())
}

/// Origin of a generated or overridden inflected form.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Origin {
    /// Form produced by joining stem and table ending plus junction rules.
    Generated,
    /// Form supplied or modified by a per-lemma override.
    Override,
}

/// Single inflected form produced by generation or override.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Form {
    /// Surface form text in Unicode NFC.
    pub text: String,
    /// Optional etymological runic spelling (for example `"ulfʀ"` where `text` is `"ulfr"`).
    #[serde(default)]
    pub runic_text: Option<String>,
    /// Whether the form was generated from tables or overridden.
    pub origin: Origin,
    /// Junction rule IDs that modified this form.
    pub rules: Vec<String>,
}

/// One slot row in a generated paradigm; empty `forms` means defective.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Row {
    /// Canonical inflectional slot.
    pub slot: Slot,
    /// Forms for this slot in display order; empty when defective.
    pub forms: Vec<Form>,
}

/// Generated inflectional paradigm for a lemma.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Paradigm {
    /// Lemma text in Unicode NFC without leading asterisk.
    pub lemma: String,
    /// Inflection class identifier used for generation.
    pub class: String,
    /// Content version of the table pack that generated this paradigm.
    pub table_version: String,
    /// Rows in the fixed slot order of the class's part of speech.
    pub rows: Vec<Row>,
}

/// Per-lemma override stored in lexicon data.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Override {
    /// Replace all forms of a named slot.
    Forms {
        /// Target inflectional slot.
        slot: Slot,
        /// Replacement form texts.
        forms: Vec<String>,
    },
    /// Add an extra variant form to a named slot.
    Add {
        /// Target inflectional slot.
        slot: Slot,
        /// Variant form text to append.
        form: String,
    },
    /// Mark a named slot as defective (no inflected forms).
    Defective {
        /// Target inflectional slot.
        slot: Slot,
    },
    /// Provide the complete paradigm table for irregular words and pronouns.
    Full {
        /// Full ordered slot rows.
        rows: Vec<Row>,
    },
}

/// Principal part stems for strong and preterite-present verbs.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PrincipalParts {
    /// Present stem.
    pub present: String,
    /// Past singular indicative stem.
    pub past_sing: String,
    /// Past plural and past subjunctive stem.
    pub past_plur: String,
    /// Past participle stem.
    pub past_participle: String,
}
