//! Paradigm generator implementing stem extraction, junction rules, and overrides.

use unicode_normalization::UnicodeNormalization;

use crate::error::MorphError;
use crate::rules::{CompiledRule, RuleMode};
use crate::tables::{
    ClassInfo, Form, LanguageTable, Origin, Override, Paradigm, PrincipalParts, Row, StemRule,
};
use crate::tags::{Feature, Gender, PartOfSpeech, Slot, TagSet, Value};
use crate::{CompiledLanguage, MAX_LEMMA_OR_FORM_CHARS, MAX_OVERRIDES_PER_ENTRY, Morphology};

/// Request parameters for generating a full inflectional paradigm.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GenerateRequest<'a> {
    /// Language tag (for example `"gem-pro"`).
    pub language: &'a str,
    /// Lemma text in Unicode NFC without a leading asterisk (for example `"swerdą"`).
    pub lemma: &'a str,
    /// Inflection class identifier defined in the table pack (for example `"noun.a.n"`).
    pub class: &'a str,
    /// Optional grammatical gender supplied by the lexicon entry; must match the class's
    /// inherent gender when the class specifies one (`class.gender`).
    pub gender: Option<Gender>,
    /// Principal part stems required by strong (`4`) and preterite-present (`3`) verb classes;
    /// must be `None` for non-principal-parts classes.
    pub stems: Option<&'a PrincipalParts>,
    /// Per-lemma overrides applied after table generation (`Full` first, then `Forms`/`Add`/`Defective`).
    pub overrides: &'a [Override],
}

enum DerivedStems {
    Single(String),
    Strong {
        present: String,
        past_sing: String,
        past_plur: String,
        past_participle: String,
    },
    PreteritePresent {
        present: String,
        past_sing: String,
        past_plur: String,
    },
    Full,
}

struct NormalizedStems {
    present: String,
    past_sing: String,
    past_plur: String,
    past_participle: String,
}

enum NormalizedOverride {
    Forms { slot: Slot, forms: Vec<String> },
    Add { slot: Slot, form: String },
    Defective { slot: Slot },
    Full { rows: Vec<Row> },
}

pub(crate) fn generate_paradigm(
    engine: &Morphology,
    req: &GenerateRequest<'_>,
) -> Result<Paradigm, MorphError> {
    let (lang, compiled) = engine.find_language_compiled(req.language)?;
    let Some(&class_idx) = compiled.class_index.get(req.class) else {
        return Err(MorphError::UnknownClass {
            id: req.class.to_string(),
        });
    };
    let class = &lang.classes[class_idx];
    let class_rule_indices = &compiled.class_rules[class_idx];

    if req.overrides.len() > MAX_OVERRIDES_PER_ENTRY {
        return Err(MorphError::InputTooLong {
            field: "overrides".to_string(),
            limit: MAX_OVERRIDES_PER_ENTRY,
        });
    }

    let lemma: String = req.lemma.nfc().collect();
    check_max_chars("lemma", &lemma)?;

    if let (Some(expected), Some(actual)) = (class.gender, req.gender)
        && expected != actual
    {
        return Err(MorphError::GenderMismatch {
            class: class.id.clone(),
            expected,
            actual,
        });
    }

    let stems = normalize_and_check_stems(req.stems)?;
    if !matches!(class.stem, StemRule::PrincipalParts { .. }) && stems.is_some() {
        return Err(MorphError::BadOverride {
            slot: "stems".to_string(),
        });
    }

    let overrides = normalize_and_check_overrides(req.overrides)?;
    let derived = derive_stems(&lemma, class, stems.as_ref())?;
    let rows = apply_all_overrides(
        engine.tags(),
        lang,
        compiled,
        class,
        class_rule_indices,
        &lemma,
        &derived,
        overrides,
    )?;

    if rows.is_empty() && class.stem == StemRule::FullOverride {
        return Err(MorphError::MissingStems {
            lemma,
            class: class.id.clone(),
        });
    }

    Ok(Paradigm {
        lemma,
        class: class.id.clone(),
        table_version: engine.table_pack_version().to_string(),
        rows,
    })
}

fn check_max_chars(field: &str, value: &str) -> Result<(), MorphError> {
    if value.chars().count() > MAX_LEMMA_OR_FORM_CHARS {
        return Err(MorphError::InputTooLong {
            field: field.to_string(),
            limit: MAX_LEMMA_OR_FORM_CHARS,
        });
    }
    Ok(())
}

fn normalize_and_check_stems(
    stems: Option<&PrincipalParts>,
) -> Result<Option<NormalizedStems>, MorphError> {
    let Some(pp) = stems else {
        return Ok(None);
    };
    let present: String = pp.present.nfc().collect();
    let past_sing: String = pp.past_sing.nfc().collect();
    let past_plur: String = pp.past_plur.nfc().collect();
    let past_participle: String = pp.past_participle.nfc().collect();
    for s in [&present, &past_sing, &past_plur, &past_participle] {
        check_max_chars("stems", s)?;
    }
    Ok(Some(NormalizedStems {
        present,
        past_sing,
        past_plur,
        past_participle,
    }))
}

fn normalize_and_check_overrides(raw: &[Override]) -> Result<Vec<NormalizedOverride>, MorphError> {
    let mut out = Vec::with_capacity(raw.len());
    for ov in raw {
        match ov {
            Override::Forms { slot, forms } => {
                if forms.is_empty() {
                    return Err(MorphError::BadOverride {
                        slot: slot.to_string(),
                    });
                }
                let mut norm_forms = Vec::with_capacity(forms.len());
                for f in forms {
                    let text: String = f.nfc().collect();
                    check_max_chars("overrides", &text)?;
                    if text.trim().is_empty() {
                        return Err(MorphError::BadOverride {
                            slot: slot.to_string(),
                        });
                    }
                    norm_forms.push(text);
                }
                out.push(NormalizedOverride::Forms {
                    slot: slot.clone(),
                    forms: norm_forms,
                });
            }
            Override::Add { slot, form } => {
                let text: String = form.nfc().collect();
                check_max_chars("overrides", &text)?;
                if text.trim().is_empty() {
                    return Err(MorphError::BadOverride {
                        slot: slot.to_string(),
                    });
                }
                out.push(NormalizedOverride::Add {
                    slot: slot.clone(),
                    form: text,
                });
            }
            Override::Defective { slot } => {
                out.push(NormalizedOverride::Defective { slot: slot.clone() });
            }
            Override::Full { rows } => {
                let mut norm_rows = Vec::with_capacity(rows.len());
                for row in rows {
                    let mut norm_forms = Vec::with_capacity(row.forms.len());
                    for f in &row.forms {
                        let text: String = f.text.nfc().collect();
                        check_max_chars("overrides", &text)?;
                        if text.trim().is_empty() {
                            return Err(MorphError::BadOverride {
                                slot: row.slot.to_string(),
                            });
                        }
                        norm_forms.push(Form {
                            text,
                            runic_text: f.runic_text.as_ref().map(|rt| rt.nfc().collect()),
                            origin: Origin::Override,
                            rules: f.rules.clone(),
                        });
                    }
                    norm_rows.push(Row {
                        slot: row.slot.clone(),
                        forms: norm_forms,
                    });
                }
                out.push(NormalizedOverride::Full { rows: norm_rows });
            }
        }
    }
    Ok(out)
}

fn derive_stems(
    lemma: &str,
    class: &ClassInfo,
    stems: Option<&NormalizedStems>,
) -> Result<DerivedStems, MorphError> {
    if class.stem == StemRule::FullOverride {
        return Ok(DerivedStems::Full);
    }

    if let Some(expected) = &class.lemma_ending
        && !lemma.ends_with(expected.as_str())
    {
        return Err(MorphError::LemmaClassMismatch {
            lemma: lemma.to_string(),
            class: class.id.clone(),
            expected_ending: expected.clone(),
        });
    }

    match &class.stem {
        StemRule::Strip { strip } => {
            let Some(stem) = lemma.strip_suffix(strip.as_str()) else {
                return Err(MorphError::LemmaClassMismatch {
                    lemma: lemma.to_string(),
                    class: class.id.clone(),
                    expected_ending: strip.clone(),
                });
            };
            if stem.is_empty() {
                return Err(MorphError::LemmaClassMismatch {
                    lemma: lemma.to_string(),
                    class: class.id.clone(),
                    expected_ending: strip.clone(),
                });
            }
            Ok(DerivedStems::Single(stem.to_string()))
        }
        StemRule::StripAny { strip_any } => {
            let expected = class
                .lemma_ending
                .clone()
                .unwrap_or_else(|| strip_any.join("/"));
            let Some(stem) = strip_any
                .iter()
                .find_map(|suffix| lemma.strip_suffix(suffix.as_str()))
            else {
                return Err(MorphError::LemmaClassMismatch {
                    lemma: lemma.to_string(),
                    class: class.id.clone(),
                    expected_ending: expected,
                });
            };
            if stem.is_empty() {
                return Err(MorphError::LemmaClassMismatch {
                    lemma: lemma.to_string(),
                    class: class.id.clone(),
                    expected_ending: expected,
                });
            }
            Ok(DerivedStems::Single(stem.to_string()))
        }
        StemRule::PrincipalParts { count } => {
            let Some(pp) = stems else {
                return Err(MorphError::MissingStems {
                    lemma: lemma.to_string(),
                    class: class.id.clone(),
                });
            };
            if pp.present.trim().is_empty()
                || pp.past_sing.trim().is_empty()
                || pp.past_plur.trim().is_empty()
                || (*count == 4 && pp.past_participle.trim().is_empty())
            {
                return Err(MorphError::MissingStems {
                    lemma: lemma.to_string(),
                    class: class.id.clone(),
                });
            }
            if *count == 3 {
                Ok(DerivedStems::PreteritePresent {
                    present: pp.present.clone(),
                    past_sing: pp.past_sing.clone(),
                    past_plur: pp.past_plur.clone(),
                })
            } else {
                Ok(DerivedStems::Strong {
                    present: pp.present.clone(),
                    past_sing: pp.past_sing.clone(),
                    past_plur: pp.past_plur.clone(),
                    past_participle: pp.past_participle.clone(),
                })
            }
        }
        StemRule::FullOverride => Ok(DerivedStems::Full),
    }
}

fn slot_has(slot: &Slot, feature: Feature, value: Value) -> bool {
    slot.features.contains(&(feature, value))
}

pub(crate) fn uses_present_stem(count: u8, slot: &Slot) -> bool {
    if count == 3 {
        slot_has(slot, Feature::VerbForm, Value::Inf)
            || slot_has(slot, Feature::Tense, Value::Pres)
                && (slot_has(slot, Feature::VerbForm, Value::Part)
                    || slot_has(slot, Feature::Mood, Value::Sub)
                    || (slot_has(slot, Feature::Mood, Value::Ind)
                        && !slot_has(slot, Feature::Number, Value::Sing)))
    } else {
        slot_has(slot, Feature::VerbForm, Value::Inf) || slot_has(slot, Feature::Tense, Value::Pres)
    }
}

fn select_stem<'a>(derived: &'a DerivedStems, slot: &Slot) -> &'a str {
    match derived {
        DerivedStems::Single(stem) => stem,
        DerivedStems::Strong {
            present,
            past_sing,
            past_plur,
            past_participle,
        } => {
            if uses_present_stem(4, slot) {
                present
            } else if slot_has(slot, Feature::Tense, Value::Past)
                && slot_has(slot, Feature::VerbForm, Value::Part)
            {
                past_participle
            } else if slot_has(slot, Feature::Mood, Value::Ind)
                && slot_has(slot, Feature::Number, Value::Sing)
                && slot_has(slot, Feature::Tense, Value::Past)
                && !(slot_has(slot, Feature::Voice, Value::Mid)
                    && slot_has(slot, Feature::Person, Value::First))
            {
                past_sing
            } else {
                past_plur
            }
        }
        DerivedStems::PreteritePresent {
            present,
            past_sing,
            past_plur,
        } => {
            if uses_present_stem(3, slot) {
                present
            } else if slot_has(slot, Feature::Mood, Value::Ind)
                && slot_has(slot, Feature::Number, Value::Sing)
                && slot_has(slot, Feature::Tense, Value::Pres)
            {
                past_sing
            } else {
                past_plur
            }
        }
        DerivedStems::Full => "",
    }
}

fn build_base_rows(
    lang: &LanguageTable,
    compiled: &CompiledLanguage,
    class: &ClassInfo,
    class_rule_indices: &[usize],
    derived: &DerivedStems,
) -> Vec<Row> {
    let mut rows = Vec::with_capacity(class.slots.len());
    for class_slot in &class.slots {
        let stem = select_stem(derived, &class_slot.slot);
        let mut forms: Vec<Form> = Vec::with_capacity(class_slot.endings.len());
        for ending in &class_slot.endings {
            let joined = format!("{stem}+{}", ending.text);
            let runic_results = ending.runic_text.as_ref().map(|rt| {
                let r_joined = format!("{stem}+{rt}");
                apply_rules_forward(
                    class_rule_indices,
                    &compiled.rules,
                    &lang.rule_classes,
                    &r_joined,
                )
            });
            for (idx, (text, rules)) in apply_rules_forward(
                class_rule_indices,
                &compiled.rules,
                &lang.rule_classes,
                &joined,
            )
            .into_iter()
            .enumerate()
            {
                if !forms.iter().any(|existing| existing.text == text) {
                    let runic_text = runic_results
                        .as_ref()
                        .and_then(|rr| rr.get(idx).or_else(|| rr.first()))
                        .map(|(rt, _)| rt.clone())
                        .filter(|rt| rt != &text);
                    forms.push(Form {
                        text,
                        runic_text,
                        origin: Origin::Generated,
                        rules,
                    });
                }
            }
        }
        rows.push(Row {
            slot: class_slot.slot.clone(),
            forms,
        });
    }
    rows
}

pub(crate) fn apply_rules_forward(
    class_rule_indices: &[usize],
    rules: &[CompiledRule],
    rule_classes: &std::collections::BTreeMap<String, Vec<String>>,
    initial_joined: &str,
) -> Vec<(String, Vec<String>)> {
    let mut candidates = vec![(initial_joined.to_string(), Vec::new())];
    for &ri in class_rule_indices {
        apply_rule_to_candidates(&mut candidates, &rules[ri], rule_classes);
    }
    candidates
        .into_iter()
        .map(|(raw, applied)| (strip_junction_to_nfc(&raw), applied))
        .collect()
}

fn strip_junction_to_nfc(raw: &str) -> String {
    if raw.contains('+') {
        raw.chars().filter(|&c| c != '+').nfc().collect()
    } else {
        raw.nfc().collect()
    }
}

fn apply_rule_to_candidates(
    candidates: &mut Vec<(String, Vec<String>)>,
    rule: &CompiledRule,
    classes: &std::collections::BTreeMap<String, Vec<String>>,
) {
    let mut idx = 0;
    while idx < candidates.len() {
        if let Some(rewritten) = rule.apply(&candidates[idx].0, classes) {
            let mut updated_rules = candidates[idx].1.clone();
            updated_rules.push(rule.id.clone());
            match rule.mode {
                RuleMode::Replace => {
                    candidates[idx] = (rewritten, updated_rules);
                    idx += 1;
                }
                RuleMode::Variant => {
                    candidates.insert(idx + 1, (rewritten, updated_rules));
                    idx += 2;
                }
            }
        } else {
            idx += 1;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn apply_all_overrides(
    tags: &TagSet,
    lang: &LanguageTable,
    compiled: &CompiledLanguage,
    class: &ClassInfo,
    class_rule_indices: &[usize],
    lemma: &str,
    derived: &DerivedStems,
    overrides: Vec<NormalizedOverride>,
) -> Result<Vec<Row>, MorphError> {
    let mut full_rows: Option<Vec<Row>> = None;
    let mut rest = Vec::with_capacity(overrides.len());

    for ov in overrides {
        match ov {
            NormalizedOverride::Full { rows } => {
                if full_rows.is_some() {
                    return Err(MorphError::BadOverride {
                        slot: "<full>".to_string(),
                    });
                }
                full_rows = Some(build_full_override_rows(tags, class.pos, rows)?);
            }
            other => rest.push(other),
        }
    }

    let mut rows = match full_rows {
        Some(rows) => rows,
        None => {
            if matches!(derived, DerivedStems::Full) {
                return Err(MorphError::MissingStems {
                    lemma: lemma.to_string(),
                    class: class.id.clone(),
                });
            }
            build_base_rows(lang, compiled, class, class_rule_indices, derived)
        }
    };

    for ov in rest {
        match ov {
            NormalizedOverride::Forms { slot, forms } => {
                let row = find_row_mut(&mut rows, &slot)?;
                let mut replacement: Vec<Form> = Vec::with_capacity(forms.len());
                for text in forms {
                    if !replacement.iter().any(|existing| existing.text == text) {
                        replacement.push(Form {
                            text,
                            runic_text: None,
                            origin: Origin::Override,
                            rules: Vec::new(),
                        });
                    }
                }
                row.forms = replacement;
            }
            NormalizedOverride::Add { slot, form } => {
                let row = find_row_mut(&mut rows, &slot)?;
                if !row.forms.iter().any(|existing| existing.text == form) {
                    row.forms.push(Form {
                        text: form,
                        runic_text: None,
                        origin: Origin::Override,
                        rules: Vec::new(),
                    });
                }
            }
            NormalizedOverride::Defective { slot } => {
                let row = find_row_mut(&mut rows, &slot)?;
                row.forms.clear();
            }
            NormalizedOverride::Full { .. } => {}
        }
    }
    Ok(rows)
}

fn build_full_override_rows(
    tags: &TagSet,
    pos: PartOfSpeech,
    full_rows: Vec<Row>,
) -> Result<Vec<Row>, MorphError> {
    let mut indexed: Vec<(usize, Row)> = Vec::with_capacity(full_rows.len());
    for row in full_rows {
        let Some(slot_idx) = tags.slot_index(pos, &row.slot) else {
            return Err(MorphError::BadOverride {
                slot: row.slot.to_string(),
            });
        };
        if indexed
            .iter()
            .any(|(existing_idx, _)| *existing_idx == slot_idx)
        {
            return Err(MorphError::BadOverride {
                slot: row.slot.to_string(),
            });
        }
        let mut forms: Vec<Form> = Vec::with_capacity(row.forms.len());
        for f in row.forms {
            if !forms.iter().any(|existing| existing.text == f.text) {
                forms.push(f);
            }
        }
        indexed.push((
            slot_idx,
            Row {
                slot: row.slot,
                forms,
            },
        ));
    }
    indexed.sort_by_key(|(idx, _)| *idx);
    Ok(indexed.into_iter().map(|(_, row)| row).collect())
}

fn find_row_mut<'a>(rows: &'a mut [Row], slot: &Slot) -> Result<&'a mut Row, MorphError> {
    rows.iter_mut()
        .find(|row| row.slot == *slot)
        .ok_or_else(|| MorphError::BadOverride {
            slot: slot.to_string(),
        })
}
