//! Universal Dependencies feature tag set, Wurda `Strength` extension, and slot display orders.

use core::fmt;
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

/// Morphological feature name in canonical Universal Dependencies alphabetical order.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum Feature {
    /// Grammatical case.
    Case,
    /// Definiteness (used for the Old Norse attached article).
    Definite,
    /// Comparison degree.
    Degree,
    /// Grammatical gender.
    Gender,
    /// Verbal mood.
    Mood,
    /// Grammatical number.
    Number,
    /// Grammatical person.
    Person,
    /// Germanic adjective declension strength (Wurda extension).
    Strength,
    /// Verbal tense.
    Tense,
    /// Verb form (finite, infinitive, participle).
    VerbForm,
    /// Verbal voice.
    Voice,
}

impl Feature {
    /// Parses a canonical feature name.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "Case" => Some(Self::Case),
            "Definite" => Some(Self::Definite),
            "Degree" => Some(Self::Degree),
            "Gender" => Some(Self::Gender),
            "Mood" => Some(Self::Mood),
            "Number" => Some(Self::Number),
            "Person" => Some(Self::Person),
            "Strength" => Some(Self::Strength),
            "Tense" => Some(Self::Tense),
            "VerbForm" => Some(Self::VerbForm),
            "Voice" => Some(Self::Voice),
            _ => None,
        }
    }

    /// Returns the canonical UD feature name.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Case => "Case",
            Self::Definite => "Definite",
            Self::Degree => "Degree",
            Self::Gender => "Gender",
            Self::Mood => "Mood",
            Self::Number => "Number",
            Self::Person => "Person",
            Self::Strength => "Strength",
            Self::Tense => "Tense",
            Self::VerbForm => "VerbForm",
            Self::Voice => "Voice",
        }
    }

    /// Returns true if this feature is a Wurda extension rather than standard UD.
    pub const fn is_local(self) -> bool {
        matches!(self, Self::Strength)
    }
}

impl fmt::Display for Feature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Grammatical gender for nominals and adjectives.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum Gender {
    /// Masculine gender.
    Masc,
    /// Feminine gender.
    Fem,
    /// Neuter gender.
    Neut,
}

impl Gender {
    /// Parses a canonical gender string.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "Masc" => Some(Self::Masc),
            "Fem" => Some(Self::Fem),
            "Neut" => Some(Self::Neut),
            _ => None,
        }
    }

    /// Returns the canonical gender string.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Masc => "Masc",
            Self::Fem => "Fem",
            Self::Neut => "Neut",
        }
    }
}

impl fmt::Display for Gender {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Morphological feature value.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum Value {
    /// Nominative case.
    Nom,
    /// Vocative case.
    Voc,
    /// Accusative case.
    Acc,
    /// Genitive case.
    Gen,
    /// Dative case.
    Dat,
    /// Instrumental case.
    Ins,
    /// Indefinite form (no attached article).
    IndDef,
    /// Definite form (with attached article).
    Def,
    /// Positive degree.
    Pos,
    /// Comparative degree.
    Cmp,
    /// Superlative degree.
    Sup,
    /// Masculine gender.
    Masc,
    /// Feminine gender.
    Fem,
    /// Neuter gender.
    Neut,
    /// Indicative mood.
    Ind,
    /// Subjunctive mood.
    Sub,
    /// Imperative mood.
    Imp,
    /// Singular number.
    Sing,
    /// Dual number.
    Dual,
    /// Plural number.
    Plur,
    /// First person (`1`).
    First,
    /// Second person (`2`).
    Second,
    /// Third person (`3`).
    Third,
    /// Strong adjective declension.
    Strong,
    /// Weak adjective declension.
    Weak,
    /// Present tense.
    Pres,
    /// Past tense.
    Past,
    /// Finite verb form.
    Fin,
    /// Infinitive verb form.
    Inf,
    /// Participial verb form.
    Part,
    /// Active voice.
    Act,
    /// Middle / mediopassive (`-sk`) voice.
    Mid,
    /// Passive voice.
    Pass,
}

impl Value {
    /// Parses a value string for the given feature.
    pub fn parse_for(feature: Feature, s: &str) -> Option<Self> {
        match (feature, s) {
            (Feature::Case, "Nom") => Some(Self::Nom),
            (Feature::Case, "Voc") => Some(Self::Voc),
            (Feature::Case, "Acc") => Some(Self::Acc),
            (Feature::Case, "Gen") => Some(Self::Gen),
            (Feature::Case, "Dat") => Some(Self::Dat),
            (Feature::Case, "Ins") => Some(Self::Ins),
            (Feature::Definite, "Ind") => Some(Self::IndDef),
            (Feature::Definite, "Def") => Some(Self::Def),
            (Feature::Degree, "Pos") => Some(Self::Pos),
            (Feature::Degree, "Cmp") => Some(Self::Cmp),
            (Feature::Degree, "Sup") => Some(Self::Sup),
            (Feature::Gender, "Masc") => Some(Self::Masc),
            (Feature::Gender, "Fem") => Some(Self::Fem),
            (Feature::Gender, "Neut") => Some(Self::Neut),
            (Feature::Mood, "Ind") => Some(Self::Ind),
            (Feature::Mood, "Sub") => Some(Self::Sub),
            (Feature::Mood, "Imp") => Some(Self::Imp),
            (Feature::Number, "Sing") => Some(Self::Sing),
            (Feature::Number, "Dual") => Some(Self::Dual),
            (Feature::Number, "Plur") => Some(Self::Plur),
            (Feature::Person, "1") => Some(Self::First),
            (Feature::Person, "2") => Some(Self::Second),
            (Feature::Person, "3") => Some(Self::Third),
            (Feature::Strength, "Strong") => Some(Self::Strong),
            (Feature::Strength, "Weak") => Some(Self::Weak),
            (Feature::Tense, "Pres") => Some(Self::Pres),
            (Feature::Tense, "Past") => Some(Self::Past),
            (Feature::VerbForm, "Fin") => Some(Self::Fin),
            (Feature::VerbForm, "Inf") => Some(Self::Inf),
            (Feature::VerbForm, "Part") => Some(Self::Part),
            (Feature::Voice, "Act") => Some(Self::Act),
            (Feature::Voice, "Mid") => Some(Self::Mid),
            (Feature::Voice, "Pass") => Some(Self::Pass),
            _ => None,
        }
    }

    /// Returns true if this value belongs to the given feature.
    pub const fn valid_for(self, feature: Feature) -> bool {
        matches!(
            (feature, self),
            (
                Feature::Case,
                Self::Nom | Self::Voc | Self::Acc | Self::Gen | Self::Dat | Self::Ins
            ) | (Feature::Definite, Self::IndDef | Self::Def)
                | (Feature::Degree, Self::Pos | Self::Cmp | Self::Sup)
                | (Feature::Gender, Self::Masc | Self::Fem | Self::Neut)
                | (Feature::Mood, Self::Ind | Self::Sub | Self::Imp)
                | (Feature::Number, Self::Sing | Self::Dual | Self::Plur)
                | (Feature::Person, Self::First | Self::Second | Self::Third)
                | (Feature::Strength, Self::Strong | Self::Weak)
                | (Feature::Tense, Self::Pres | Self::Past)
                | (Feature::VerbForm, Self::Fin | Self::Inf | Self::Part)
                | (Feature::Voice, Self::Act | Self::Mid | Self::Pass)
        )
    }

    /// Returns the canonical UD value string.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Nom => "Nom",
            Self::Voc => "Voc",
            Self::Acc => "Acc",
            Self::Gen => "Gen",
            Self::Dat => "Dat",
            Self::Ins => "Ins",
            Self::IndDef => "Ind",
            Self::Def => "Def",
            Self::Pos => "Pos",
            Self::Cmp => "Cmp",
            Self::Sup => "Sup",
            Self::Masc => "Masc",
            Self::Fem => "Fem",
            Self::Neut => "Neut",
            Self::Ind => "Ind",
            Self::Sub => "Sub",
            Self::Imp => "Imp",
            Self::Sing => "Sing",
            Self::Dual => "Dual",
            Self::Plur => "Plur",
            Self::First => "1",
            Self::Second => "2",
            Self::Third => "3",
            Self::Strong => "Strong",
            Self::Weak => "Weak",
            Self::Pres => "Pres",
            Self::Past => "Past",
            Self::Fin => "Fin",
            Self::Inf => "Inf",
            Self::Part => "Part",
            Self::Act => "Act",
            Self::Mid => "Mid",
            Self::Pass => "Pass",
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<Gender> for Value {
    fn from(gender: Gender) -> Self {
        match gender {
            Gender::Masc => Self::Masc,
            Gender::Fem => Self::Fem,
            Gender::Neut => Self::Neut,
        }
    }
}

/// Part of speech supported by paradigm tables.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum PartOfSpeech {
    /// Noun.
    Noun,
    /// Adjective.
    Adj,
    /// Verb.
    Verb,
    /// Pronoun or determiner.
    Pron,
}

impl PartOfSpeech {
    /// Parses a canonical part-of-speech tag.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "NOUN" => Some(Self::Noun),
            "ADJ" => Some(Self::Adj),
            "VERB" => Some(Self::Verb),
            "PRON" => Some(Self::Pron),
            _ => None,
        }
    }

    /// Returns the canonical part-of-speech tag string.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Noun => "NOUN",
            Self::Adj => "ADJ",
            Self::Verb => "VERB",
            Self::Pron => "PRON",
        }
    }
}

impl fmt::Display for PartOfSpeech {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Inflectional slot represented as an ordered list of `(Feature, Value)` pairs.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub struct Slot {
    /// Ordered feature-value pairs displayed as `Feature=Value|...`.
    pub features: Vec<(Feature, Value)>,
}

impl Slot {
    /// Builds a validated, canonically ordered slot.
    pub fn new(mut features: Vec<(Feature, Value)>) -> Result<Self, String> {
        if features.is_empty() {
            return Err("slot must contain at least one feature".to_string());
        }
        features.sort_by_key(|(f, _)| *f);
        let mut seen = BTreeSet::new();
        for &(feature, value) in &features {
            if !seen.insert(feature) {
                return Err(format!("duplicate feature '{}' in slot", feature.as_str()));
            }
            if !value.valid_for(feature) {
                return Err(format!(
                    "value '{}' is not valid for feature '{}'",
                    value.as_str(),
                    feature.as_str()
                ));
            }
        }
        Ok(Self { features })
    }

    /// Parses a UD-style slot string such as `Case=Dat|Number=Plur`.
    pub fn parse(s: &str) -> Result<Self, String> {
        if s.is_empty() {
            return Err("slot string must not be empty".to_string());
        }
        let mut features = Vec::new();
        for part in s.split('|') {
            let (raw_feat, raw_val) = part
                .split_once('=')
                .ok_or_else(|| format!("invalid slot segment '{part}': expected Feature=Value"))?;
            let feature = Feature::parse(raw_feat)
                .ok_or_else(|| format!("unknown feature '{raw_feat}' in slot '{s}'"))?;
            let value = Value::parse_for(feature, raw_val).ok_or_else(|| {
                format!(
                    "invalid value '{raw_val}' for feature '{}' in slot '{s}'",
                    feature.as_str()
                )
            })?;
            features.push((feature, value));
        }
        Self::new(features)
    }

    /// Validates that internal features are non-empty, unique, valid, and sorted.
    pub fn validate(&self) -> Result<(), String> {
        if self.features.is_empty() {
            return Err("slot must contain at least one feature".to_string());
        }
        let mut prev: Option<Feature> = None;
        for &(feature, value) in &self.features {
            if let Some(p) = prev
                && feature <= p
            {
                return Err(format!(
                    "slot features are not strictly ordered at '{}'",
                    feature.as_str()
                ));
            }
            if !value.valid_for(feature) {
                return Err(format!(
                    "value '{}' is not valid for feature '{}'",
                    value.as_str(),
                    feature.as_str()
                ));
            }
            prev = Some(feature);
        }
        Ok(())
    }
}

impl fmt::Display for Slot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (idx, (feature, value)) in self.features.iter().enumerate() {
            if idx > 0 {
                f.write_str("|")?;
            }
            write!(f, "{}={}", feature.as_str(), value.as_str())?;
        }
        Ok(())
    }
}

/// Definition of a feature value and its Wiktionary tag aliases.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ValueDef {
    /// Canonical feature value.
    pub id: Value,
    /// True when the value is implied structurally rather than emitted as a Wiktionary tag.
    pub implied: bool,
    /// One-to-one Wiktionary form tag strings mapped to this value.
    pub wiktionary: Vec<String>,
}

/// Definition of a morphological feature in `tags.toml`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FeatureDef {
    /// Canonical feature name.
    pub id: Feature,
    /// True for Wurda-local features outside standard Universal Dependencies.
    pub local: bool,
    /// Allowed values for this feature.
    pub values: Vec<ValueDef>,
}

/// Compiled tag set loaded from `tags.toml`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TagSet {
    /// Schema format version (`1`).
    pub format_version: u16,
    /// Wiktionary metadata or annotation tags ignored during slot comparison.
    pub ignored_wiktionary_tags: Vec<String>,
    /// Declared morphological features and values.
    pub features: Vec<FeatureDef>,
    /// Fixed slot display order per part of speech.
    pub slot_order: BTreeMap<PartOfSpeech, Vec<Slot>>,
}

impl TagSet {
    /// Validates tag set invariants, naming the offending field path on error.
    pub fn validate(&self, prefix: &str) -> Result<(), (String, String)> {
        if self.format_version != 1 {
            return Err((
                format!("{prefix}.format_version"),
                format!("unsupported format_version {}", self.format_version),
            ));
        }
        if self.features.is_empty() {
            return Err((
                format!("{prefix}.feature"),
                "at least one feature must be defined".to_string(),
            ));
        }

        let mut seen_features = BTreeSet::new();
        let mut seen_wikt_tags = BTreeSet::new();
        let mut declared: BTreeMap<Feature, BTreeSet<Value>> = BTreeMap::new();

        for (fi, feat) in self.features.iter().enumerate() {
            if !seen_features.insert(feat.id) {
                return Err((
                    format!("{prefix}.feature[{fi}].id"),
                    format!("duplicate feature '{}'", feat.id.as_str()),
                ));
            }
            let mut seen_vals = BTreeSet::new();
            for (vi, val) in feat.values.iter().enumerate() {
                if !val.id.valid_for(feat.id) {
                    return Err((
                        format!("{prefix}.feature[{fi}].value[{vi}].id"),
                        format!(
                            "value '{}' does not belong to feature '{}'",
                            val.id.as_str(),
                            feat.id.as_str()
                        ),
                    ));
                }
                if !seen_vals.insert(val.id) {
                    return Err((
                        format!("{prefix}.feature[{fi}].value[{vi}].id"),
                        format!("duplicate value '{}'", val.id.as_str()),
                    ));
                }
                if val.implied && !val.wiktionary.is_empty() {
                    return Err((
                        format!("{prefix}.feature[{fi}].value[{vi}].wiktionary"),
                        "implied = true cannot be combined with non-empty wiktionary tags"
                            .to_string(),
                    ));
                }
                if !val.implied && val.wiktionary.is_empty() {
                    return Err((
                        format!("{prefix}.feature[{fi}].value[{vi}].wiktionary"),
                        "wiktionary mapping list must not be empty unless implied = true"
                            .to_string(),
                    ));
                }
                for (wi, wikt) in val.wiktionary.iter().enumerate() {
                    if wikt.is_empty() {
                        return Err((
                            format!("{prefix}.feature[{fi}].value[{vi}].wiktionary[{wi}]"),
                            "wiktionary tag must not be empty".to_string(),
                        ));
                    }
                    if !seen_wikt_tags.insert(wikt.as_str()) {
                        return Err((
                            format!("{prefix}.feature[{fi}].value[{vi}].wiktionary[{wi}]"),
                            format!("duplicate wiktionary tag mapping '{wikt}'"),
                        ));
                    }
                }
            }
            declared.insert(feat.id, seen_vals);
        }

        for (pos, slots) in &self.slot_order {
            if slots.is_empty() {
                return Err((
                    format!("{prefix}.slot_order.{}", pos.as_str()),
                    "slot list must not be empty".to_string(),
                ));
            }
            let mut seen_slots = BTreeSet::new();
            for (si, slot) in slots.iter().enumerate() {
                let path = format!("{prefix}.slot_order.{}[{si}]", pos.as_str());
                if let Err(msg) = slot.validate() {
                    return Err((path, msg));
                }
                for &(feat, val) in &slot.features {
                    let Some(vals) = declared.get(&feat) else {
                        return Err((
                            path,
                            format!(
                                "slot '{}' references undeclared feature '{}'",
                                slot,
                                feat.as_str()
                            ),
                        ));
                    };
                    if !vals.contains(&val) {
                        return Err((
                            path,
                            format!(
                                "slot '{}' references undeclared value '{}' for feature '{}'",
                                slot,
                                val.as_str(),
                                feat.as_str()
                            ),
                        ));
                    }
                }
                if !seen_slots.insert(slot) {
                    return Err((path, format!("duplicate slot '{slot}'")));
                }
            }
        }
        Ok(())
    }

    /// Maps a Wiktionary form tag string to a `(Feature, Value)` pair, if registered.
    pub fn map_wiktionary_tag(&self, tag: &str) -> Option<(Feature, Value)> {
        for feat in &self.features {
            for val in &feat.values {
                if val.wiktionary.iter().any(|w| w == tag) {
                    return Some((feat.id, val.id));
                }
            }
        }
        None
    }

    /// Returns the display order index of `slot` for `pos`, if listed.
    pub fn slot_index(&self, pos: PartOfSpeech, slot: &Slot) -> Option<usize> {
        self.slot_order
            .get(&pos)
            .and_then(|list| list.iter().position(|s| s == slot))
    }
}
