//! Error types and machine-readable error codes for the Morphology engine.

use core::fmt;

use crate::tags::Gender;

/// Error returned by the Morphology runtime engine and table pack loader.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MorphError {
    /// No tables exist for the requested language ID.
    UnknownLanguage {
        /// Requested language identifier.
        id: String,
    },
    /// The requested inflection class is missing for the language.
    UnknownClass {
        /// Requested inflection class identifier.
        id: String,
    },
    /// The lemma does not end as the class expects.
    LemmaClassMismatch {
        /// Input lemma that failed the ending check.
        lemma: String,
        /// Target inflection class identifier.
        class: String,
        /// Ending expected by the class.
        expected_ending: String,
    },
    /// A strong or preterite-present verb request lacks principal parts.
    MissingStems {
        /// Input lemma missing principal parts.
        lemma: String,
        /// Target verb inflection class identifier.
        class: String,
    },
    /// An override references a slot that the class does not define.
    BadOverride {
        /// Offending slot string.
        slot: String,
    },
    /// An input exceeded a configured engine limit.
    InputTooLong {
        /// Offending input field name.
        field: String,
        /// Configured upper limit in scalar values or items.
        limit: usize,
    },
    /// Requested grammatical gender conflicts with the class's inherent gender.
    GenderMismatch {
        /// Target inflection class identifier.
        class: String,
        /// Inherent gender required by the class.
        expected: Gender,
        /// Conflicting gender supplied in the request.
        actual: Gender,
    },
    /// A name-compounding element or gender switch is not supported by data or rules.
    UnsupportedNameElement {
        /// Which part failed (`"first"` or `"second"`).
        part: String,
        /// Human-readable reason explaining the refusal.
        reason: String,
    },
    /// Table pack decoding, integrity verification, or validation failed.
    TablePack {
        /// Detailed reason naming the offending header or payload field.
        detail: String,
    },
}

impl MorphError {
    /// Returns the stable machine-readable error code defined by the specification.
    pub const fn code(&self) -> &'static str {
        match self {
            Self::UnknownLanguage { .. } => "unknown_language",
            Self::UnknownClass { .. } => "unknown_class",
            Self::LemmaClassMismatch { .. } => "lemma_class_mismatch",
            Self::MissingStems { .. } => "missing_stems",
            Self::BadOverride { .. } => "bad_override",
            Self::InputTooLong { .. } => "input_too_long",
            Self::GenderMismatch { .. } => "gender_mismatch",
            Self::UnsupportedNameElement { .. } => "unsupported_name_element",
            Self::TablePack { .. } => "table_pack",
        }
    }
}

impl fmt::Display for MorphError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownLanguage { id } => write!(f, "unknown_language: no tables for '{id}'"),
            Self::UnknownClass { id } => write!(f, "unknown_class: class '{id}' not found"),
            Self::LemmaClassMismatch {
                lemma,
                class,
                expected_ending,
            } => write!(
                f,
                "lemma_class_mismatch: lemma '{lemma}' for class '{class}' must end with '{expected_ending}'"
            ),
            Self::MissingStems { lemma, class } => write!(
                f,
                "missing_stems: principal parts required for '{lemma}' in class '{class}'"
            ),
            Self::BadOverride { slot } => {
                write!(f, "bad_override: invalid or unknown slot '{slot}'")
            }
            Self::InputTooLong { field, limit } => {
                write!(f, "input_too_long: field '{field}' exceeds limit {limit}")
            }
            Self::GenderMismatch {
                class,
                expected,
                actual,
            } => write!(
                f,
                "gender_mismatch: class '{class}' expects gender '{expected}', got '{actual}'"
            ),
            Self::UnsupportedNameElement { part, reason } => {
                write!(f, "unsupported_name_element ({part}): {reason}")
            }
            Self::TablePack { detail } => write!(f, "table_pack: {detail}"),
        }
    }
}

impl std::error::Error for MorphError {}
