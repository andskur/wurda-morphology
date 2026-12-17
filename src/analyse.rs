//! Morphological analyser matching inflected forms via a reversed-suffix index.

use std::borrow::Cow;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use unicode_normalization::UnicodeNormalization;

use crate::error::MorphError;
use crate::generate::{apply_rules_forward, uses_present_stem};
use crate::rules::CompiledRule;
use crate::tables::{ClassInfo, LanguageTable, StemRule};
use crate::tags::{Feature, Slot, Value};
use crate::{
    CompiledLanguage, DEFAULT_MAX_ANALYSES, MAX_ANALYSES, MAX_LEMMA_OR_FORM_CHARS, Morphology,
};

const MAX_UNDO_DEPTH: usize = 2;
const MAX_CANDIDATE_STEMS_PER_ENTRY: usize = 16;
const RAW_PRE_NFC_MULTIPLIER: usize = 4;

/// Request parameters for analysing an inflected surface form.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AnalyseRequest<'a> {
    /// Language tag (for example `"gem-pro"`).
    pub language: &'a str,
    /// Inflected surface form in Unicode NFC (or unnormalized text normalized during analysis).
    pub form: &'a str,
    /// Maximum number of candidates to return (`0` uses `DEFAULT_MAX_ANALYSES`, capped at `MAX_ANALYSES`).
    pub max: u8,
}

/// Ranked morphological analysis candidate produced for an inflected surface form.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Analysis {
    /// Reconstructed lemma candidate without leading asterisk.
    pub lemma: String,
    /// Inflection class identifier matching this analysis.
    pub class: String,
    /// Inflectional slot corresponding to the matched ending.
    pub slot: Slot,
    /// Deterministic integer score (`1000 * ending_chars + (900 - 100 * undone_rules)`).
    pub score: u32,
    /// Junction rule IDs that had to be undone to recover `lemma`.
    pub undone_rules: Vec<String>,
}

#[derive(Clone, Debug)]
pub(crate) struct SuffixEntry {
    pub(crate) surface_suffix_chars: usize,
    pub(crate) class_idx: usize,
    pub(crate) slot_idx: usize,
    pub(crate) ending_text: String,
    pub(crate) restored_stem_suffix: String,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct SuffixTrie {
    children: BTreeMap<char, SuffixTrie>,
    entries: Vec<SuffixEntry>,
}

impl SuffixTrie {
    fn insert(&mut self, surface_suffix: &str, entry: SuffixEntry) {
        let mut node = self;
        for ch in surface_suffix.chars().rev() {
            node = node.children.entry(ch).or_default();
        }
        node.entries.push(entry);
    }
}

pub(crate) fn build_suffix_index(
    lang: &LanguageTable,
    rules: &[CompiledRule],
    class_rules: &[Vec<usize>],
) -> (SuffixTrie, Vec<Vec<String>>) {
    let mut trie = SuffixTrie::default();
    let mut class_lemma_suffixes = Vec::with_capacity(lang.classes.len());

    for (class_idx, cls) in lang.classes.iter().enumerate() {
        let lemma_suffixes = lemma_suffixes_for_class(cls);
        let pp_count = match cls.stem {
            StemRule::PrincipalParts { count } => Some(count),
            _ => None,
        };

        if !lemma_suffixes.is_empty() {
            for (slot_idx, class_slot) in cls.slots.iter().enumerate() {
                if let Some(count) = pp_count
                    && !uses_present_stem(count, &class_slot.slot)
                {
                    continue;
                }
                for ending in &class_slot.endings {
                    trie.insert(
                        &ending.text,
                        SuffixEntry {
                            surface_suffix_chars: ending.text.chars().count(),
                            class_idx,
                            slot_idx,
                            ending_text: ending.text.clone(),
                            restored_stem_suffix: String::new(),
                        },
                    );

                    for &ri in &class_rules[class_idx] {
                        let rule = &rules[ri];
                        let Some((match_left, match_right)) = rule.match_pattern.split_once('+')
                        else {
                            continue;
                        };
                        if match_right.contains('+') {
                            continue;
                        }
                        if let Some(ending_tail) = ending.text.strip_prefix(match_right) {
                            let surface_suffix = format!("{}{ending_tail}", rule.replace);
                            let surface_suffix_chars = surface_suffix.chars().count();
                            trie.insert(
                                &surface_suffix,
                                SuffixEntry {
                                    surface_suffix_chars,
                                    class_idx,
                                    slot_idx,
                                    ending_text: ending.text.clone(),
                                    restored_stem_suffix: match_left.to_string(),
                                },
                            );
                        }
                    }
                }
            }
        }

        class_lemma_suffixes.push(lemma_suffixes);
    }

    (trie, class_lemma_suffixes)
}

fn lemma_suffixes_for_class(cls: &ClassInfo) -> Vec<String> {
    match &cls.stem {
        StemRule::Strip { strip } => vec![strip.clone()],
        StemRule::StripAny { strip_any } => strip_any.clone(),
        StemRule::PrincipalParts { .. } => cls
            .slots
            .iter()
            .find(|cs| {
                cs.slot.features.len() == 1
                    && cs.slot.features[0] == (Feature::VerbForm, Value::Inf)
            })
            .and_then(|cs| cs.endings.first())
            .map(|e| vec![e.text.clone()])
            .unwrap_or_default(),
        StemRule::FullOverride => Vec::new(),
    }
}

struct RankedCandidate {
    score: u32,
    has_lemma_ending: bool,
    glide_score: u8,
    class_idx: usize,
    slot_idx: usize,
    analysis: Analysis,
}

pub(crate) fn analyse_form(
    engine: &Morphology,
    req: &AnalyseRequest<'_>,
) -> Result<Vec<Analysis>, MorphError> {
    let cap = if req.max == 0 {
        usize::from(DEFAULT_MAX_ANALYSES)
    } else {
        usize::from(req.max.min(MAX_ANALYSES))
    };
    analyse_form_with_cap(engine, req, Some(cap))
}

#[cfg(test)]
fn analyse_form_unbounded(
    engine: &Morphology,
    req: &AnalyseRequest<'_>,
) -> Result<Vec<Analysis>, MorphError> {
    analyse_form_with_cap(engine, req, None)
}

fn analyse_form_with_cap(
    engine: &Morphology,
    req: &AnalyseRequest<'_>,
    cap: Option<usize>,
) -> Result<Vec<Analysis>, MorphError> {
    let (lang, compiled) = engine.find_language_compiled(req.language)?;

    let raw_limit = MAX_LEMMA_OR_FORM_CHARS * RAW_PRE_NFC_MULTIPLIER;
    if req.form.chars().count() > raw_limit {
        return Err(MorphError::InputTooLong {
            field: "form".to_string(),
            limit: MAX_LEMMA_OR_FORM_CHARS,
        });
    }

    let form: String = req.form.nfc().collect();
    if form.chars().count() > MAX_LEMMA_OR_FORM_CHARS {
        return Err(MorphError::InputTooLong {
            field: "form".to_string(),
            limit: MAX_LEMMA_OR_FORM_CHARS,
        });
    }
    if form.trim().is_empty() {
        return Ok(Vec::new());
    }

    let mut ranked = collect_candidates(lang, compiled, &form);
    ranked.sort_by(|a, b| {
        Reverse(a.score)
            .cmp(&Reverse(b.score))
            .then_with(|| Reverse(a.has_lemma_ending).cmp(&Reverse(b.has_lemma_ending)))
            .then_with(|| Reverse(a.glide_score).cmp(&Reverse(b.glide_score)))
            .then_with(|| a.class_idx.cmp(&b.class_idx))
            .then_with(|| a.slot_idx.cmp(&b.slot_idx))
            .then_with(|| a.analysis.lemma.cmp(&b.analysis.lemma))
            .then_with(|| a.analysis.undone_rules.cmp(&b.analysis.undone_rules))
    });

    // Deduplicate by (class_idx, slot_idx, lemma) in exact sort order:
    // (score DESC, has_lemma_ending DESC, glide_score DESC, class_idx ASC, slot_idx ASC,
    // lemma ASC, undone_rules ASC).
    let mut seen_slot_keys: BTreeSet<(usize, usize, String)> = BTreeSet::new();
    let mut out = Vec::with_capacity(cap.unwrap_or(ranked.len()));
    for cand in ranked {
        let key = (cand.class_idx, cand.slot_idx, cand.analysis.lemma.clone());
        if seen_slot_keys.insert(key) {
            out.push(cand.analysis);
            if let Some(limit) = cap
                && out.len() == limit
            {
                break;
            }
        }
    }

    Ok(out)
}

fn collect_candidates(
    lang: &LanguageTable,
    compiled: &CompiledLanguage,
    form: &str,
) -> Vec<RankedCandidate> {
    let mut out = Vec::new();
    let mut node = &compiled.suffix_trie;

    evaluate_node_entries(lang, compiled, form, form, &node.entries, &mut out);

    for (byte_idx, ch) in form.char_indices().rev() {
        let Some(next) = node.children.get(&ch) else {
            break;
        };
        node = next;
        let surface_stem = &form[..byte_idx];
        evaluate_node_entries(lang, compiled, form, surface_stem, &node.entries, &mut out);
    }

    out
}

fn evaluate_node_entries(
    lang: &LanguageTable,
    compiled: &CompiledLanguage,
    form: &str,
    surface_stem: &str,
    entries: &[SuffixEntry],
    out: &mut Vec<RankedCandidate>,
) {
    for entry in entries {
        let base_stem: Cow<'_, str> = if entry.restored_stem_suffix.is_empty() {
            Cow::Borrowed(surface_stem)
        } else {
            Cow::Owned(format!("{surface_stem}{}", entry.restored_stem_suffix))
        };

        let cls = &lang.classes[entry.class_idx];
        let class_rule_indices = &compiled.class_rules[entry.class_idx];
        let non_junction_indices = &compiled.class_non_junction_rules[entry.class_idx];

        let candidate_stems =
            generate_inverse_stems(base_stem.as_ref(), non_junction_indices, &compiled.rules);
        let slot = &cls.slots[entry.slot_idx].slot;
        let lemma_suffixes = &compiled.class_lemma_suffixes[entry.class_idx];
        let has_lemma_ending = cls.lemma_ending.is_some();

        for cand_stem in candidate_stems {
            if cand_stem.chars().count() < 2 {
                continue;
            }
            let glide_score = stem_glide_score(cls, &cand_stem);
            let joined = format!("{cand_stem}+{}", entry.ending_text);
            let produced = apply_rules_forward(
                class_rule_indices,
                &compiled.rules,
                &lang.rule_classes,
                &joined,
            );

            for (produced_text, applied_rules) in produced {
                if produced_text != form {
                    continue;
                }
                for lemma_suffix in lemma_suffixes {
                    let lemma: String = format!("{cand_stem}{lemma_suffix}").nfc().collect();
                    if lemma.chars().count() > MAX_LEMMA_OR_FORM_CHARS {
                        continue;
                    }
                    if let Some(expected) = &cls.lemma_ending
                        && !lemma.ends_with(expected.as_str())
                    {
                        continue;
                    }
                    let score = compute_score(entry.surface_suffix_chars, applied_rules.len());
                    out.push(RankedCandidate {
                        score,
                        has_lemma_ending,
                        glide_score,
                        class_idx: entry.class_idx,
                        slot_idx: entry.slot_idx,
                        analysis: Analysis {
                            lemma,
                            class: cls.id.clone(),
                            slot: slot.clone(),
                            score,
                            undone_rules: applied_rules.clone(),
                        },
                    });
                }
            }
        }
    }
}

fn is_j_glide_class(cls: &ClassInfo) -> bool {
    cls.id.contains(".ja.")
        || cls.id.ends_with(".ja")
        || cls.id == "noun.jo.f"
        || cls.id.starts_with("verb.st-j.")
}

fn stem_glide_score(cls: &ClassInfo, stem: &str) -> u8 {
    if is_j_glide_class(cls) {
        return if stem.ends_with('j') { 2 } else { 0 };
    }
    if cls.id == "adj.wa" {
        return if stem.ends_with('w') { 2 } else { 0 };
    }
    1
}

fn generate_inverse_stems(
    base_stem: &str,
    non_junction_indices: &[usize],
    rules: &[CompiledRule],
) -> Vec<String> {
    let mut stems = Vec::new();
    let mut seen = BTreeSet::new();
    let initial = base_stem.to_string();
    seen.insert(initial.clone());
    stems.push(initial);

    if non_junction_indices.is_empty() {
        return stems;
    }

    let mut frontier_start = 0;
    for _depth in 0..MAX_UNDO_DEPTH {
        let frontier_end = stems.len();
        if frontier_start == frontier_end || stems.len() >= MAX_CANDIDATE_STEMS_PER_ENTRY {
            break;
        }
        for idx in frontier_start..frontier_end {
            let cur = stems[idx].clone();
            for &ri in non_junction_indices {
                let rule = &rules[ri];
                for (pos, _) in cur.match_indices(&rule.replace) {
                    if stems.len() >= MAX_CANDIDATE_STEMS_PER_ENTRY {
                        return stems;
                    }
                    let mut single = String::with_capacity(
                        cur.len() - rule.replace.len() + rule.match_pattern.len(),
                    );
                    single.push_str(&cur[..pos]);
                    single.push_str(&rule.match_pattern);
                    single.push_str(&cur[pos + rule.replace.len()..]);
                    if seen.insert(single.clone()) {
                        stems.push(single);
                    }
                }
                if cur.matches(&rule.replace).count() >= 2
                    && stems.len() < MAX_CANDIDATE_STEMS_PER_ENTRY
                {
                    let all_replaced = cur.replace(&rule.replace, &rule.match_pattern);
                    if seen.insert(all_replaced.clone()) {
                        stems.push(all_replaced);
                    }
                }
            }
        }
        frontier_start = frontier_end;
    }

    stems
}

fn compute_score(ending_chars: usize, undone_rules_count: usize) -> u32 {
    let ending_pts = (ending_chars as u32).saturating_mul(1_000);
    let rule_penalty = (undone_rules_count as u32).min(9).saturating_mul(100);
    ending_pts.saturating_add(900 - rule_penalty)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GenerateRequest, PrincipalParts};

    #[test]
    fn unbounded_analysis_recovers_all_forms_and_matches_capped_prefix() {
        let morph = Morphology::builtin();

        let brandai_unbounded = analyse_form_unbounded(
            morph,
            &AnalyseRequest {
                language: "gem-pro",
                form: "brandai",
                max: MAX_ANALYSES,
            },
        )
        .expect("analyse brandai unbounded");
        assert!(brandai_unbounded.iter().any(|a| {
            a.lemma == "brandaz"
                && a.class == "noun.a.m"
                && a.slot.to_string() == "Case=Dat|Number=Sing"
        }));

        let capped = morph
            .analyse(&AnalyseRequest {
                language: "gem-pro",
                form: "brandai",
                max: MAX_ANALYSES,
            })
            .expect("analyse brandai capped");
        assert_eq!(capped.as_slice(), &brandai_unbounded[..capped.len()]);

        // Verify 0 misses across all classes on representative stems when cap=20 is lifted.
        for cls in morph.classes("gem-pro").expect("classes") {
            let suffix = match &cls.stem {
                StemRule::Strip { strip } => strip.as_str(),
                StemRule::StripAny { strip_any } => strip_any[0].as_str(),
                StemRule::PrincipalParts { .. } => "aną",
                StemRule::FullOverride => continue,
            };
            let stem = if cls.id.contains(".ja.")
                || cls.id.ends_with(".ja")
                || cls.id == "noun.jo.f"
                || cls.id.starts_with("verb.st-j.")
            {
                "harj"
            } else if cls.id == "adj.wa" {
                "garw"
            } else {
                "swerd"
            };
            let lemma = format!("{stem}{suffix}");
            let pp = matches!(cls.stem, StemRule::PrincipalParts { .. }).then(|| PrincipalParts {
                present: stem.to_string(),
                past_sing: format!("{stem}a"),
                past_plur: format!("{stem}u"),
                past_participle: format!("{stem}an"),
            });
            let paradigm = morph
                .generate(&GenerateRequest {
                    language: "gem-pro",
                    lemma: &lemma,
                    class: &cls.id,
                    gender: cls.gender,
                    stems: pp.as_ref(),
                    overrides: &[],
                })
                .expect("generate");

            let is_pp3 = matches!(cls.stem, StemRule::PrincipalParts { count: 3 });
            for row in &paradigm.rows {
                if pp.is_some() {
                    let s = row.slot.to_string();
                    let present_slot = if is_pp3 {
                        s == "VerbForm=Inf"
                            || s == "Tense=Pres|VerbForm=Part"
                            || (s.contains("Tense=Pres") && s.contains("Mood=Sub"))
                            || (s.contains("Tense=Pres")
                                && s.contains("Mood=Ind")
                                && !s.contains("Number=Sing"))
                    } else {
                        s == "VerbForm=Inf" || s.contains("Tense=Pres")
                    };
                    if !present_slot {
                        continue;
                    }
                }
                for form in &row.forms {
                    let unbounded = analyse_form_unbounded(
                        morph,
                        &AnalyseRequest {
                            language: "gem-pro",
                            form: &form.text,
                            max: MAX_ANALYSES,
                        },
                    )
                    .expect("unbounded");
                    assert!(
                        unbounded.iter().any(|a| {
                            a.lemma == lemma && a.class == cls.id && a.slot == row.slot
                        }),
                        "missing ({lemma}, {}, {}) for '{}'",
                        cls.id,
                        row.slot,
                        form.text
                    );
                }
            }
        }
    }
}
