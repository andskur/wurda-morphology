#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! Wurda Morphology engine crate: tag set, paradigm table format, and `WURDATP\0` loader.

use std::collections::BTreeMap;
use std::sync::OnceLock;

pub mod analyse;
pub mod compare;
pub mod error;
pub mod generate;
pub mod names;
pub mod rules;
pub mod tablepack;
pub mod tables;
pub mod tags;

#[cfg(feature = "authoring")]
pub mod authoring;

#[cfg(feature = "authoring")]
use authoring::compiler as authoring_compiler;

pub use analyse::{AnalyseRequest, Analysis};
use analyse::{SuffixTrie, build_suffix_index};
pub use compare::{Difference, DifferenceKind, ReferenceForm};
pub use error::MorphError;
pub use generate::GenerateRequest;
pub use names::{
    FemaleEndingWarning, FemaleRule, FirstElement, FirstElementRule, NameRequest, NameResult,
    NameRules, NameWarning, PartOrigin, SecondElement,
};
use rules::CompiledRule;
pub use rules::{ContextAtom, JunctionRule, Quantifier, RuleAction, RuleMode, parse_context};
pub use tables::{
    AcceptedDifference, ClassInfo, ClassSlot, Ending, Form, LanguageInfo, LanguageTable, Origin,
    Override, Paradigm, PrincipalParts, Row, StemRule, TablePackPayload,
};
pub use tags::{Feature, FeatureDef, Gender, PartOfSpeech, Slot, TagSet, Value, ValueDef};

/// Maximum lemma or inflected form length in Unicode scalar values.
pub const MAX_LEMMA_OR_FORM_CHARS: usize = 48;
/// Default maximum number of candidate analyses returned.
pub const DEFAULT_MAX_ANALYSES: u8 = 10;
/// Hard upper bound on candidate analyses returned.
pub const MAX_ANALYSES: u8 = 20;
/// Maximum number of per-lemma overrides allowed on one request.
pub const MAX_OVERRIDES_PER_ENTRY: usize = 256;

static BUILTIN_PACK: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/builtin.wurdatp"));
static BUILTIN_MORPHOLOGY: OnceLock<Morphology> = OnceLock::new();

/// Returns the crate version string.
pub const fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Pre-compiled per-language rule and class-rule index built on table pack load.
#[derive(Clone, Debug)]
pub(crate) struct CompiledLanguage {
    pub(crate) rules: Vec<CompiledRule>,
    pub(crate) class_index: BTreeMap<String, usize>,
    pub(crate) class_rules: Vec<Vec<usize>>,
    pub(crate) class_non_junction_rules: Vec<Vec<usize>>,
    pub(crate) suffix_trie: SuffixTrie,
    pub(crate) class_lemma_suffixes: Vec<Vec<String>>,
}

/// Immutable, deterministic morphology engine backed by a loaded table pack.
#[derive(Clone, Debug)]
pub struct Morphology {
    version: String,
    payload: TablePackPayload,
    language_infos: Vec<LanguageInfo>,
    compiled_languages: Vec<CompiledLanguage>,
}

impl Morphology {
    /// Returns the compiled-in default morphology engine instance.
    ///
    /// # Panics
    ///
    /// Never panics in valid builds because `build.rs` decodes and validates the embedded
    /// `WURDATP\0` pack before emitting it; panics only if the compiled-in asset were
    /// externally corrupted after build.
    pub fn builtin() -> &'static Morphology {
        BUILTIN_MORPHOLOGY.get_or_init(|| match Self::from_table_pack(BUILTIN_PACK) {
            Ok(engine) => engine,
            Err(err) => panic!("compiled-in table pack must be valid: {err}"),
        })
    }

    /// Loads a morphology engine from `WURDATP\0` table pack bytes without disk I/O.
    pub fn from_table_pack(bytes: &[u8]) -> Result<Self, MorphError> {
        let (version, payload) = tablepack::decode_table_pack(bytes)?;
        let language_infos = payload
            .languages
            .iter()
            .map(|lang| LanguageInfo {
                id: lang.language.clone(),
                class_count: lang.classes.len(),
            })
            .collect();
        let compiled_languages = compile_languages(&payload.languages)?;
        Ok(Self {
            version,
            payload,
            language_infos,
            compiled_languages,
        })
    }

    /// Returns the content version string recorded in the loaded table pack.
    pub fn table_pack_version(&self) -> &str {
        &self.version
    }

    /// Returns the compiled UD + Wurda feature tag set and slot orders.
    pub fn tags(&self) -> &TagSet {
        &self.payload.tags
    }

    /// Lists all languages present in the loaded table pack in deterministic order.
    pub fn languages(&self) -> &[LanguageInfo] {
        &self.language_infos
    }

    /// Lists all paradigm classes defined for `language`.
    pub fn classes(&self, language: &str) -> Result<&[ClassInfo], MorphError> {
        self.find_language(language)
            .map(|lang| lang.classes.as_slice())
    }

    /// Returns a single paradigm class by ID for `language`.
    pub fn class(&self, language: &str, class_id: &str) -> Result<&ClassInfo, MorphError> {
        let lang = self.find_language(language)?;
        lang.classes
            .iter()
            .find(|c| c.id == class_id)
            .ok_or_else(|| MorphError::UnknownClass {
                id: class_id.to_string(),
            })
    }

    /// Lists all junction rules defined for `language`.
    pub fn rules(&self, language: &str) -> Result<&[JunctionRule], MorphError> {
        self.find_language(language)
            .map(|lang| lang.rules.as_slice())
    }

    /// Returns named letter/sound classes used by junction rule contexts for `language`.
    pub fn rule_classes(
        &self,
        language: &str,
    ) -> Result<&std::collections::BTreeMap<String, Vec<String>>, MorphError> {
        self.find_language(language).map(|lang| &lang.rule_classes)
    }

    /// Lists accepted Wiktionary comparison differences for `language`.
    pub fn accepted(&self, language: &str) -> Result<&[AcceptedDifference], MorphError> {
        self.find_language(language)
            .map(|lang| lang.accepted.as_slice())
    }

    /// Generates the full paradigm for a lemma, class, optional principal parts, and overrides.
    pub fn generate(&self, req: &GenerateRequest<'_>) -> Result<Paradigm, MorphError> {
        generate::generate_paradigm(self, req)
    }

    /// Analyses an inflected surface form into ranked candidate lemmas, classes, and slots.
    pub fn analyse(&self, req: &AnalyseRequest<'_>) -> Result<Vec<Analysis>, MorphError> {
        analyse::analyse_form(self, req)
    }

    /// Joins two name elements into a dithematic name and generates its full paradigm.
    pub fn compound_name(&self, req: &NameRequest<'_>) -> Result<NameResult, MorphError> {
        names::compound_name(self, req)
    }

    /// Returns the compiled name-compounding rule tables for `language`.
    pub fn name_rules(&self, language: &str) -> Result<&NameRules, MorphError> {
        self.find_language(language).map(|lang| &lang.name_rules)
    }

    /// Compares a generated paradigm against Wiktionary reference forms slot by slot after NFC.
    pub fn compare(&self, generated: &Paradigm, reference: &[ReferenceForm]) -> Vec<Difference> {
        compare::compare_paradigm(generated, reference)
    }

    /// Drops differences already accounted for in `language`'s `accepted.toml` table.
    ///
    /// `entry_id` should use the Lexicon `<lang>/<slug>-<n>` identifier convention.
    pub fn filter_accepted_differences(
        &self,
        language: &str,
        entry_id: &str,
        diffs: Vec<Difference>,
    ) -> Result<Vec<Difference>, MorphError> {
        let lang = self.find_language(language)?;
        Ok(diffs
            .into_iter()
            .filter(|d| !compare::is_accepted_diff(&lang.accepted, entry_id, d))
            .collect())
    }

    pub(crate) fn find_language_compiled(
        &self,
        language: &str,
    ) -> Result<(&LanguageTable, &CompiledLanguage), MorphError> {
        self.payload
            .languages
            .iter()
            .zip(self.compiled_languages.iter())
            .find(|(lang, _)| lang.language == language)
            .ok_or_else(|| MorphError::UnknownLanguage {
                id: language.to_string(),
            })
    }

    fn find_language(&self, language: &str) -> Result<&LanguageTable, MorphError> {
        self.payload
            .languages
            .iter()
            .find(|lang| lang.language == language)
            .ok_or_else(|| MorphError::UnknownLanguage {
                id: language.to_string(),
            })
    }
}

fn compile_languages(languages: &[LanguageTable]) -> Result<Vec<CompiledLanguage>, MorphError> {
    let mut compiled = Vec::with_capacity(languages.len());
    for lang in languages {
        let mut rules = Vec::with_capacity(lang.rules.len());
        let mut rule_idx_by_id = BTreeMap::new();
        for (ri, rule) in lang.rules.iter().enumerate() {
            let compiled_rule =
                rule.compile(&lang.rule_classes)
                    .map_err(|detail| MorphError::TablePack {
                        detail: format!("rule '{}': {detail}", rule.id),
                    })?;
            rule_idx_by_id.insert(rule.id.as_str(), ri);
            rules.push(compiled_rule);
        }

        let mut class_index = BTreeMap::new();
        let mut class_rules = Vec::with_capacity(lang.classes.len());
        let mut class_non_junction_rules = Vec::with_capacity(lang.classes.len());
        for (ci, cls) in lang.classes.iter().enumerate() {
            class_index.insert(cls.id.clone(), ci);
            let mut indices = Vec::with_capacity(cls.rules.len());
            let mut non_junction_indices = Vec::new();
            for rule_id in &cls.rules {
                let Some(&ri) = rule_idx_by_id.get(rule_id.as_str()) else {
                    return Err(MorphError::TablePack {
                        detail: format!("class '{}' references unknown rule '{rule_id}'", cls.id),
                    });
                };
                indices.push(ri);
                if !rules[ri].match_pattern.contains('+') && !rules[ri].replace.is_empty() {
                    non_junction_indices.push(ri);
                }
            }
            class_rules.push(indices);
            class_non_junction_rules.push(non_junction_indices);
        }

        let (suffix_trie, class_lemma_suffixes) = build_suffix_index(lang, &rules, &class_rules);

        compiled.push(CompiledLanguage {
            rules,
            class_index,
            class_rules,
            class_non_junction_rules,
            suffix_trie,
            class_lemma_suffixes,
        });
    }
    Ok(compiled)
}
