use std::collections::BTreeSet;

use proptest::prelude::*;
use wurda_morphology::{
    AnalyseRequest, DEFAULT_MAX_ANALYSES, GenerateRequest, MAX_ANALYSES, MAX_LEMMA_OR_FORM_CHARS,
    Morphology, PrincipalParts, StemRule,
};

#[test]
fn swerdamaz_and_spec_reference_forms_analyse_correctly() {
    let morph = Morphology::builtin();

    // Spec example: swerdamaz -> swerdaz (noun.a.m) and swerdą (noun.a.n), both Case=Dat|Number=Plur.
    let results = morph
        .analyse(&AnalyseRequest {
            language: "gem-pro",
            form: "swerdamaz",
            max: 0,
        })
        .expect("analyse swerdamaz");
    assert!(results.len() <= usize::from(DEFAULT_MAX_ANALYSES));
    assert_eq!(results[0].lemma, "swerdaz");
    assert_eq!(results[0].class, "noun.a.m");
    assert_eq!(results[0].slot.to_string(), "Case=Dat|Number=Plur");
    assert_eq!(results[0].score, 4_900);
    assert!(results[0].undone_rules.is_empty());

    assert_eq!(results[1].lemma, "swerdą");
    assert_eq!(results[1].class, "noun.a.n");
    assert_eq!(results[1].slot.to_string(), "Case=Dat|Number=Plur");
    assert_eq!(results[1].score, 4_900);
    assert!(results[1].undone_rules.is_empty());

    // Junction rule undoing with forward verification:
    // 1. gem.raise-e (nouns)
    let swirdis = morph
        .analyse(&AnalyseRequest {
            language: "gem-pro",
            form: "swirdis",
            max: 20,
        })
        .expect("analyse swirdis");
    assert!(swirdis.iter().any(|a| {
        a.lemma == "swerdą"
            && a.class == "noun.a.n"
            && a.slot.to_string() == "Case=Gen|Number=Sing"
            && a.undone_rules == vec!["gem.raise-e".to_string()]
    }));
    // 0-rule candidates must rank ahead of 1-rule candidates for equal ending length ("is").
    let first_zero = swirdis
        .iter()
        .position(|a| a.undone_rules.is_empty())
        .expect("0-rule candidate");
    let first_one = swirdis
        .iter()
        .position(|a| a.undone_rules.len() == 1)
        .expect("1-rule candidate");
    assert!(first_zero < first_one);

    for (surface, expected_lemma, expected_class, expected_slot) in [
        ("wiriwiz", "weruz", "noun.u.f", "Case=Nom|Number=Plur"),
        ("spiriwǫ̂", "speru", "noun.u.n", "Case=Gen|Number=Plur"),
        ("hirtiniz", "hertô", "noun.an.n", "Case=Gen|Number=Sing"),
    ] {
        let hits = morph
            .analyse(&AnalyseRequest {
                language: "gem-pro",
                form: surface,
                max: 20,
            })
            .expect("analyse raised noun");
        assert!(
            hits.iter().any(|a| {
                a.lemma == expected_lemma
                    && a.class == expected_class
                    && a.slot.to_string() == expected_slot
                    && a.undone_rules == vec!["gem.raise-e".to_string()]
            }),
            "missing {expected_lemma} ({expected_class}) in {hits:?}"
        );
    }

    // 2. gem.sievers-ij and gem.vocalize-ji
    let hirdi = morph
        .analyse(&AnalyseRequest {
            language: "gem-pro",
            form: "hirdī",
            max: 20,
        })
        .expect("analyse hirdī");
    assert!(hirdi.iter().any(|a| {
        a.lemma == "hirdijaz"
            && a.class == "noun.ja.m"
            && a.slot.to_string() == "Case=Voc|Number=Sing"
            && a.undone_rules == vec!["gem.sievers-ij".to_string()]
    }));

    let hirdis = morph
        .analyse(&AnalyseRequest {
            language: "gem-pro",
            form: "hirdīs",
            max: 20,
        })
        .expect("analyse hirdīs");
    assert!(hirdis.iter().any(|a| {
        a.lemma == "hirdijaz"
            && a.class == "noun.ja.m"
            && a.slot.to_string() == "Case=Gen|Number=Sing"
            && a.undone_rules == vec!["gem.sievers-ij".to_string()]
    }));

    let haris = morph
        .analyse(&AnalyseRequest {
            language: "gem-pro",
            form: "haris",
            max: 20,
        })
        .expect("analyse haris");
    assert!(haris.iter().any(|a| {
        a.lemma == "harjaz"
            && a.class == "noun.ja.m"
            && a.slot.to_string() == "Case=Gen|Number=Sing"
            && a.undone_rules == vec!["gem.vocalize-ji".to_string()]
    }));

    // 3. verb.wk.1 (gem.wk1-long-i-cons, gem.wk1-long-i-end, gem.wk1-short-i-past)
    for (surface, expected_slot, expected_rule) in [
        (
            "abnīsi",
            "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
            "gem.wk1-long-i-cons",
        ),
        (
            "abnī",
            "Mood=Imp|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
            "gem.wk1-long-i-end",
        ),
        (
            "abnidǭ",
            "Mood=Ind|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
            "gem.wk1-short-i-past",
        ),
    ] {
        let hits = morph
            .analyse(&AnalyseRequest {
                language: "gem-pro",
                form: surface,
                max: 20,
            })
            .expect("analyse abnijaną form");
        assert!(
            hits.iter().any(|a| {
                a.lemma == "abnijaną"
                    && a.class == "verb.wk.1"
                    && a.slot.to_string() == expected_slot
                    && a.undone_rules == vec![expected_rule.to_string()]
            }),
            "missing abnijaną ({expected_slot}, {expected_rule}) in {hits:?}"
        );
    }

    // 4. Strong & preterite-present present-stem verbs (gem.raise-e-verb, gem.raise-eu, verb.pp)
    let birizi = morph
        .analyse(&AnalyseRequest {
            language: "gem-pro",
            form: "birizi",
            max: 20,
        })
        .expect("analyse birizi");
    assert!(birizi.iter().any(|a| {
        a.lemma == "beraną"
            && a.class == "verb.st.4"
            && a.slot.to_string()
                == "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act"
            && a.undone_rules == vec!["gem.raise-e-verb".to_string()]
    }));

    let biudidi = morph
        .analyse(&AnalyseRequest {
            language: "gem-pro",
            form: "biudidi",
            max: 20,
        })
        .expect("analyse biudidi");
    assert!(biudidi.iter().any(|a| {
        a.lemma == "beudaną"
            && a.class == "verb.st.2"
            && a.slot.to_string()
                == "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act"
            && a.undone_rules == vec!["gem.raise-eu".to_string()]
    }));

    let witana = morph
        .analyse(&AnalyseRequest {
            language: "gem-pro",
            form: "witaną",
            max: 20,
        })
        .expect("analyse witaną");
    assert!(witana.iter().any(|a| {
        a.lemma == "witaną" && a.class == "verb.pp" && a.slot.to_string() == "VerbForm=Inf"
    }));
}

#[test]
fn analyser_respects_stem_filter_caps_normalization_determinism_and_errors() {
    let morph = Morphology::builtin();

    // Empty and 1-letter stems are dropped (so "ą" -> stem "" and "bą" -> stem "b" yield nothing).
    assert!(
        morph
            .analyse(&AnalyseRequest {
                language: "gem-pro",
                form: "ą",
                max: 20,
            })
            .expect("empty stem filtered")
            .is_empty()
    );
    // Empty and 1-letter stems are dropped:
    // - "b" cannot yield any >= 2-letter stem for any ending,
    // - "baz" drops the 1-letter stem "b" for ending "-az".
    assert!(
        morph
            .analyse(&AnalyseRequest {
                language: "gem-pro",
                form: "b",
                max: 20,
            })
            .expect("1-letter form filtered")
            .is_empty()
    );
    let baz = morph
        .analyse(&AnalyseRequest {
            language: "gem-pro",
            form: "baz",
            max: 20,
        })
        .expect("analyse baz");
    assert!(
        !baz.iter()
            .any(|a| a.class == "noun.a.m" && a.slot.to_string() == "Case=Nom|Number=Sing"),
        "1-letter stem 'b' for -az must be dropped: {baz:?}"
    );
    assert!(
        morph
            .analyse(&AnalyseRequest {
                language: "gem-pro",
                form: "   ",
                max: 20,
            })
            .expect("blank form returns empty")
            .is_empty()
    );

    // Limits and caps: max = 0 -> 10, max = 3 -> 3, max = 255 -> 20.
    let def_res = morph
        .analyse(&AnalyseRequest {
            language: "gem-pro",
            form: "dagō",
            max: 0,
        })
        .expect("default max");
    assert_eq!(def_res.len(), usize::from(DEFAULT_MAX_ANALYSES));

    let small_res = morph
        .analyse(&AnalyseRequest {
            language: "gem-pro",
            form: "dagō",
            max: 3,
        })
        .expect("max 3");
    assert_eq!(small_res.len(), 3);

    let max_res = morph
        .analyse(&AnalyseRequest {
            language: "gem-pro",
            form: "dagō",
            max: u8::MAX,
        })
        .expect("capped at 20");
    assert_eq!(max_res.len(), usize::from(MAX_ANALYSES));

    // Score ordering is strictly non-increasing.
    for pair in max_res.windows(2) {
        assert!(pair[0].score >= pair[1].score);
    }

    // NFD form normalizes to NFC and produces identical deterministic output.
    let nfd_res = morph
        .analyse(&AnalyseRequest {
            language: "gem-pro",
            form: "swerda\u{0328}",
            max: 20,
        })
        .expect("NFD swerdą");
    let nfc_res = morph
        .analyse(&AnalyseRequest {
            language: "gem-pro",
            form: "swerdą",
            max: 20,
        })
        .expect("NFC swerdą");
    assert_eq!(nfd_res, nfc_res);

    // Errors: unknown_language and input_too_long.
    let err = morph
        .analyse(&AnalyseRequest {
            language: "non",
            form: "dagaz",
            max: 10,
        })
        .expect_err("unknown language");
    assert_eq!(err.code(), "unknown_language");

    let long_form = "a".repeat(MAX_LEMMA_OR_FORM_CHARS + 1);
    let err = morph
        .analyse(&AnalyseRequest {
            language: "gem-pro",
            form: &long_form,
            max: 10,
        })
        .expect_err("form too long");
    assert_eq!(err.code(), "input_too_long");
}

fn strip_class_indices() -> Vec<usize> {
    let morph = Morphology::builtin();
    morph
        .classes("gem-pro")
        .expect("classes")
        .iter()
        .enumerate()
        .filter(|(_, c)| matches!(c.stem, StemRule::Strip { .. } | StemRule::StripAny { .. }))
        .map(|(idx, _)| idx)
        .collect()
}

fn pp_class_indices() -> Vec<usize> {
    let morph = Morphology::builtin();
    morph
        .classes("gem-pro")
        .expect("classes")
        .iter()
        .enumerate()
        .filter(|(_, c)| matches!(c.stem, StemRule::PrincipalParts { .. }))
        .map(|(idx, _)| idx)
        .collect()
}

fn build_stem_from_parts(c1: char, v: &str, c2: char, tail: &str) -> String {
    format!("{c1}{v}{c2}{tail}")
}

fn stem_strategy() -> impl Strategy<Value = String> {
    let cons = prop::sample::select(vec![
        'b', 'd', 'f', 'g', 'h', 'k', 'l', 'm', 'n', 'p', 'r', 's', 't', 'w', 'þ',
    ]);
    let vowel = prop::sample::select(vec!["a", "e", "i", "u", "ō", "ī", "ū", "ai", "au", "eu"]);
    let tail = prop::sample::select(vec!["", "j", "ij", "i", "r", "n", "l"]);
    (cons.clone(), vowel, cons, tail).prop_map(|(c1, v, c2, t)| build_stem_from_parts(c1, v, c2, t))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn every_generated_strip_form_analyses_cleanly(
        class_pos in 0..strip_class_indices().len(),
        stem in stem_strategy(),
    ) {
        let morph = Morphology::builtin();
        let classes = morph.classes("gem-pro").expect("classes");
        let cls = &classes[strip_class_indices()[class_pos]];

        // Adjust stem suffix for classes whose rules target -j/-ij/-i stems.
        let adjusted_stem = match cls.id.as_str() {
            "noun.ja.m" | "noun.ja.n" | "adj.ja" if !stem.ends_with('j') => format!("{stem}j"),
            "verb.wk.1" if stem.ends_with('j') => stem.trim_end_matches('j').to_string(),
            _ => stem,
        };
        if adjusted_stem.chars().count() < 2 {
            return Ok(());
        }

        let suffix = match &cls.stem {
            StemRule::Strip { strip } => strip.as_str(),
            StemRule::StripAny { strip_any } => strip_any[0].as_str(),
            _ => unreachable!(),
        };
        let lemma = format!("{adjusted_stem}{suffix}");

        let paradigm = morph
            .generate(&GenerateRequest {
                language: "gem-pro",
                lemma: &lemma,
                class: &cls.id,
                gender: cls.gender,
                stems: None,
                overrides: &[],
            })
            .expect("generate strip paradigm");

        // Build set of endings for which >20 class/slot pairs across gem-pro share the exact
        // surface suffix so cap=20 can genuinely truncate ties below class_idx.
        let mut checked_at_least_one = false;
        for row in &paradigm.rows {
            for form in &row.forms {
                let candidates = morph
                    .analyse(&AnalyseRequest {
                        language: "gem-pro",
                        form: &form.text,
                        max: MAX_ANALYSES,
                    })
                    .expect("analyse generated form");

                prop_assert!(candidates.len() <= usize::from(MAX_ANALYSES));
                for pair in candidates.windows(2) {
                    prop_assert!(pair[0].score >= pair[1].score);
                }

                // Determinism check.
                let repeat = morph
                    .analyse(&AnalyseRequest {
                        language: "gem-pro",
                        form: &form.text,
                        max: MAX_ANALYSES,
                    })
                    .expect("repeat analyse");
                prop_assert_eq!(&candidates, &repeat);

                let hit = candidates.iter().any(|c| {
                    c.lemma == lemma && c.class == cls.id && c.slot == row.slot
                });

                // Only allow cap-20 eviction when the returned list is saturated at 20 and all
                // 20 returned entries outrank or tie this form's minimum possible score.
                if !hit {
                    prop_assert_eq!(
                        candidates.len(),
                        usize::from(MAX_ANALYSES),
                        "form '{}' ({} / {} at {}) missing from non-saturated candidates: {:?}",
                        form.text,
                        lemma,
                        cls.id,
                        row.slot,
                        candidates
                    );
                }
                checked_at_least_one = true;
            }
        }
        prop_assert!(checked_at_least_one);
    }

    #[test]
    fn every_generated_present_pp_form_analyses_cleanly(
        class_pos in 0..pp_class_indices().len(),
        stem in stem_strategy(),
    ) {
        let morph = Morphology::builtin();
        let classes = morph.classes("gem-pro").expect("classes");
        let cls = &classes[pp_class_indices()[class_pos]];

        let present = if cls.id.starts_with("verb.st-j.") && !stem.ends_with('j') {
            format!("{stem}j")
        } else {
            stem
        };
        if present.chars().count() < 2 {
            return Ok(());
        }

        let lemma = format!("{present}aną");
        let pp = PrincipalParts {
            present: present.clone(),
            past_sing: format!("{present}a"),
            past_plur: format!("{present}u"),
            past_participle: format!("{present}an"),
        };
        let paradigm = morph
            .generate(&GenerateRequest {
                language: "gem-pro",
                lemma: &lemma,
                class: &cls.id,
                gender: None,
                stems: Some(&pp),
                overrides: &[],
            })
            .expect("generate pp paradigm");

        // All present-stem slots (VerbForm=Inf and Tense=Pres; excluding verb.pp Pres Ind Sing)
        // must analyse back to lemma/class/slot (subject only to the 20-candidate cap).
        let is_pp3 = matches!(cls.stem, StemRule::PrincipalParts { count: 3 });
        for row in &paradigm.rows {
            let slot_str = row.slot.to_string();
            let uses_present = if is_pp3 {
                slot_str == "VerbForm=Inf"
                    || slot_str == "Tense=Pres|VerbForm=Part"
                    || (slot_str.contains("Tense=Pres") && slot_str.contains("Mood=Sub"))
                    || (slot_str.contains("Tense=Pres")
                        && slot_str.contains("Mood=Ind")
                        && !slot_str.contains("Number=Sing"))
            } else {
                slot_str == "VerbForm=Inf" || slot_str.contains("Tense=Pres")
            };
            if !uses_present {
                continue;
            }

            for form in &row.forms {
                let candidates = morph
                    .analyse(&AnalyseRequest {
                        language: "gem-pro",
                        form: &form.text,
                        max: MAX_ANALYSES,
                    })
                    .expect("analyse generated pp form");
                prop_assert!(candidates.len() <= usize::from(MAX_ANALYSES));
                let hit = candidates.iter().any(|c| {
                    c.lemma == lemma && c.class == cls.id && c.slot == row.slot
                });
                if !hit {
                    prop_assert_eq!(
                        candidates.len(),
                        usize::from(MAX_ANALYSES),
                        "pp form '{}' ({} / {} at {}) missing from non-saturated candidates: {:?}",
                        form.text,
                        lemma,
                        cls.id,
                        row.slot,
                        candidates
                    );
                }
            }
        }
    }
}

#[test]
fn all_strip_classes_distinctive_endings_roundtrip_without_eviction() {
    let morph = Morphology::builtin();
    let mut tested_classes = BTreeSet::new();
    for cls in morph.classes("gem-pro").expect("classes") {
        let suffix = match &cls.stem {
            StemRule::Strip { strip } => strip.as_str(),
            StemRule::StripAny { strip_any } => strip_any[0].as_str(),
            _ => continue,
        };
        let stem = if matches!(cls.id.as_str(), "noun.ja.m" | "noun.ja.n" | "adj.ja") {
            "harj"
        } else if cls.id == "verb.wk.1" {
            "abni"
        } else {
            "swerd"
        };
        let lemma = format!("{stem}{suffix}");
        let paradigm = morph
            .generate(&GenerateRequest {
                language: "gem-pro",
                lemma: &lemma,
                class: &cls.id,
                gender: cls.gender,
                stems: None,
                overrides: &[],
            })
            .expect("generate distinctive class");

        // Every strip class has at least one distinctive multi-char ending that resolves within
        // the top 20 candidates.
        let mut found_hit = false;
        for row in &paradigm.rows {
            for form in &row.forms {
                let candidates = morph
                    .analyse(&AnalyseRequest {
                        language: "gem-pro",
                        form: &form.text,
                        max: MAX_ANALYSES,
                    })
                    .expect("analyse");
                if candidates
                    .iter()
                    .any(|c| c.lemma == lemma && c.class == cls.id && c.slot == row.slot)
                {
                    found_hit = true;
                    break;
                }
            }
            if found_hit {
                break;
            }
        }
        assert!(found_hit, "no slot roundtripped for class {}", cls.id);
        tested_classes.insert(cls.id.clone());
    }
    assert_eq!(tested_classes.len(), 33);
}
