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
                origin: Origin::Generated,
                rules: Vec::new(),
            },
            Form {
                text: "swirdis".to_string(),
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
                origin: Origin::Override,
                rules: Vec::new(),
            },
            Form {
                text: "winijǫ̂".to_string(),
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
                    source: None,
                }],
            },
            ClassSlot {
                slot: slot_gen,
                endings: vec![Ending {
                    text: "į̄".to_string(),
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
            language: "non",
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
}
