#[cfg(feature = "authoring")]
mod suite {
    use std::path::PathBuf;

    use serde::{Deserialize, Serialize};
    use unicode_normalization::UnicodeNormalization;
    use wurda_morphology::tablepack::encode_table_pack;
    use wurda_morphology::{
        AcceptedDifference, AnalyseRequest, Analysis, Difference, Form, Gender, GenerateRequest,
        LanguageTable, Morphology, Origin, Override, Paradigm, PrincipalParts, ReferenceForm, Row,
        Slot, TablePackPayload,
    };

    #[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
    struct VectorSuite {
        format_version: u32,
        language: String,
        generate: Vec<GenerateVector>,
        generate_errors: Vec<GenerateErrorVector>,
        analyse: Vec<AnalyseVector>,
        analyse_errors: Vec<AnalyseErrorVector>,
        compare_and_accept: CompareAcceptVector,
        wiktionary_oracle: WiktionaryOracleVector,
    }

    #[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
    struct GenerateVector {
        id: String,
        lemma: String,
        class: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        gender: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        stems: Option<StemsInput>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        overrides: Vec<OverrideInput>,
        paradigm: ParadigmVector,
    }

    #[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
    struct StemsInput {
        present: String,
        past_sing: String,
        past_plur: String,
        past_participle: String,
    }

    #[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
    #[serde(tag = "kind")]
    enum OverrideInput {
        Add { slot: String, form: String },
        Full { rows: Vec<OverrideRowInput> },
    }

    #[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
    struct OverrideRowInput {
        slot: String,
        forms: Vec<String>,
    }

    #[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
    struct ParadigmVector {
        lemma: String,
        class: String,
        rows: Vec<RowVector>,
    }

    #[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
    struct RowVector {
        slot: String,
        forms: Vec<FormVector>,
    }

    #[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
    struct FormVector {
        text: String,
        origin: String,
        rules: Vec<String>,
    }

    #[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
    struct GenerateErrorVector {
        id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        language: Option<String>,
        lemma: String,
        class: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        gender: Option<String>,
        expected_code: String,
    }

    #[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
    struct AnalyseVector {
        id: String,
        form: String,
        max: u8,
        candidates: Vec<AnalysisVector>,
    }

    #[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
    struct AnalysisVector {
        lemma: String,
        class: String,
        slot: String,
        score: u32,
        undone_rules: Vec<String>,
    }

    #[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
    struct AnalyseErrorVector {
        id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        language: Option<String>,
        form: String,
        max: u8,
        expected_code: String,
    }

    #[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
    struct CompareAcceptVector {
        lemma: String,
        class: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        gender: Option<String>,
        accepted_entry_id: String,
        non_matching_entry_id: String,
        accepted_slot: String,
        accepted_wurda_forms: Vec<String>,
        accepted_wiktionary_forms: Vec<String>,
        unfiltered_diffs: Vec<DifferenceVector>,
        filtered_for_matching_id: Vec<DifferenceVector>,
        filtered_for_non_matching_id: Vec<DifferenceVector>,
    }

    #[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
    struct DifferenceVector {
        slot: String,
        kind: String,
        wurda_forms: Vec<String>,
        wiktionary_forms: Vec<String>,
    }

    #[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
    struct WiktionaryOracleVector {
        fixture_file: String,
        expected_total_lines: usize,
        expected_total_unexplained: usize,
        expected_clean_classes: Vec<String>,
        expected_diffs: Vec<OracleDiffVector>,
    }

    #[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
    struct OracleDiffVector {
        entry_id: String,
        class_id: String,
        slot: String,
        kind: String,
        wurda_forms: Vec<String>,
        wiktionary_forms: Vec<String>,
    }

    fn load_stored_suite() -> VectorSuite {
        let raw = include_str!("vectors/morphology.json");
        let suite: VectorSuite = serde_json::from_str(raw).expect("parse stored morphology.json");
        assert_eq!(suite.format_version, 1);
        suite
    }

    fn parse_gender(raw: Option<&str>) -> Option<Gender> {
        raw.map(|g| match g {
            "Masc" => Gender::Masc,
            "Fem" => Gender::Fem,
            "Neut" => Gender::Neut,
            other => panic!("unexpected gender {other}"),
        })
    }

    fn origin_str(origin: Origin) -> &'static str {
        match origin {
            Origin::Generated => "Generated",
            Origin::Override => "Override",
        }
    }

    fn paradigm_to_vector(p: &Paradigm) -> ParadigmVector {
        ParadigmVector {
            lemma: p.lemma.clone(),
            class: p.class.clone(),
            rows: p
                .rows
                .iter()
                .map(|r| RowVector {
                    slot: r.slot.to_string(),
                    forms: r
                        .forms
                        .iter()
                        .map(|f| FormVector {
                            text: f.text.clone(),
                            origin: origin_str(f.origin).to_string(),
                            rules: f.rules.clone(),
                        })
                        .collect(),
                })
                .collect(),
        }
    }

    fn analyses_to_vectors(items: &[Analysis]) -> Vec<AnalysisVector> {
        items
            .iter()
            .map(|a| AnalysisVector {
                lemma: a.lemma.clone(),
                class: a.class.clone(),
                slot: a.slot.to_string(),
                score: a.score,
                undone_rules: a.undone_rules.clone(),
            })
            .collect()
    }

    fn diffs_to_vectors(diffs: &[Difference]) -> Vec<DifferenceVector> {
        diffs
            .iter()
            .map(|d| DifferenceVector {
                slot: d.slot.to_string(),
                kind: d.kind.as_str().to_string(),
                wurda_forms: d.wurda_forms.clone(),
                wiktionary_forms: d.wiktionary_forms.clone(),
            })
            .collect()
    }

    struct GenerateSpec {
        id: &'static str,
        lemma: &'static str,
        class: &'static str,
        gender: Option<&'static str>,
        stems: Option<(&'static str, &'static str, &'static str, &'static str)>,
        overrides: Vec<OverrideInput>,
    }

    fn generate_specs() -> Vec<GenerateSpec> {
        vec![
            GenerateSpec {
                id: "noun-a-n-swerda",
                lemma: "swerdą",
                class: "noun.a.n",
                gender: Some("Neut"),
                stems: None,
                overrides: vec![],
            },
            GenerateSpec {
                id: "noun-ja-m-harjaz",
                lemma: "harjaz",
                class: "noun.ja.m",
                gender: Some("Masc"),
                stems: None,
                overrides: vec![],
            },
            GenerateSpec {
                id: "noun-ja-m-hirdijaz",
                lemma: "hirdijaz",
                class: "noun.ja.m",
                gender: Some("Masc"),
                stems: None,
                overrides: vec![],
            },
            GenerateSpec {
                id: "noun-r-theuhter",
                lemma: "þeuhtēr",
                class: "noun.r",
                gender: Some("Masc"),
                stems: None,
                overrides: vec![],
            },
            GenerateSpec {
                id: "noun-root-burgz",
                lemma: "burgz",
                class: "noun.root",
                gender: Some("Fem"),
                stems: None,
                overrides: vec![],
            },
            GenerateSpec {
                id: "noun-root-s-riks",
                lemma: "rīks",
                class: "noun.root.s",
                gender: Some("Masc"),
                stems: None,
                overrides: vec![],
            },
            GenerateSpec {
                id: "adj-a-langaz",
                lemma: "langaz",
                class: "adj.a",
                gender: None,
                stems: None,
                overrides: vec![],
            },
            GenerateSpec {
                id: "adj-i-seliz",
                lemma: "sēliz",
                class: "adj.i",
                gender: None,
                stems: None,
                overrides: vec![],
            },
            GenerateSpec {
                id: "verb-st3-belgana",
                lemma: "belganą",
                class: "verb.st.3",
                gender: None,
                stems: Some(("belg", "balg", "bulg", "bulg")),
                overrides: vec![],
            },
            GenerateSpec {
                id: "verb-stj5-bidjana",
                lemma: "bidjaną",
                class: "verb.st-j.5",
                gender: None,
                stems: Some(("bidj", "bad", "bēd", "bed")),
                overrides: vec![],
            },
            GenerateSpec {
                id: "verb-wk1-abnijana",
                lemma: "abnijaną",
                class: "verb.wk.1",
                gender: None,
                stems: None,
                overrides: vec![],
            },
            GenerateSpec {
                id: "verb-wk3j-hugjana",
                lemma: "hugjaną",
                class: "verb.wk.3-j",
                gender: None,
                stems: None,
                overrides: vec![],
            },
            GenerateSpec {
                id: "verb-wk4-fullnana",
                lemma: "fullnaną",
                class: "verb.wk.4",
                gender: None,
                stems: None,
                overrides: vec![],
            },
            GenerateSpec {
                id: "verb-pp-witana",
                lemma: "witaną",
                class: "verb.pp",
                gender: None,
                stems: Some(("wit", "wait", "wiss", "wiss")),
                overrides: vec![],
            },
            GenerateSpec {
                id: "verb-irreg-dona-with-full-override-and-add",
                lemma: "dōną",
                class: "verb.irreg",
                gender: None,
                stems: None,
                overrides: vec![
                    OverrideInput::Add {
                        slot: "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act"
                            .to_string(),
                        form: "dōmi-alt".to_string(),
                    },
                    OverrideInput::Full {
                        rows: vec![
                            OverrideRowInput {
                                slot: "VerbForm=Inf".to_string(),
                                forms: vec!["dōną".to_string()],
                            },
                            OverrideRowInput {
                                slot: "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act"
                                    .to_string(),
                                forms: vec!["dōmi".to_string()],
                            },
                        ],
                    },
                ],
            },
            GenerateSpec {
                id: "pron-full-ek-with-defective",
                lemma: "ek",
                class: "pron.full",
                gender: None,
                stems: None,
                overrides: vec![OverrideInput::Full {
                    rows: vec![
                        OverrideRowInput {
                            slot: "Case=Nom|Number=Sing".to_string(),
                            forms: vec!["ek".to_string(), "ik".to_string()],
                        },
                        OverrideRowInput {
                            slot: "Case=Gen|Number=Sing".to_string(),
                            forms: vec![],
                        },
                        OverrideRowInput {
                            slot: "Case=Dat|Number=Sing".to_string(),
                            forms: vec!["miz".to_string()],
                        },
                    ],
                }],
            },
        ]
    }

    fn build_overrides(inputs: &[OverrideInput]) -> Vec<Override> {
        inputs
            .iter()
            .map(|ov| match ov {
                OverrideInput::Add { slot, form } => Override::Add {
                    slot: Slot::parse(slot).expect("parse override slot"),
                    form: form.clone(),
                },
                OverrideInput::Full { rows } => Override::Full {
                    rows: rows
                        .iter()
                        .map(|r| Row {
                            slot: Slot::parse(&r.slot).expect("parse full row slot"),
                            forms: r
                                .forms
                                .iter()
                                .map(|text| Form {
                                    text: text.clone(),
                                    runic_text: None,
                                    origin: Origin::Override,
                                    rules: Vec::new(),
                                })
                                .collect(),
                        })
                        .collect(),
                },
            })
            .collect()
    }

    fn run_generate_vectors(morph: &Morphology, language: &str) -> Vec<GenerateVector> {
        generate_specs()
            .into_iter()
            .map(|spec| {
                let stems_input = spec.stems.map(|(p, ps, pp, pt)| StemsInput {
                    present: p.to_string(),
                    past_sing: ps.to_string(),
                    past_plur: pp.to_string(),
                    past_participle: pt.to_string(),
                });
                let pp = stems_input.as_ref().map(|s| PrincipalParts {
                    present: s.present.clone(),
                    past_sing: s.past_sing.clone(),
                    past_plur: s.past_plur.clone(),
                    past_participle: s.past_participle.clone(),
                });
                let overrides = build_overrides(&spec.overrides);
                let paradigm = morph
                    .generate(&GenerateRequest {
                        language,
                        lemma: spec.lemma,
                        class: spec.class,
                        gender: parse_gender(spec.gender),
                        stems: pp.as_ref(),
                        overrides: &overrides,
                    })
                    .unwrap_or_else(|e| panic!("generate {} failed: {e}", spec.id));
                GenerateVector {
                    id: spec.id.to_string(),
                    lemma: spec.lemma.to_string(),
                    class: spec.class.to_string(),
                    gender: spec.gender.map(str::to_string),
                    stems: stems_input,
                    overrides: spec.overrides,
                    paradigm: paradigm_to_vector(&paradigm),
                }
            })
            .collect()
    }

    fn run_generate_error_vectors(morph: &Morphology, language: &str) -> Vec<GenerateErrorVector> {
        [
            (
                "gender-mismatch-swerda",
                None,
                "swerdą",
                "noun.a.n",
                Some("Masc"),
            ),
            (
                "missing-stems-strong-verb",
                None,
                "belganą",
                "verb.st.3",
                None,
            ),
            (
                "missing-stems-full-override",
                None,
                "dōną",
                "verb.irreg",
                None,
            ),
            (
                "unknown-language",
                Some("xx-unknown"),
                "swerdą",
                "noun.a.n",
                None,
            ),
            ("unknown-class", None, "swerdą", "noun.missing", None),
        ]
        .into_iter()
        .map(|(id, lang_override, lemma, class, gender)| {
            let err = morph
                .generate(&GenerateRequest {
                    language: lang_override.unwrap_or(language),
                    lemma,
                    class,
                    gender: parse_gender(gender),
                    stems: None,
                    overrides: &[],
                })
                .expect_err(id);
            GenerateErrorVector {
                id: id.to_string(),
                language: lang_override.map(str::to_string),
                lemma: lemma.to_string(),
                class: class.to_string(),
                gender: gender.map(str::to_string),
                expected_code: err.code().to_string(),
            }
        })
        .collect()
    }

    fn run_analyse_vectors(morph: &Morphology, language: &str) -> Vec<AnalyseVector> {
        [
            ("swerdamaz-spec-example", "swerdamaz", 0),
            ("swirdis-raise-e-undo", "swirdis", 20),
            ("hirdis-nfd-normalized", "hirdi\u{0304}s", 10),
            ("abiso-weak-verb", "abisō", 20),
            ("abahandijo-ja-adj", "abahandijō", 20),
            ("abagebanato-ato-slot", "abagebanatō", 20),
            ("empty-form-returns-empty", "", 10),
            (
                "balht-past-stem-excluded-in-standalone-analyse",
                "balht",
                20,
            ),
        ]
        .into_iter()
        .map(|(id, form, max)| {
            let items = morph
                .analyse(&AnalyseRequest {
                    language,
                    form,
                    max,
                })
                .unwrap_or_else(|e| panic!("analyse {id} failed: {e}"));
            AnalyseVector {
                id: id.to_string(),
                form: form.to_string(),
                max,
                candidates: analyses_to_vectors(&items),
            }
        })
        .collect()
    }

    fn run_analyse_error_vectors(morph: &Morphology, language: &str) -> Vec<AnalyseErrorVector> {
        let long_form = "a".repeat(49);
        [
            ("input-too-long", None, long_form.as_str(), 10),
            ("unknown-language", Some("xx-unknown"), "swerdamaz", 10),
        ]
        .into_iter()
        .map(|(id, lang_override, form, max)| {
            let err = morph
                .analyse(&AnalyseRequest {
                    language: lang_override.unwrap_or(language),
                    form,
                    max,
                })
                .expect_err(id);
            AnalyseErrorVector {
                id: id.to_string(),
                language: lang_override.map(str::to_string),
                form: form.to_string(),
                max,
                expected_code: err.code().to_string(),
            }
        })
        .collect()
    }

    fn run_compare_and_accept_vector(morph: &Morphology, language: &str) -> CompareAcceptVector {
        let lemma = "swerdą";
        let class = "noun.a.n";
        let gender = Some("Neut");
        let accepted_entry_id = "gem-pro/swerda-1";
        let non_matching_entry_id = "swerdą";
        let accepted_slot = "Case=Gen|Number=Sing";
        let accepted_wurda_forms = vec!["swerdas".to_string(), "swirdis".to_string()];
        let accepted_wiktionary_forms = vec!["swerdas".to_string()];

        let paradigm = morph
            .generate(&GenerateRequest {
                language,
                lemma,
                class,
                gender: parse_gender(gender),
                stems: None,
                overrides: &[],
            })
            .expect("generate base paradigm");

        let mut refs: Vec<ReferenceForm> = paradigm
            .rows
            .iter()
            .map(|row| ReferenceForm {
                slot: row.slot.clone(),
                forms: row.forms.iter().map(|f| f.text.nfd().collect()).collect(),
            })
            .collect();
        refs[0].forms.push("swerdat".to_string());
        refs.iter_mut()
            .find(|r| r.slot.to_string() == accepted_slot)
            .expect("Gen Sing")
            .forms = accepted_wiktionary_forms.clone();
        refs.iter_mut()
            .find(|r| r.slot.to_string() == "Case=Dat|Number=Sing")
            .expect("Dat Sing")
            .forms = vec!["swerde".to_string()];
        refs.iter_mut()
            .find(|r| r.slot.to_string() == "Case=Ins|Number=Plur")
            .expect("Ins Plur")
            .forms
            .clear();

        let mut defective_paradigm = paradigm;
        defective_paradigm.rows[1].forms.clear();
        refs[1].forms = vec!["swerdō".to_string()];

        let diffs = morph.compare(&defective_paradigm, &refs);

        let lang_table = LanguageTable {
            language: language.to_string(),
            classes: morph.classes(language).expect("classes").to_vec(),
            rules: morph.rules(language).expect("rules").to_vec(),
            rule_classes: morph.rule_classes(language).expect("rule_classes").clone(),
            accepted: vec![AcceptedDifference {
                entry_id: accepted_entry_id.to_string(),
                slot: Slot::parse(accepted_slot).expect("accepted slot"),
                wurda_forms: accepted_wurda_forms.clone(),
                wiktionary_forms: accepted_wiktionary_forms.clone(),
                reason: "Conformance vector accepted entry check".to_string(),
                reviewer: "test-suite".to_string(),
                date: "2026-12-18".to_string(),
            }],
            name_rules: Default::default(),
        };
        let payload = TablePackPayload {
            format_version: 1,
            tags: morph.tags().clone(),
            languages: vec![lang_table],
        };
        let bytes = encode_table_pack("vectors-test", &payload).expect("encode test pack");
        let custom_morph = Morphology::from_table_pack(&bytes).expect("load test pack");

        let filtered = custom_morph
            .filter_accepted_differences(language, accepted_entry_id, diffs.clone())
            .expect("filter matching entry_id");
        let unfiltered = custom_morph
            .filter_accepted_differences(language, non_matching_entry_id, diffs.clone())
            .expect("filter bare lemma");

        CompareAcceptVector {
            lemma: lemma.to_string(),
            class: class.to_string(),
            gender: gender.map(str::to_string),
            accepted_entry_id: accepted_entry_id.to_string(),
            non_matching_entry_id: non_matching_entry_id.to_string(),
            accepted_slot: accepted_slot.to_string(),
            accepted_wurda_forms,
            accepted_wiktionary_forms,
            unfiltered_diffs: diffs_to_vectors(&diffs),
            filtered_for_matching_id: diffs_to_vectors(&filtered),
            filtered_for_non_matching_id: diffs_to_vectors(&unfiltered),
        }
    }

    fn run_wiktionary_oracle_vector(morph: &Morphology, language: &str) -> WiktionaryOracleVector {
        let fixture_file = "tests/wiktionary/gem-pro-samples.jsonl";
        let fixture_jsonl = std::fs::read_to_string(fixture_file)
            .unwrap_or_else(|e| panic!("read {fixture_file}: {e}"));
        let report = wurda_morphology::authoring::report::compare_extract_jsonl(
            morph,
            language,
            &fixture_jsonl,
        )
        .expect("run oracle comparison");

        assert!(report.generation_errors.is_empty());
        assert!(report.suffix_only_wiktionary_cells.is_empty());
        assert!(report.uncompared_verb_slots.is_empty());

        let expected_clean_classes: Vec<String> = report
            .by_class
            .iter()
            .filter(|(_, s)| s.diff_entries == 0)
            .map(|(cls, _)| cls.clone())
            .collect();

        let mut expected_diffs: Vec<OracleDiffVector> = report
            .by_class
            .values()
            .flat_map(|s| s.examples.iter())
            .map(|e| OracleDiffVector {
                entry_id: e.entry_id.clone(),
                class_id: e.class_id.clone(),
                slot: e.slot.to_string(),
                kind: e.kind.as_str().to_string(),
                wurda_forms: e.wurda_forms.clone(),
                wiktionary_forms: e.wiktionary_forms.clone(),
            })
            .collect();
        expected_diffs.sort_by(|a, b| {
            (&a.entry_id, &a.class_id, &a.slot).cmp(&(&b.entry_id, &b.class_id, &b.slot))
        });

        WiktionaryOracleVector {
            fixture_file: fixture_file.to_string(),
            expected_total_lines: report.total_lines,
            expected_total_unexplained: report.total_unexplained,
            expected_clean_classes,
            expected_diffs,
        }
    }

    fn build_actual_suite() -> VectorSuite {
        let morph = Morphology::builtin();
        let language = "gem-pro";
        VectorSuite {
            format_version: 1,
            language: language.to_string(),
            generate: run_generate_vectors(morph, language),
            generate_errors: run_generate_error_vectors(morph, language),
            analyse: run_analyse_vectors(morph, language),
            analyse_errors: run_analyse_error_vectors(morph, language),
            compare_and_accept: run_compare_and_accept_vector(morph, language),
            wiktionary_oracle: run_wiktionary_oracle_vector(morph, language),
        }
    }

    /// Regenerates `tests/vectors/morphology.json` deterministically from `Morphology::builtin()`.
    ///
    /// Run manually:
    /// `cargo test --test conformance_vectors --all-features -- --ignored --exact suite::regenerate_morphology_vectors`
    #[test]
    #[ignore]
    fn regenerate_morphology_vectors() {
        let suite = build_actual_suite();
        let mut out = serde_json::to_string_pretty(&suite).expect("serialize vector suite");
        out.push('\n');
        assert!(!out.contains('\u{2014}') && !out.contains('\u{2013}'));
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/vectors/morphology.json");
        std::fs::write(&path, out).expect("write tests/vectors/morphology.json");
    }

    #[test]
    fn conformance_generate_vectors_match_builtin() {
        let stored = load_stored_suite();
        let actual = run_generate_vectors(Morphology::builtin(), &stored.language);
        assert_eq!(actual, stored.generate);

        let actual_errs = run_generate_error_vectors(Morphology::builtin(), &stored.language);
        assert_eq!(actual_errs, stored.generate_errors);
    }

    #[test]
    fn conformance_analyse_vectors_match_builtin() {
        let stored = load_stored_suite();
        let actual = run_analyse_vectors(Morphology::builtin(), &stored.language);
        assert_eq!(actual, stored.analyse);

        let actual_errs = run_analyse_error_vectors(Morphology::builtin(), &stored.language);
        assert_eq!(actual_errs, stored.analyse_errors);
    }

    #[test]
    fn conformance_compare_and_accept_vectors_match() {
        let stored = load_stored_suite();
        let actual = run_compare_and_accept_vector(Morphology::builtin(), &stored.language);
        assert_eq!(actual, stored.compare_and_accept);
    }

    #[test]
    fn conformance_wiktionary_oracle_fixture_has_zero_unexpected_drift() {
        let stored = load_stored_suite();
        let actual = run_wiktionary_oracle_vector(Morphology::builtin(), &stored.language);
        assert_eq!(actual, stored.wiktionary_oracle);
    }

    #[test]
    fn conformance_vectors_json_matches_regenerated_byte_for_byte() {
        let actual = build_actual_suite();
        let mut serialized = serde_json::to_string_pretty(&actual).expect("serialize actual suite");
        serialized.push('\n');
        assert_eq!(serialized, include_str!("vectors/morphology.json"));
    }
}
