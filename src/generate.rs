//! Paradigm generator implementing stem extraction, junction rules, and overrides.

use unicode_normalization::UnicodeNormalization;

use crate::error::MorphError;
use crate::rules::{JunctionRule, RuleMode};
use crate::tables::{
    ClassInfo, Form, LanguageTable, Origin, Override, Paradigm, PrincipalParts, Row, StemRule,
};
use crate::tags::{Feature, Gender, PartOfSpeech, Slot, TagSet, Value};
use crate::{MAX_LEMMA_OR_FORM_CHARS, MAX_OVERRIDES_PER_ENTRY, Morphology};

/// Request parameters for generating a full inflectional paradigm.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GenerateRequest<'a> {
    /// Language tag (for example `"gem-pro"`).
    pub language: &'a str,
    /// Lemma text in Unicode NFC without a leading asterisk (for example `"swerdą"`).
    pub lemma: &'a str,
    /// Inflection class identifier defined in the table pack (for example `"noun.a.n"`).
    pub class: &'a str,
    /// Optional grammatical gender supplied by the lexicon entry.
    pub gender: Option<Gender>,
    /// Principal part stems required by strong (`4`) and preterite-present (`3`) verb classes.
    pub stems: Option<&'a PrincipalParts>,
    /// Ordered per-lemma overrides applied after table generation.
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

pub(crate) fn generate_paradigm(
    engine: &Morphology,
    req: &GenerateRequest<'_>,
) -> Result<Paradigm, MorphError> {
    validate_request_limits(req)?;
    let lemma: String = req.lemma.nfc().collect();

    let lang = engine.find_language(req.language)?;
    let class = lang
        .classes
        .iter()
        .find(|c| c.id == req.class)
        .ok_or_else(|| MorphError::UnknownClass {
            id: req.class.to_string(),
        })?;

    let derived = derive_stems(&lemma, class, req.stems)?;
    let mut rows = build_base_rows(lang, class, &derived)?;
    apply_overrides(engine.tags(), class.pos, &mut rows, req.overrides)?;

    Ok(Paradigm {
        lemma,
        class: class.id.clone(),
        table_version: engine.table_pack_version().to_string(),
        rows,
    })
}

fn validate_request_limits(req: &GenerateRequest<'_>) -> Result<(), MorphError> {
    check_max_chars("lemma", req.lemma)?;
    if req.overrides.len() > MAX_OVERRIDES_PER_ENTRY {
        return Err(MorphError::InputTooLong {
            field: "overrides".to_string(),
            limit: MAX_OVERRIDES_PER_ENTRY,
        });
    }
    if let Some(stems) = req.stems {
        for s in [
            &stems.present,
            &stems.past_sing,
            &stems.past_plur,
            &stems.past_participle,
        ] {
            check_max_chars("stems", s)?;
        }
    }
    for ov in req.overrides {
        match ov {
            Override::Forms { forms, .. } => {
                for f in forms {
                    check_max_chars("overrides", f)?;
                }
            }
            Override::Add { form, .. } => check_max_chars("overrides", form)?,
            Override::Defective { .. } => {}
            Override::Full { rows } => {
                for row in rows {
                    for f in &row.forms {
                        check_max_chars("overrides", &f.text)?;
                    }
                }
            }
        }
    }
    Ok(())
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

fn derive_stems(
    lemma: &str,
    class: &ClassInfo,
    stems: Option<&PrincipalParts>,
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
            let stem = lemma.strip_suffix(strip.as_str()).ok_or_else(|| {
                MorphError::LemmaClassMismatch {
                    lemma: lemma.to_string(),
                    class: class.id.clone(),
                    expected_ending: strip.clone(),
                }
            })?;
            Ok(DerivedStems::Single(stem.to_string()))
        }
        StemRule::StripAny { strip_any } => {
            let stem = strip_any
                .iter()
                .find_map(|suffix| lemma.strip_suffix(suffix.as_str()))
                .ok_or_else(|| MorphError::LemmaClassMismatch {
                    lemma: lemma.to_string(),
                    class: class.id.clone(),
                    expected_ending: class
                        .lemma_ending
                        .clone()
                        .unwrap_or_else(|| strip_any.join("/")),
                })?;
            Ok(DerivedStems::Single(stem.to_string()))
        }
        StemRule::PrincipalParts { count } => {
            let Some(pp) = stems else {
                return Err(MorphError::MissingStems {
                    lemma: lemma.to_string(),
                    class: class.id.clone(),
                });
            };
            let present: String = pp.present.nfc().collect();
            let past_sing: String = pp.past_sing.nfc().collect();
            let past_plur: String = pp.past_plur.nfc().collect();
            let past_participle: String = pp.past_participle.nfc().collect();
            if present.is_empty()
                || past_sing.is_empty()
                || past_plur.is_empty()
                || (*count == 4 && past_participle.is_empty())
            {
                return Err(MorphError::MissingStems {
                    lemma: lemma.to_string(),
                    class: class.id.clone(),
                });
            }
            if *count == 3 {
                Ok(DerivedStems::PreteritePresent {
                    present,
                    past_sing,
                    past_plur,
                })
            } else {
                Ok(DerivedStems::Strong {
                    present,
                    past_sing,
                    past_plur,
                    past_participle,
                })
            }
        }
        StemRule::FullOverride => Ok(DerivedStems::Full),
    }
}

fn slot_has(slot: &Slot, feature: Feature, value: Value) -> bool {
    slot.features.contains(&(feature, value))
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
            if slot_has(slot, Feature::VerbForm, Value::Inf)
                || slot_has(slot, Feature::Tense, Value::Pres)
            {
                present
            } else if slot_has(slot, Feature::Tense, Value::Past)
                && slot_has(slot, Feature::VerbForm, Value::Part)
            {
                past_participle
            } else if slot_has(slot, Feature::Mood, Value::Ind)
                && slot_has(slot, Feature::Number, Value::Sing)
                && slot_has(slot, Feature::Tense, Value::Past)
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
            if slot_has(slot, Feature::VerbForm, Value::Inf)
                || slot_has(slot, Feature::Tense, Value::Pres)
                    && (slot_has(slot, Feature::VerbForm, Value::Part)
                        || slot_has(slot, Feature::Mood, Value::Sub)
                        || (slot_has(slot, Feature::Mood, Value::Ind)
                            && !slot_has(slot, Feature::Number, Value::Sing)))
            {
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
    class: &ClassInfo,
    derived: &DerivedStems,
) -> Result<Vec<Row>, MorphError> {
    if matches!(derived, DerivedStems::Full) {
        return Ok(Vec::new());
    }

    let mut class_rules = Vec::with_capacity(class.rules.len());
    for rule_id in &class.rules {
        let rule = lang
            .rules
            .iter()
            .find(|r| r.id == *rule_id)
            .ok_or_else(|| MorphError::TablePack {
                detail: format!("class '{}' references unknown rule '{rule_id}'", class.id),
            })?;
        class_rules.push(rule);
    }

    let mut rows = Vec::with_capacity(class.slots.len());
    for class_slot in &class.slots {
        let stem = select_stem(derived, &class_slot.slot);
        let mut forms: Vec<Form> = Vec::new();
        for ending in &class_slot.endings {
            let mut candidates = vec![(format!("{stem}+{}", ending.text), Vec::new())];
            for rule in &class_rules {
                apply_rule_to_candidates(&mut candidates, rule, &lang.rule_classes);
            }
            for (raw, rules) in candidates {
                let text: String = if raw.contains('+') {
                    raw.replace('+', "").nfc().collect()
                } else {
                    raw.nfc().collect()
                };
                if !forms.iter().any(|existing| existing.text == text) {
                    forms.push(Form {
                        text,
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

    Ok(rows)
}

fn apply_rule_to_candidates(
    candidates: &mut Vec<(String, Vec<String>)>,
    rule: &JunctionRule,
    classes: &std::collections::BTreeMap<String, Vec<String>>,
) {
    let mut next = Vec::with_capacity(candidates.len());
    for (text, applied) in candidates.drain(..) {
        if let Some(rewritten) = rule.apply(&text, classes) {
            let mut updated_rules = applied.clone();
            updated_rules.push(rule.id.clone());
            match rule.mode {
                RuleMode::Replace => next.push((rewritten, updated_rules)),
                RuleMode::Variant => {
                    next.push((text, applied));
                    next.push((rewritten, updated_rules));
                }
            }
        } else {
            next.push((text, applied));
        }
    }
    *candidates = next;
}

fn apply_overrides(
    tags: &TagSet,
    pos: PartOfSpeech,
    rows: &mut Vec<Row>,
    overrides: &[Override],
) -> Result<(), MorphError> {
    for ov in overrides {
        match ov {
            Override::Full { rows: full_rows } => {
                *rows = build_full_override_rows(tags, pos, full_rows)?;
            }
            Override::Forms { slot, forms } => {
                let row = find_row_mut(rows, slot)?;
                let mut replacement: Vec<Form> = Vec::with_capacity(forms.len());
                for f in forms {
                    let text: String = f.nfc().collect();
                    if !replacement.iter().any(|existing| existing.text == text) {
                        replacement.push(Form {
                            text,
                            origin: Origin::Override,
                            rules: Vec::new(),
                        });
                    }
                }
                row.forms = replacement;
            }
            Override::Add { slot, form } => {
                let row = find_row_mut(rows, slot)?;
                let text: String = form.nfc().collect();
                if !row.forms.iter().any(|existing| existing.text == text) {
                    row.forms.push(Form {
                        text,
                        origin: Origin::Override,
                        rules: Vec::new(),
                    });
                }
            }
            Override::Defective { slot } => {
                let row = find_row_mut(rows, slot)?;
                row.forms.clear();
            }
        }
    }
    Ok(())
}

fn build_full_override_rows(
    tags: &TagSet,
    pos: PartOfSpeech,
    full_rows: &[Row],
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
        for f in &row.forms {
            let text: String = f.text.nfc().collect();
            if !forms.iter().any(|existing| existing.text == text) {
                forms.push(Form {
                    text,
                    origin: Origin::Override,
                    rules: f.rules.clone(),
                });
            }
        }
        indexed.push((
            slot_idx,
            Row {
                slot: row.slot.clone(),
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
