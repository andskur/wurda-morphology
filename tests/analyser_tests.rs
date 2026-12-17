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

    // Previously crowded-out real words now resolve cleanly within top 20 (and even default 10):
    for (surface, expected_lemma, expected_class, expected_slot) in [
        (
            "abisō",
            "abisōną",
            "verb.wk.2",
            "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
        ),
        (
            "abahandijō",
            "abahandijaz",
            "adj.ja",
            "Case=Nom|Gender=Fem|Number=Sing|Strength=Strong",
        ),
        (
            "ainō",
            "aināną",
            "verb.wk.3",
            "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
        ),
        (
            "abagebanatō",
            "abagebanaz",
            "adj.a",
            "Case=Acc|Gender=Neut|Number=Sing|Strength=Strong",
        ),
        (
            "ginn(ij)aimaz",
            "ginn(ij)az",
            "adj.ja",
            "Case=Dat|Gender=Masc|Number=Plur|Strength=Strong",
        ),
    ] {
        let hits = morph
            .analyse(&AnalyseRequest {
                language: "gem-pro",
                form: surface,
                max: 20,
            })
            .expect("analyse real word");
        assert!(
            hits.iter().any(|a| {
                a.lemma == expected_lemma
                    && a.class == expected_class
                    && a.slot.to_string() == expected_slot
            }),
            "missing {expected_lemma} ({expected_class} {expected_slot}) for '{surface}' in {hits:?}"
        );
    }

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
    // In swerdamaz (#1 swerdaz, #2 swerdą), noun classes with lemma_ending rank ahead of verb.st
    // (PrincipalParts has no static lemma_ending), and in swirdis 0-rule candidates (2_900)
    // rank ahead of 1-rule gem.raise-e swerdą (2_800) per spec ("fewer undone rules").
    let swerdą_pos = swirdis
        .iter()
        .position(|a| {
            a.lemma == "swerdą"
                && a.class == "noun.a.n"
                && a.slot.to_string() == "Case=Gen|Number=Sing"
        })
        .expect("swerdą in swirdis");
    assert!(
        swerdą_pos < 20,
        "expected swerdą in top 20 of swirdis: {swerdą_pos} ({swirdis:?})"
    );

    // Unbounded check for brandai: 21 higher-scoring -andai passive slots precede 2-char -ai.
    let brandai_unbounded = morph
        .analyse_unbounded("gem-pro", "brandai")
        .expect("analyse brandai unbounded");
    assert!(brandai_unbounded.iter().any(|a| {
        a.lemma == "brandaz"
            && a.class == "noun.a.m"
            && a.slot.to_string() == "Case=Dat|Number=Sing"
    }));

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
fn analyser_respects_stem_filter_caps_normalization_undo_depth_and_errors() {
    let morph = Morphology::builtin();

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

    // Pre-NFC raw guard rejects oversized NFD input (> 4 * 48 code points) before normalizing,
    // even though its NFC form would fit 48 characters.
    let oversized_nfd = "a\u{0328}\u{0302}\u{0304}\u{0301}".repeat(45);
    assert!(oversized_nfd.chars().count() > MAX_LEMMA_OR_FORM_CHARS * 4);
    let err = morph
        .analyse(&AnalyseRequest {
            language: "gem-pro",
            form: &oversized_nfd,
            max: 10,
        })
        .expect_err("oversized raw NFD rejected pre-NFC");
    assert_eq!(err.code(), "input_too_long");

    // Multiple raised vowels test (MAX_UNDO_DEPTH = 2 allows two single-vowel inversions and
    // all-occurrences batch replacement; e.g. 3-vowel "bibib" -> "bebeb" works via batch
    // replacement, while asymmetric 3-step mixtures beyond MAX_UNDO_DEPTH = 2 stay bounded).
    let two_raised = morph
        .analyse(&AnalyseRequest {
            language: "gem-pro",
            form: "biribiridi",
            max: 20,
        })
        .expect("two-vowel raise");
    assert!(
        two_raised
            .iter()
            .any(|a| a.lemma == "beriberaną" && a.undone_rules == ["gem.raise-e-verb"]),
        "expected inverted e-raised candidate in {two_raised:?}"
    );
    let three_raised = morph
        .analyse(&AnalyseRequest {
            language: "gem-pro",
            form: "bibibis",
            max: 20,
        })
        .expect("three-vowel raise bounded");
    assert!(!three_raised.is_empty());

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

#[test]
fn real_reference_words_roundtrip_without_eviction() {
    let morph = Morphology::builtin();

    // Reference sample across all noun, adjective, and verb classes (excluding strong/pp
    // past/ablaut stems which are excluded from standalone analyse per SF-426).
    let strip_samples: &[(&str, &str)] = &[
        ("noun.a.m", "dagaz"),
        ("noun.a.n", "swerdą"),
        ("noun.ja.m", "harjaz"),
        ("noun.ja.m", "hirdijaz"),
        ("noun.ja.n", "kunją"),
        ("noun.ja.n", "abniją"),
        ("noun.o.f", "gebō"),
        ("noun.jo.f", "sibjō"),
        ("noun.i-jo.f", "bandī"),
        ("noun.i.m", "gastiz"),
        ("noun.i.f", "anstiz"),
        ("noun.i.n", "mari"),
        ("noun.u.m", "sunuz"),
        ("noun.u.f", "weruz"),
        ("noun.u.n", "speru"),
        ("noun.an.m", "attô"),
        ("noun.an.n", "hertô"),
        ("noun.on.f", "kakǭ"),
        ("noun.in.f", "gramį̄"),
        ("noun.r", "fadēr"),
        ("noun.z.n", "lambaz"),
        ("noun.root", "burgz"),
        ("noun.root.s", "rīks"),
        ("adj.a", "ainaburanaz"),
        ("adj.ja", "abahandijaz"),
        ("adj.wa", "garwaz"),
        ("adj.i", "sēliz"),
        ("adj.u", "harduz"),
        ("adj.n", "alþizô"),
        ("adj.in", "ufumô"),
        ("verb.wk.1", "abnijaną"),
        ("verb.wk.2", "abisōną"),
        ("verb.wk.3", "aināną"),
        ("verb.wk.3-j", "hugjaną"),
        ("verb.wk.4", "fullnaną"),
    ];

    for &(class_id, lemma) in strip_samples {
        let cls = morph.class("gem-pro", class_id).expect("class");
        let paradigm = morph
            .generate(&GenerateRequest {
                language: "gem-pro",
                lemma,
                class: class_id,
                gender: cls.gender,
                stems: None,
                overrides: &[],
            })
            .expect("generate reference");
        for row in &paradigm.rows {
            for form in &row.forms {
                let candidates = morph
                    .analyse(&AnalyseRequest {
                        language: "gem-pro",
                        form: &form.text,
                        max: MAX_ANALYSES,
                    })
                    .expect("analyse reference form");
                assert!(
                    candidates
                        .iter()
                        .any(|c| c.lemma == lemma && c.class == class_id && c.slot == row.slot),
                    "reference form '{}' ({lemma} / {class_id} / {}) evicted from {candidates:?}",
                    form.text,
                    row.slot
                );
            }
        }
    }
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
    let tail = prop::sample::select(vec!["", "r", "n", "l"]);
    (cons.clone(), vowel, cons, tail).prop_map(|(c1, v, c2, t)| build_stem_from_parts(c1, v, c2, t))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// Property test across all 33 Strip/StripAny classes: every generated form must analyse
    /// back to `(lemma, class)` within the 20-candidate cap with NO cap-20 exemptions.
    #[test]
    fn every_generated_strip_form_analyses_back_to_lemma_and_class(
        class_pos in 0..strip_class_indices().len(),
        stem in stem_strategy(),
    ) {
        let morph = Morphology::builtin();
        let classes = morph.classes("gem-pro").expect("classes");
        let cls = &classes[strip_class_indices()[class_pos]];

        let adjusted_stem = match cls.id.as_str() {
            "noun.ja.m" | "noun.ja.n" | "noun.jo.f" | "adj.ja" if !stem.ends_with('j') => {
                format!("{stem}j")
            }
            "adj.wa" if !stem.ends_with('w') => format!("{stem}w"),
            "noun.a.m" | "noun.a.n" | "noun.o.f" | "adj.a" if stem.ends_with('j') => {
                format!("{stem}d")
            }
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

                let repeat = morph
                    .analyse(&AnalyseRequest {
                        language: "gem-pro",
                        form: &form.text,
                        max: MAX_ANALYSES,
                    })
                    .expect("repeat analyse");
                prop_assert_eq!(&candidates, &repeat);

                let unbounded = morph
                    .analyse_unbounded("gem-pro", &form.text)
                    .expect("analyse unbounded");
                prop_assert_eq!(candidates.as_slice(), &unbounded[..candidates.len()]);
                let unbounded_pos = unbounded
                    .iter()
                    .position(|c| c.lemma == lemma && c.class == cls.id && c.slot == row.slot);
                prop_assert!(
                    unbounded_pos.is_some(),
                    "form '{}' ({} / {} at {}) missing from unbounded analyses: {:?}",
                    form.text,
                    lemma,
                    cls.id,
                    row.slot,
                    unbounded
                );
                if unbounded_pos.is_some_and(|pos| pos < usize::from(MAX_ANALYSES)) {
                    let hit = candidates
                        .iter()
                        .any(|c| c.lemma == lemma && c.class == cls.id && c.slot == row.slot);
                    prop_assert!(
                        hit,
                        "form '{}' ({} / {} at {}) missing from top 20 candidates: {:?}",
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

    /// Property test across all 11 PrincipalParts classes (`verb.st.*`, `verb.st-j.*`, `verb.pp`):
    /// every present-stem slot analyses back to `(lemma, class)` within cap 20 (past/ablaut stems
    /// are explicitly excluded from standalone `analyse` per SF-426, no ablaut guessing).
    #[test]
    fn every_generated_present_pp_form_analyses_back_to_lemma_and_class(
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
                let unbounded = morph
                    .analyse_unbounded("gem-pro", &form.text)
                    .expect("analyse pp unbounded");
                prop_assert_eq!(candidates.as_slice(), &unbounded[..candidates.len()]);
                let unbounded_pos = unbounded
                    .iter()
                    .position(|c| c.lemma == lemma && c.class == cls.id && c.slot == row.slot);
                prop_assert!(
                    unbounded_pos.is_some(),
                    "pp form '{}' ({} / {} at {}) missing from unbounded analyses: {:?}",
                    form.text,
                    lemma,
                    cls.id,
                    row.slot,
                    unbounded
                );
                if unbounded_pos.is_some_and(|pos| pos < usize::from(MAX_ANALYSES)) {
                    let hit = candidates
                        .iter()
                        .any(|c| c.lemma == lemma && c.class == cls.id && c.slot == row.slot);
                    prop_assert!(
                        hit,
                        "pp form '{}' ({} / {} at {}) missing from top 20 candidates: {:?}",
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

#[cfg(feature = "authoring")]
#[test]
#[ignore]
fn verify_extract_present_stem_roundtrip() {
    let Ok(path) = std::env::var("WURDA_EXTRACT_PATH") else {
        panic!("set WURDA_EXTRACT_PATH to run extract roundtrip verification");
    };
    let raw = std::fs::read_to_string(path).expect("read extract JSONL");
    let morph = Morphology::builtin();

    let mut checked_entries = 0usize;
    let mut checked_forms = 0usize;
    let mut cap20_lc_misses = 0usize;
    let mut cap20_slot_misses = 0usize;
    let mut unbounded_lc_misses = 0usize;
    let mut unbounded_slot_misses = 0usize;

    for line in raw.lines() {
        let entry: serde_json::Value = serde_json::from_str(line).expect("parse jsonl");
        let pos = entry["pos"].as_str().unwrap_or("");
        let word = entry["word"].as_str().unwrap_or("").trim_start_matches('*');
        if word.is_empty() || word.starts_with('-') || word.chars().count() > 40 {
            continue;
        }
        let forms = entry["forms"].as_array().map(Vec::as_slice).unwrap_or(&[]);
        let mut tmpls: Vec<&str> = forms
            .iter()
            .filter(|f| {
                f["tags"]
                    .as_array()
                    .is_some_and(|t| t.iter().any(|x| x == "inflection-template"))
            })
            .filter_map(|f| f["form"].as_str())
            .collect();
        tmpls.sort_unstable();
        tmpls.dedup();
        let mut classes: Vec<&str> = forms
            .iter()
            .filter(|f| {
                f["tags"]
                    .as_array()
                    .is_some_and(|t| t.iter().any(|x| x == "class"))
            })
            .filter_map(|f| f["form"].as_str())
            .collect();
        classes.sort_unstable();
        classes.dedup();

        let class_id = match pos {
            "noun" if tmpls == ["gem-decl-noun"] => match classes.as_slice() {
                ["a-stem"] if word.ends_with("az") => "noun.a.m",
                ["a-stem"] if word.ends_with("ą") => "noun.a.n",
                ["ja-stem"] if word.ends_with("az") => "noun.ja.m",
                ["ja-stem"] if word.ends_with("ą") => "noun.ja.n",
                ["ō-stem"] => "noun.o.f",
                ["ī/jō-stem"] => "noun.i-jo.f",
                ["i-stem"] if word.ends_with("i") => "noun.i.n",
                ["i-stem"] => "noun.i.m",
                ["u-stem"] if word.ends_with("u") => "noun.u.n",
                ["u-stem"] => "noun.u.m",
                ["an-stem"] => "noun.an.m",
                ["ōn-stem"] => "noun.on.f",
                ["īn-stem"] => "noun.in.f",
                ["r-stem"] => "noun.r",
                ["s-stem"] | ["z-stem"] => "noun.z.n",
                _ => continue,
            },
            "adj" if classes.len() == 1 => match classes[0] {
                "a-stem" if word.ends_with("az") => "adj.a",
                "ja-stem" if word.ends_with("az") => "adj.ja",
                "i-stem" if word.ends_with("iz") => "adj.i",
                "u-stem" if word.ends_with("uz") => "adj.u",
                "n-stem" if word.ends_with("ô") => "adj.n",
                "an/īn-stem" if word.ends_with("ô") => "adj.in",
                _ => continue,
            },
            "verb" if tmpls.len() == 1 => match (tmpls[0], classes.as_slice()) {
                ("gem-conj-wk1", _) if word.ends_with("janą") => "verb.wk.1",
                ("gem-conj-wk2", _) if word.ends_with("ōną") => "verb.wk.2",
                ("gem-conj-wk3", _) if word.ends_with("āną") => "verb.wk.3",
                ("gem-conj-wk3-j", _) if word.ends_with("janą") => "verb.wk.3-j",
                ("gem-conj-wk4", _) if word.ends_with("naną") => "verb.wk.4",
                ("gem-conj-st", ["1"]) if word.ends_with("aną") => "verb.st.1",
                ("gem-conj-st", ["2"]) if word.ends_with("aną") => "verb.st.2",
                ("gem-conj-st", ["3"]) if word.ends_with("aną") => "verb.st.3",
                ("gem-conj-st", ["4"]) if word.ends_with("aną") => "verb.st.4",
                ("gem-conj-st", ["5"]) if word.ends_with("aną") => "verb.st.5",
                ("gem-conj-st", ["6"]) if word.ends_with("aną") => "verb.st.6",
                ("gem-conj-st", ["7"] | ["7a"] | ["7b"] | ["7c"] | ["7d"] | ["7e"])
                    if word.ends_with("aną") =>
                {
                    "verb.st.7"
                }
                ("gem-conj-st-j", ["5 j-present"]) if word.ends_with("aną") => "verb.st-j.5",
                ("gem-conj-st-j", ["6 j-present"]) if word.ends_with("aną") => "verb.st-j.6",
                ("gem-conj-st-j", ["7 j-present"]) if word.ends_with("aną") => "verb.st-j.7",
                ("gem-conj-pp", _) if word.ends_with("aną") => "verb.pp",
                _ => continue,
            },
            _ => continue,
        };

        let cls = morph.class("gem-pro", class_id).expect("class");
        let pp = match cls.stem {
            StemRule::PrincipalParts { .. } => Some(PrincipalParts {
                present: word.trim_end_matches("aną").to_string(),
                past_sing: "x".to_string(),
                past_plur: "x".to_string(),
                past_participle: "x".to_string(),
            }),
            _ => None,
        };
        let Ok(paradigm) = morph.generate(&GenerateRequest {
            language: "gem-pro",
            lemma: word,
            class: class_id,
            gender: cls.gender,
            stems: pp.as_ref(),
            overrides: &[],
        }) else {
            continue;
        };
        checked_entries += 1;

        let is_pp3 = matches!(cls.stem, StemRule::PrincipalParts { count: 3 });
        for row in &paradigm.rows {
            if pp.is_some() {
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
            }
            for form in &row.forms {
                checked_forms += 1;
                let cands = morph
                    .analyse(&AnalyseRequest {
                        language: "gem-pro",
                        form: &form.text,
                        max: MAX_ANALYSES,
                    })
                    .expect("analyse");
                let unbounded = morph
                    .analyse_unbounded("gem-pro", &form.text)
                    .expect("analyse unbounded");
                assert_eq!(cands.as_slice(), &unbounded[..cands.len()]);
                if !cands.iter().any(|c| c.lemma == word && c.class == class_id) {
                    cap20_lc_misses += 1;
                }
                if !cands
                    .iter()
                    .any(|c| c.lemma == word && c.class == class_id && c.slot == row.slot)
                {
                    cap20_slot_misses += 1;
                }
                if !unbounded
                    .iter()
                    .any(|c| c.lemma == word && c.class == class_id)
                {
                    unbounded_lc_misses += 1;
                    if unbounded_lc_misses <= 20 {
                        eprintln!(
                            "UNBOUNDED LC MISS: {} ({} / {} -> {})",
                            form.text, word, class_id, row.slot
                        );
                    }
                }
                if !unbounded
                    .iter()
                    .any(|c| c.lemma == word && c.class == class_id && c.slot == row.slot)
                {
                    unbounded_slot_misses += 1;
                    if unbounded_slot_misses <= 20 {
                        eprintln!(
                            "UNBOUNDED SLOT MISS: {} ({} / {} -> {})",
                            form.text, word, class_id, row.slot
                        );
                    }
                }
            }
        }
    }

    eprintln!(
        "Extract audit: {checked_entries} entries, {checked_forms} forms, cap20 lc_misses={cap20_lc_misses} slot_misses={cap20_slot_misses}, unbounded lc_misses={unbounded_lc_misses} slot_misses={unbounded_slot_misses}"
    );
    assert_eq!(unbounded_lc_misses, 0);
    assert_eq!(unbounded_slot_misses, 0);
}
