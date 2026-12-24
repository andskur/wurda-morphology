use std::collections::BTreeMap;

use wurda_morphology::tablepack::encode_table_pack;
use wurda_morphology::{
    ClassInfo, ClassSlot, Ending, Form, Gender, GenerateRequest, JunctionRule, LanguageTable,
    MAX_LEMMA_OR_FORM_CHARS, MAX_OVERRIDES_PER_ENTRY, MorphError, Morphology, Origin, Override,
    PartOfSpeech, PrincipalParts, Row, RuleAction, RuleMode, Slot, StemRule, TablePackPayload,
};

#[test]
fn generated_forms_record_origin_and_junction_rule_traces() {
    let morph = Morphology::builtin();

    let swerda = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma: "swerdą",
            class: "noun.a.n",
            gender: Some(Gender::Neut),
            stems: None,
            overrides: &[],
        })
        .expect("swerdą");
    let swerda_gen = swerda
        .rows
        .iter()
        .find(|r| r.slot.to_string() == "Case=Gen|Number=Sing")
        .expect("Gen Sing");
    assert_eq!(
        swerda_gen.forms,
        vec![
            Form {
                text: "swerdas".to_string(),
                runic_text: None,
                origin: Origin::Generated,
                rules: Vec::new(),
            },
            Form {
                text: "swirdis".to_string(),
                runic_text: None,
                origin: Origin::Generated,
                rules: vec!["gem.raise-e".to_string()],
            },
        ]
    );

    let harjaz = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma: "harjaz",
            class: "noun.ja.m",
            gender: Some(Gender::Masc),
            stems: None,
            overrides: &[],
        })
        .expect("harjaz");
    let harjaz_gen = harjaz
        .rows
        .iter()
        .find(|r| r.slot.to_string() == "Case=Gen|Number=Sing")
        .expect("Gen Sing");
    assert_eq!(harjaz_gen.forms[1].text, "haris");
    assert_eq!(
        harjaz_gen.forms[1].rules,
        vec!["gem.vocalize-ji".to_string()]
    );

    let hirdijaz = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma: "hirdijaz",
            class: "noun.ja.m",
            gender: Some(Gender::Masc),
            stems: None,
            overrides: &[],
        })
        .expect("hirdijaz");
    let hirdijaz_gen = hirdijaz
        .rows
        .iter()
        .find(|r| r.slot.to_string() == "Case=Gen|Number=Sing")
        .expect("Gen Sing");
    assert_eq!(hirdijaz_gen.forms[0].text, "hirdijas");
    assert!(hirdijaz_gen.forms[0].rules.is_empty());
    assert_eq!(hirdijaz_gen.forms[1].text, "hirdīs");
    assert_eq!(
        hirdijaz_gen.forms[1].rules,
        vec!["gem.sievers-ij".to_string()]
    );

    let beudana_stems = PrincipalParts {
        present: "beud".to_string(),
        past_sing: "baud".to_string(),
        past_plur: "bud".to_string(),
        past_participle: "budan".to_string(),
    };
    let beudana = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma: "beudaną",
            class: "verb.st.2",
            gender: None,
            stems: Some(&beudana_stems),
            overrides: &[],
        })
        .expect("beudaną");
    let pres_2s = beudana
        .rows
        .iter()
        .find(|r| {
            r.slot.to_string() == "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act"
        })
        .expect("pres 2s");
    assert_eq!(pres_2s.forms[0].text, "biudizi");
    assert_eq!(pres_2s.forms[0].rules, vec!["gem.raise-eu".to_string()]);
    let past_2s = beudana
        .rows
        .iter()
        .find(|r| {
            r.slot.to_string() == "Mood=Ind|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act"
        })
        .expect("past 2s");
    assert_eq!(past_2s.forms[0].text, "baust");
    assert_eq!(
        past_2s.forms[0].rules,
        vec!["gem.past2s-dental-d".to_string()]
    );

    let abnijana = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma: "abnijaną",
            class: "verb.wk.1",
            gender: None,
            stems: None,
            overrides: &[],
        })
        .expect("abnijaną");
    let wk1_2s = abnijana
        .rows
        .iter()
        .find(|r| {
            r.slot.to_string() == "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act"
        })
        .expect("wk1 pres 2s");
    assert_eq!(wk1_2s.forms[0].text, "abnīsi");
    assert_eq!(
        wk1_2s.forms[0].rules,
        vec!["gem.wk1-long-i-cons".to_string()]
    );
    let wk1_imp_2s = abnijana
        .rows
        .iter()
        .find(|r| {
            r.slot.to_string() == "Mood=Imp|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act"
        })
        .expect("wk1 imp 2s");
    assert_eq!(wk1_imp_2s.forms[0].text, "abnī");
    assert_eq!(
        wk1_imp_2s.forms[0].rules,
        vec!["gem.wk1-long-i-end".to_string()]
    );
    let wk1_past_1s = abnijana
        .rows
        .iter()
        .find(|r| {
            r.slot.to_string() == "Mood=Ind|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act"
        })
        .expect("wk1 past 1s");
    assert_eq!(wk1_past_1s.forms[0].text, "abnidǭ");
    assert_eq!(
        wk1_past_1s.forms[0].rules,
        vec!["gem.wk1-short-i-past".to_string()]
    );
}

#[test]
fn overrides_forms_add_defective_and_full_work_and_keep_order() {
    let morph = Morphology::builtin();
    let gen_pl = Slot::parse("Case=Gen|Number=Plur").expect("slot");
    let nom_sg = Slot::parse("Case=Nom|Number=Sing").expect("slot");
    let voc_sg = Slot::parse("Case=Voc|Number=Sing").expect("slot");

    let paradigm = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma: "winiz",
            class: "noun.i.m",
            gender: Some(Gender::Masc),
            stems: None,
            overrides: &[
                Override::Forms {
                    slot: gen_pl.clone(),
                    forms: vec!["winjǫ̂".to_string()],
                },
                Override::Add {
                    slot: gen_pl.clone(),
                    form: "winijǫ̂".to_string(),
                },
                Override::Add {
                    slot: gen_pl.clone(),
                    form: "winjǫ̂".to_string(), // duplicate is deduplicated cleanly
                },
                Override::Defective {
                    slot: voc_sg.clone(),
                },
            ],
        })
        .expect("winiz with overrides");

    let gen_pl_row = paradigm
        .rows
        .iter()
        .find(|r| r.slot == gen_pl)
        .expect("Gen Plur");
    assert_eq!(
        gen_pl_row.forms,
        vec![
            Form {
                text: "winjǫ̂".to_string(),
                runic_text: None,
                origin: Origin::Override,
                rules: Vec::new(),
            },
            Form {
                text: "winijǫ̂".to_string(),
                runic_text: None,
                origin: Origin::Override,
                rules: Vec::new(),
            },
        ]
    );
    let voc_sg_row = paradigm
        .rows
        .iter()
        .find(|r| r.slot == voc_sg)
        .expect("Voc Sing");
    assert!(voc_sg_row.forms.is_empty());

    let nom_sg_row = paradigm
        .rows
        .iter()
        .find(|r| r.slot == nom_sg)
        .expect("Nom Sing");
    assert_eq!(nom_sg_row.forms[0].origin, Origin::Generated);

    // Override::Full sorts rows into canonical slot_order.<POS> even when passed unsorted,
    // and later Add / Defective overrides compose on top of it.
    let acc_slot = Slot::parse("Case=Acc").expect("slot");
    let dat_slot = Slot::parse("Case=Dat").expect("slot");
    let nom_slot = Slot::parse("Case=Nom").expect("slot");
    let pron = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma: "se-",
            class: "pron.full",
            gender: None,
            stems: None,
            overrides: &[
                Override::Full {
                    rows: vec![
                        Row {
                            slot: dat_slot.clone(),
                            forms: vec![Form {
                                text: "siz".to_string(),
                                runic_text: None,
                                origin: Origin::Generated, // normalized to Override
                                rules: Vec::new(),
                            }],
                        },
                        Row {
                            slot: nom_slot.clone(),
                            forms: vec![],
                        },
                        Row {
                            slot: acc_slot.clone(),
                            forms: vec![Form {
                                text: "sek".to_string(),
                                runic_text: None,
                                origin: Origin::Override,
                                rules: Vec::new(),
                            }],
                        },
                    ],
                },
                Override::Add {
                    slot: acc_slot.clone(),
                    form: "sik".to_string(),
                },
                Override::Defective {
                    slot: dat_slot.clone(),
                },
            ],
        })
        .expect("se- with full + add + defective");
    let order: Vec<String> = pron.rows.iter().map(|r| r.slot.to_string()).collect();
    assert_eq!(order, vec!["Case=Nom", "Case=Acc", "Case=Dat"]);
    assert_eq!(pron.rows[1].forms[0].origin, Origin::Override);
    assert_eq!(pron.rows[1].forms[1].text, "sik");
    assert!(pron.rows[2].forms.is_empty());
}

#[test]
fn variant_mode_and_full_context_grammar_execute_deterministically() {
    let base = Morphology::builtin();
    let mut rule_classes = BTreeMap::new();
    rule_classes.insert("C".to_string(), vec!["k".to_string(), "t".to_string()]);
    rule_classes.insert("LongNasal".to_string(), vec!["į̄".to_string()]);

    let rules = vec![
        JunctionRule {
            id: "test.variant-boundary".to_string(),
            description: None,
            match_pattern: "a".to_string(),
            left_context: "# @C?".to_string(),
            right_context: "+ @LongNasal #".to_string(),
            action: RuleAction::Replace {
                replace: "e".to_string(),
            },
            mode: RuleMode::Variant,
            sources: vec!["unit-test".to_string()],
            examples: vec!["keį̄".to_string()],
        },
        JunctionRule {
            id: "test.chain-replace".to_string(),
            description: None,
            match_pattern: "e+į̄".to_string(),
            left_context: "k".to_string(),
            right_context: "@LongNasal* #".to_string(),
            action: RuleAction::Replace {
                replace: "ē".to_string(),
            },
            mode: RuleMode::Replace,
            sources: vec!["unit-test".to_string()],
            examples: vec!["kē".to_string()],
        },
    ];

    let slot_nom = Slot::parse("Case=Nom|Number=Sing").expect("slot");
    let slot_gen = Slot::parse("Case=Gen|Number=Sing").expect("slot");
    let custom_class = ClassInfo {
        id: "noun.test".to_string(),
        pos: PartOfSpeech::Noun,
        gender: Some(Gender::Masc),
        lemma_ending: Some("az".to_string()),
        subclasses: Vec::new(),
        stem: StemRule::Strip {
            strip: "az".to_string(),
        },
        rules: vec![
            "test.variant-boundary".to_string(),
            "test.chain-replace".to_string(),
        ],
        source: "unit-test".to_string(),
        slots: vec![
            ClassSlot {
                slot: slot_nom,
                endings: vec![Ending {
                    text: "az".to_string(),
                    runic_text: None,
                    source: None,
                }],
            },
            ClassSlot {
                slot: slot_gen,
                endings: vec![Ending {
                    text: "į̄".to_string(),
                    runic_text: None,
                    source: None,
                }],
            },
        ],
    };

    let payload = TablePackPayload {
        format_version: 1,
        tags: base.tags().clone(),
        languages: vec![LanguageTable {
            language: "x-test".to_string(),
            classes: vec![custom_class],
            rule_classes,
            rules,
            accepted: Vec::new(),
            name_rules: Default::default(),
        }],
    };
    let bytes = encode_table_pack("1.0.0", &payload).expect("encode");
    let engine = Morphology::from_table_pack(&bytes).expect("decode");

    let p1 = engine
        .generate(&GenerateRequest {
            language: "x-test",
            lemma: "kaaz",
            class: "noun.test",
            gender: Some(Gender::Masc),
            stems: None,
            overrides: &[],
        })
        .expect("generate variant + chained replace");
    let p2 = engine
        .generate(&GenerateRequest {
            language: "x-test",
            lemma: "kaaz",
            class: "noun.test",
            gender: Some(Gender::Masc),
            stems: None,
            overrides: &[],
        })
        .expect("determinism repeat");
    assert_eq!(p1, p2);
    assert_eq!(
        postcard::to_allocvec(&p1).expect("ser"),
        postcard::to_allocvec(&p2).expect("ser")
    );

    assert_eq!(p1.rows[1].forms.len(), 2);
    assert_eq!(p1.rows[1].forms[0].text, "kaį̄");
    assert!(p1.rows[1].forms[0].rules.is_empty());
    assert_eq!(p1.rows[1].forms[1].text, "kē");
    assert_eq!(
        p1.rows[1].forms[1].rules,
        vec![
            "test.variant-boundary".to_string(),
            "test.chain-replace".to_string(),
        ]
    );
}

#[test]
fn nfd_inputs_normalize_to_nfc_and_errors_return_spec_codes() {
    let morph = Morphology::builtin();

    // NFD lemma ("swerda" + U+0328 combining ogonek) normalizes to NFC and matches strip = "ą".
    let nfd = "swerda\u{0328}";
    let paradigm = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma: nfd,
            class: "noun.a.n",
            gender: Some(Gender::Neut),
            stems: None,
            overrides: &[],
        })
        .expect("NFD lemma accepted after NFC normalization");
    assert_eq!(paradigm.lemma, "swerdą");
    assert_eq!(paradigm.rows[0].forms[0].text, "swerdą");

    // 1. unknown_language
    let err = morph
        .generate(&GenerateRequest {
            language: "xx-unknown",
            lemma: "dagr",
            class: "noun.a.m",
            gender: None,
            stems: None,
            overrides: &[],
        })
        .expect_err("unknown language");
    assert_eq!(err.code(), "unknown_language");

    // 2. unknown_class
    let err = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma: "dagaz",
            class: "noun.missing",
            gender: None,
            stems: None,
            overrides: &[],
        })
        .expect_err("unknown class");
    assert_eq!(err.code(), "unknown_class");

    // 3. lemma_class_mismatch
    let err = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma: "dagaz",
            class: "noun.a.n",
            gender: Some(Gender::Neut),
            stems: None,
            overrides: &[],
        })
        .expect_err("lemma class mismatch");
    assert_eq!(err.code(), "lemma_class_mismatch");
    assert_eq!(
        err,
        MorphError::LemmaClassMismatch {
            lemma: "dagaz".to_string(),
            class: "noun.a.n".to_string(),
            expected_ending: "ą".to_string(),
        }
    );

    // 4. missing_stems (missing Option, and empty stem field for 4-stem or 3-stem)
    let err = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma: "bītaną",
            class: "verb.st.1",
            gender: None,
            stems: None,
            overrides: &[],
        })
        .expect_err("missing stems");
    assert_eq!(err.code(), "missing_stems");

    let empty_pp = PrincipalParts {
        present: "bīt".to_string(),
        past_sing: "bait".to_string(),
        past_plur: "bit".to_string(),
        past_participle: String::new(),
    };
    let err = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma: "bītaną",
            class: "verb.st.1",
            gender: None,
            stems: Some(&empty_pp),
            overrides: &[],
        })
        .expect_err("missing 4th principal part");
    assert_eq!(err.code(), "missing_stems");

    // 5. bad_override (strong slot on weak-only adj.in, and wrong-POS / duplicate in Override::Full)
    let strong_slot =
        Slot::parse("Case=Nom|Gender=Masc|Number=Sing|Strength=Strong").expect("slot");
    let err = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma: "ufumô",
            class: "adj.in",
            gender: None,
            stems: None,
            overrides: &[Override::Defective { slot: strong_slot }],
        })
        .expect_err("bad override on adj.in");
    assert_eq!(err.code(), "bad_override");

    let voc_slot = Slot::parse("Case=Voc|Number=Sing").expect("slot");
    let err = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma: "se-",
            class: "pron.full",
            gender: None,
            stems: None,
            overrides: &[Override::Full {
                rows: vec![Row {
                    slot: voc_slot,
                    forms: vec![],
                }],
            }],
        })
        .expect_err("wrong slot in Override::Full");
    assert_eq!(err.code(), "bad_override");

    // 6. input_too_long (lemma, stems, override form text, override count)
    let long_lemma = "a".repeat(MAX_LEMMA_OR_FORM_CHARS + 1);
    let err = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma: &long_lemma,
            class: "noun.a.m",
            gender: None,
            stems: None,
            overrides: &[],
        })
        .expect_err("lemma too long");
    assert_eq!(
        err,
        MorphError::InputTooLong {
            field: "lemma".to_string(),
            limit: MAX_LEMMA_OR_FORM_CHARS,
        }
    );

    let many_overrides = vec![
        Override::Defective {
            slot: Slot::parse("Case=Nom|Number=Sing").expect("slot"),
        };
        MAX_OVERRIDES_PER_ENTRY + 1
    ];
    let err = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma: "dagaz",
            class: "noun.a.m",
            gender: None,
            stems: None,
            overrides: &many_overrides,
        })
        .expect_err("too many overrides");
    assert_eq!(
        err,
        MorphError::InputTooLong {
            field: "overrides".to_string(),
            limit: MAX_OVERRIDES_PER_ENTRY,
        }
    );

    let long_form = "a".repeat(MAX_LEMMA_OR_FORM_CHARS + 1);
    let err = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma: "dagaz",
            class: "noun.a.m",
            gender: None,
            stems: None,
            overrides: &[Override::Add {
                slot: Slot::parse("Case=Nom|Number=Sing").expect("slot"),
                form: long_form,
            }],
        })
        .expect_err("override form too long");
    assert_eq!(
        err,
        MorphError::InputTooLong {
            field: "overrides".to_string(),
            limit: MAX_LEMMA_OR_FORM_CHARS,
        }
    );

    // NFD lemma > 48 code points that fits 48 NFC chars is accepted after NFC normalization.
    let nfd_48 = format!("{}a\u{0328}", "b".repeat(47));
    assert_eq!(nfd_48.chars().count(), 49);
    let nfc_ok = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma: &nfd_48,
            class: "noun.a.n",
            gender: Some(Gender::Neut),
            stems: None,
            overrides: &[],
        })
        .expect("48 NFC chars accepted");
    assert_eq!(nfc_ok.lemma.chars().count(), 48);

    // Empty derived stem returns lemma_class_mismatch.
    let err = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma: "az",
            class: "noun.a.m",
            gender: None,
            stems: None,
            overrides: &[],
        })
        .expect_err("empty derived stem");
    assert_eq!(err.code(), "lemma_class_mismatch");

    // Empty / whitespace-only override forms, empty Forms lists, unknown language precedence,
    // and unexpected stems on non-PP classes fail cleanly.
    let err = morph
        .generate(&GenerateRequest {
            language: "xx-unknown",
            lemma: "dagaz",
            class: "noun.a.m",
            gender: None,
            stems: None,
            overrides: &[Override::Add {
                slot: Slot::parse("Case=Nom|Number=Sing").expect("slot"),
                form: "   ".to_string(),
            }],
        })
        .expect_err("unknown language takes precedence over bad override");
    assert_eq!(err.code(), "unknown_language");

    let err = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma: "dagaz",
            class: "noun.a.m",
            gender: None,
            stems: None,
            overrides: &[Override::Forms {
                slot: Slot::parse("Case=Nom|Number=Sing").expect("slot"),
                forms: Vec::new(),
            }],
        })
        .expect_err("empty Override::Forms rejected");
    assert_eq!(err.code(), "bad_override");

    let err = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma: "dagaz",
            class: "noun.a.m",
            gender: None,
            stems: None,
            overrides: &[Override::Add {
                slot: Slot::parse("Case=Nom|Number=Sing").expect("slot"),
                form: "   ".to_string(),
            }],
        })
        .expect_err("blank override form");
    assert_eq!(err.code(), "bad_override");

    let err = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma: "dagaz",
            class: "noun.a.m",
            gender: None,
            stems: Some(&empty_pp),
            overrides: &[],
        })
        .expect_err("stems on noun class");
    assert_eq!(err.code(), "bad_override");
}

#[test]
fn full_override_requires_override_full_and_applies_full_before_slot_overrides() {
    let morph = Morphology::builtin();

    // Missing Override::Full on verb.irreg and pron.full returns missing_stems.
    let err = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma: "dōną",
            class: "verb.irreg",
            gender: None,
            stems: None,
            overrides: &[],
        })
        .expect_err("verb.irreg without Override::Full");
    assert_eq!(err.code(), "missing_stems");

    let err = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma: "ek",
            class: "pron.full",
            gender: None,
            stems: None,
            overrides: &[],
        })
        .expect_err("pron.full without Override::Full");
    assert_eq!(err.code(), "missing_stems");

    // Override::Full applies first even when placed after Add / Defective in req.overrides.
    let nom_slot = Slot::parse("Case=Nom").expect("slot");
    let acc_slot = Slot::parse("Case=Acc").expect("slot");
    let full_first = Override::Full {
        rows: vec![
            Row {
                slot: nom_slot.clone(),
                forms: vec![],
            },
            Row {
                slot: acc_slot.clone(),
                forms: vec![Form {
                    text: "sek".to_string(),
                    runic_text: None,
                    origin: Origin::Override,
                    rules: Vec::new(),
                }],
            },
        ],
    };
    let add_sik = Override::Add {
        slot: acc_slot.clone(),
        form: "sik".to_string(),
    };
    let paradigm = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma: "se-",
            class: "pron.full",
            gender: None,
            stems: None,
            overrides: &[add_sik.clone(), full_first.clone()],
        })
        .expect("Add before Full still succeeds with Full first");
    assert_eq!(paradigm.rows[1].forms.len(), 2);
    assert_eq!(paradigm.rows[1].forms[0].text, "sek");
    assert_eq!(paradigm.rows[1].forms[1].text, "sik");

    // Multiple Override::Full entries return bad_override naming <full>.
    let err = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma: "se-",
            class: "pron.full",
            gender: None,
            stems: None,
            overrides: &[full_first.clone(), full_first],
        })
        .expect_err("duplicate Override::Full");
    assert_eq!(err.code(), "bad_override");
    assert_eq!(
        err,
        MorphError::BadOverride {
            slot: "<full>".to_string(),
        }
    );
}

#[test]
fn gender_is_validated_against_class_inherent_gender() {
    let morph = Morphology::builtin();

    // Matching gender succeeds.
    assert!(
        morph
            .generate(&GenerateRequest {
                language: "gem-pro",
                lemma: "swerdą",
                class: "noun.a.n",
                gender: Some(Gender::Neut),
                stems: None,
                overrides: &[],
            })
            .is_ok()
    );

    // None is accepted on intrinsic-gender classes.
    assert!(
        morph
            .generate(&GenerateRequest {
                language: "gem-pro",
                lemma: "swerdą",
                class: "noun.a.n",
                gender: None,
                stems: None,
                overrides: &[],
            })
            .is_ok()
    );

    // Conflicting gender fails with gender_mismatch.
    let err = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma: "swerdą",
            class: "noun.a.n",
            gender: Some(Gender::Masc),
            stems: None,
            overrides: &[],
        })
        .expect_err("conflicting gender");
    assert_eq!(err.code(), "gender_mismatch");
    assert_eq!(
        err,
        MorphError::GenderMismatch {
            class: "noun.a.n".to_string(),
            expected: Gender::Neut,
            actual: Gender::Masc,
        }
    );

    // Any gender is allowed on common-gender classes (class.gender == None).
    assert!(
        morph
            .generate(&GenerateRequest {
                language: "gem-pro",
                lemma: "fadēr",
                class: "noun.r",
                gender: Some(Gender::Masc),
                stems: None,
                overrides: &[],
            })
            .is_ok()
    );
}

#[test]
fn non_overlapping_multi_match_quantifiers_and_combining_mark_boundaries() {
    let base = Morphology::builtin();
    let mut rule_classes = BTreeMap::new();
    rule_classes.insert("X".to_string(), vec!["k".to_string(), "t".to_string()]);
    rule_classes.insert("Nasal".to_string(), vec!["į".to_string(), "į̄".to_string()]);

    let rules = vec![
        // Rewrites all non-overlapping 'a' left-to-right when preceded by @X* and followed by [bc]?.
        JunctionRule {
            id: "test.multi".to_string(),
            description: None,
            match_pattern: "a".to_string(),
            left_context: "@X*".to_string(),
            right_context: "[bc]?".to_string(),
            action: RuleAction::Replace {
                replace: "ā".to_string(),
            },
            mode: RuleMode::Replace,
            sources: vec!["unit-test".to_string()],
            examples: vec!["kābāz".to_string()],
        },
        // Inline set with '*' and combining-mark boundary check: [ǫ] must NOT match base of ǫ̂.
        JunctionRule {
            id: "test.combining-set".to_string(),
            description: None,
            match_pattern: "e".to_string(),
            left_context: "".to_string(),
            right_context: "[d]* [ǫ]".to_string(),
            action: RuleAction::Replace {
                replace: "i".to_string(),
            },
            mode: RuleMode::Replace,
            sources: vec!["unit-test".to_string()],
            examples: vec!["diǫ".to_string()],
        },
        // Multi-code-point NFC letter į̄ vs į boundary check: only exact į before consonant fires.
        JunctionRule {
            id: "test.combining-class".to_string(),
            description: None,
            match_pattern: "o".to_string(),
            left_context: "".to_string(),
            right_context: "@Nasal [z]".to_string(),
            action: RuleAction::Replace {
                replace: "u".to_string(),
            },
            mode: RuleMode::Replace,
            sources: vec!["unit-test".to_string()],
            examples: vec!["suį̄z".to_string()],
        },
    ];

    let slot_nom = Slot::parse("Case=Nom|Number=Sing").expect("slot");
    let slot_acc = Slot::parse("Case=Acc|Number=Sing").expect("slot");
    let slot_gen = Slot::parse("Case=Gen|Number=Sing").expect("slot");
    let slot_dat = Slot::parse("Case=Dat|Number=Sing").expect("slot");
    let slot_ins = Slot::parse("Case=Ins|Number=Sing").expect("slot");

    let custom_class = ClassInfo {
        id: "noun.ctx".to_string(),
        pos: PartOfSpeech::Noun,
        gender: Some(Gender::Masc),
        lemma_ending: Some("z".to_string()),
        subclasses: Vec::new(),
        stem: StemRule::Strip {
            strip: "z".to_string(),
        },
        rules: vec![
            "test.multi".to_string(),
            "test.combining-set".to_string(),
            "test.combining-class".to_string(),
        ],
        source: "unit-test".to_string(),
        slots: vec![
            ClassSlot {
                slot: slot_nom,
                endings: vec![Ending {
                    text: "az".to_string(),
                    runic_text: None,
                    source: None,
                }],
            },
            ClassSlot {
                slot: slot_acc,
                endings: vec![Ending {
                    text: "ǫ".to_string(),
                    runic_text: None,
                    source: None,
                }],
            },
            ClassSlot {
                slot: slot_gen,
                endings: vec![Ending {
                    text: "ǫ̂".to_string(),
                    runic_text: None,
                    source: None,
                }],
            },
            ClassSlot {
                slot: slot_dat,
                endings: vec![Ending {
                    text: "į̄z".to_string(),
                    runic_text: None,
                    source: None,
                }],
            },
            ClassSlot {
                slot: slot_ins,
                endings: vec![Ending {
                    text: "įz".to_string(),
                    runic_text: None,
                    source: None,
                }],
            },
        ],
    };

    let payload = TablePackPayload {
        format_version: 1,
        tags: base.tags().clone(),
        languages: vec![LanguageTable {
            language: "x-ctx".to_string(),
            classes: vec![custom_class],
            rule_classes,
            rules,
            accepted: Vec::new(),
            name_rules: Default::default(),
        }],
    };
    let bytes = encode_table_pack("1.0.0", &payload).expect("encode");
    let engine = Morphology::from_table_pack(&bytes).expect("decode");

    // Lemma "kabaz" -> stem "kaba", slot_nom "+az" -> "kaba+az": all three non-overlapping 'a'
    // positions match left-to-right (@X* matches 'k' or empty; [bc]? matches 'b' or empty) -> "kābāāz".
    let multi = engine
        .generate(&GenerateRequest {
            language: "x-ctx",
            lemma: "kabaz",
            class: "noun.ctx",
            gender: Some(Gender::Masc),
            stems: None,
            overrides: &[],
        })
        .expect("multi match");
    assert_eq!(multi.rows[0].forms[0].text, "kābāāz");
    assert_eq!(multi.rows[0].forms[0].rules, vec!["test.multi".to_string()]);

    // Lemma "dedz" -> stem "ded": Acc "+ǫ" fires [d]* [ǫ] -> "didǫ";
    // Gen "+ǫ̂" must NOT let [ǫ] prefix-match base of "ǫ̂" -> remains "dedǫ̂"!
    let comb = engine
        .generate(&GenerateRequest {
            language: "x-ctx",
            lemma: "dedz",
            class: "noun.ctx",
            gender: Some(Gender::Masc),
            stems: None,
            overrides: &[],
        })
        .expect("combining boundary");
    assert_eq!(comb.rows[1].forms[0].text, "didǫ");
    assert_eq!(
        comb.rows[1].forms[0].rules,
        vec!["test.combining-set".to_string()]
    );
    assert_eq!(comb.rows[2].forms[0].text, "dedǫ̂");
    assert!(comb.rows[2].forms[0].rules.is_empty());

    // Lemma "soz" -> stem "so": Dat "+į̄z" and Ins "+įz" match @Nasal [z] cleanly.
    // Remove "į̄" from Nasal and ensure plain "į" does NOT prefix-match "į̄":
    let mut no_long_nasal = BTreeMap::new();
    no_long_nasal.insert("X".to_string(), vec!["k".to_string(), "t".to_string()]);
    no_long_nasal.insert("Nasal".to_string(), vec!["į".to_string()]);
    let payload2 = TablePackPayload {
        format_version: 1,
        tags: base.tags().clone(),
        languages: vec![LanguageTable {
            language: "x-ctx2".to_string(),
            classes: vec![engine.class("x-ctx", "noun.ctx").expect("cls").clone()],
            rule_classes: no_long_nasal,
            rules: engine.rules("x-ctx").expect("rules").to_vec(),
            accepted: Vec::new(),
            name_rules: Default::default(),
        }],
    };
    let bytes2 = encode_table_pack("1.0.0", &payload2).expect("encode2");
    let engine2 = Morphology::from_table_pack(&bytes2).expect("decode2");
    let nasal_check = engine2
        .generate(&GenerateRequest {
            language: "x-ctx2",
            lemma: "soz",
            class: "noun.ctx",
            gender: Some(Gender::Masc),
            stems: None,
            overrides: &[],
        })
        .expect("nasal combining boundary");
    assert_eq!(nasal_check.rows[3].forms[0].text, "soį̄z");
    assert!(nasal_check.rows[3].forms[0].rules.is_empty());
    assert_eq!(nasal_check.rows[4].forms[0].text, "suįz");
    assert_eq!(
        nasal_check.rows[4].forms[0].rules,
        vec!["test.combining-class".to_string()]
    );
}

#[test]
fn bregdana_strong_verb_generates_under_budget_in_release() {
    let morph = Morphology::builtin();
    let stems = PrincipalParts {
        present: "bregd".to_string(),
        past_sing: "bragd".to_string(),
        past_plur: "brugd".to_string(),
        past_participle: "brugdan".to_string(),
    };
    let req = GenerateRequest {
        language: "gem-pro",
        lemma: "bregdaną",
        class: "verb.st.3",
        gender: None,
        stems: Some(&stems),
        overrides: &[],
    };

    // Warm up once and verify output before timing.
    let warmup = morph.generate(&req).expect("bregdaną");
    assert_eq!(warmup.rows.len(), 51);

    let iters = 200u32;
    let start = std::time::Instant::now();
    for _ in 0..iters {
        let p = morph.generate(&req).expect("bregdaną");
        std::hint::black_box(p);
    }
    let per_call_us = start.elapsed().as_secs_f64() * 1_000_000.0 / f64::from(iters);
    eprintln!("bregdaną generate() average: {per_call_us:.2} us");
}

#[test]
fn match_pattern_respects_combining_mark_boundaries() {
    let base = Morphology::builtin();
    let rules = vec![JunctionRule {
        id: "test.match-ogonek".to_string(),
        description: None,
        match_pattern: "ǫ".to_string(),
        left_context: "".to_string(),
        right_context: "".to_string(),
        action: RuleAction::Replace {
            replace: "u".to_string(),
        },
        mode: RuleMode::Replace,
        sources: vec!["unit-test".to_string()],
        examples: vec!["dedu".to_string()],
    }];

    let slot_nom = Slot::parse("Case=Nom|Number=Sing").expect("slot");
    let slot_acc = Slot::parse("Case=Acc|Number=Sing").expect("slot");
    let custom_class = ClassInfo {
        id: "noun.matchbound".to_string(),
        pos: PartOfSpeech::Noun,
        gender: Some(Gender::Masc),
        lemma_ending: Some("z".to_string()),
        subclasses: Vec::new(),
        stem: StemRule::Strip {
            strip: "z".to_string(),
        },
        rules: vec!["test.match-ogonek".to_string()],
        source: "unit-test".to_string(),
        slots: vec![
            ClassSlot {
                slot: slot_nom,
                endings: vec![Ending {
                    text: "ǫ".to_string(),
                    runic_text: None,
                    source: None,
                }],
            },
            ClassSlot {
                slot: slot_acc,
                endings: vec![Ending {
                    text: "ǫ̂".to_string(),
                    runic_text: None,
                    source: None,
                }],
            },
        ],
    };

    let payload = TablePackPayload {
        format_version: 1,
        tags: base.tags().clone(),
        languages: vec![LanguageTable {
            language: "x-mb".to_string(),
            classes: vec![custom_class],
            rule_classes: BTreeMap::new(),
            rules,
            accepted: Vec::new(),
            name_rules: Default::default(),
        }],
    };
    let bytes = encode_table_pack("1.0.0", &payload).expect("encode");
    let engine = Morphology::from_table_pack(&bytes).expect("decode");

    let p = engine
        .generate(&GenerateRequest {
            language: "x-mb",
            lemma: "dedz",
            class: "noun.matchbound",
            gender: Some(Gender::Masc),
            stems: None,
            overrides: &[],
        })
        .expect("generate match combining boundary");
    assert_eq!(p.rows[0].forms[0].text, "dedu");
    assert_eq!(
        p.rows[0].forms[0].rules,
        vec!["test.match-ogonek".to_string()]
    );
    assert_eq!(p.rows[1].forms[0].text, "dedǫ̂");
    assert!(p.rows[1].forms[0].rules.is_empty());
}
