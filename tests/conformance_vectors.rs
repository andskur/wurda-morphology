#[cfg(feature = "authoring")]
mod suite {
    use std::collections::BTreeMap;

    use serde::Deserialize;
    use unicode_normalization::UnicodeNormalization;
    use wurda_morphology::tablepack::encode_table_pack;
    use wurda_morphology::{
        AcceptedDifference, AnalyseRequest, Form, Gender, GenerateRequest, Morphology, Origin,
        Override, PrincipalParts, ReferenceForm, Row, Slot, TablePackPayload,
    };

    #[derive(Deserialize)]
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

    #[derive(Deserialize)]
    struct GenerateVector {
        id: String,
        lemma: String,
        class: String,
        gender: Option<String>,
        stems: Option<StemsInput>,
        #[serde(default)]
        overrides: Vec<OverrideInput>,
        expected_slot_count: usize,
        slots: BTreeMap<String, Vec<ExpectedForm>>,
    }

    #[derive(Deserialize)]
    struct StemsInput {
        present: String,
        past_sing: String,
        past_plur: String,
        past_participle: String,
    }

    #[derive(Deserialize)]
    #[serde(tag = "kind")]
    enum OverrideInput {
        Add { slot: String, form: String },
        Full { rows: Vec<OverrideRowInput> },
    }

    #[derive(Deserialize)]
    struct OverrideRowInput {
        slot: String,
        forms: Vec<String>,
    }

    #[derive(Deserialize)]
    struct ExpectedForm {
        text: String,
        origin: String,
        rules: Vec<String>,
    }

    #[derive(Deserialize)]
    struct GenerateErrorVector {
        id: String,
        language: Option<String>,
        lemma: String,
        class: String,
        gender: Option<String>,
        expected_code: String,
    }

    #[derive(Deserialize)]
    struct AnalyseVector {
        id: String,
        form: String,
        max: u8,
        max_results: Option<usize>,
        expected_len: Option<usize>,
        #[serde(default)]
        expected_prefix: Vec<AnalyseMatch>,
        #[serde(default)]
        contains: Vec<AnalyseMatch>,
        #[serde(default)]
        absent_candidates: Vec<AbsentCandidate>,
    }

    #[derive(Deserialize)]
    struct AbsentCandidate {
        lemma: String,
        class: String,
    }

    #[derive(Deserialize)]
    struct AnalyseMatch {
        lemma: String,
        class: String,
        slot: String,
        score: Option<u32>,
        undone_rules: Vec<String>,
    }

    #[derive(Deserialize)]
    struct AnalyseErrorVector {
        id: String,
        language: Option<String>,
        form: String,
        max: u8,
        expected_code: String,
    }

    #[derive(Deserialize)]
    struct CompareAcceptVector {
        lemma: String,
        class: String,
        gender: Option<String>,
        accepted_entry_id: String,
        non_matching_entry_id: String,
        accepted_slot: String,
        accepted_wurda_forms: Vec<String>,
        accepted_wiktionary_forms: Vec<String>,
        expected_unfiltered_diffs: Vec<ExpectedDiff>,
    }

    #[derive(Deserialize)]
    struct ExpectedDiff {
        slot: String,
        kind: String,
    }

    #[derive(Deserialize)]
    struct WiktionaryOracleVector {
        fixture_file: String,
        expected_total_lines: usize,
        expected_total_unexplained: usize,
        expected_clean_classes: Vec<String>,
        expected_diffs: Vec<ExpectedOracleDiff>,
    }

    #[derive(Deserialize)]
    struct ExpectedOracleDiff {
        entry_id: String,
        class_id: String,
        slot: String,
        kind: String,
    }

    fn load_suite() -> VectorSuite {
        let raw = include_str!("vectors/morphology.json");
        let suite: VectorSuite = serde_json::from_str(raw).expect("parse morphology vectors");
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

    fn parse_origin(raw: &str) -> Origin {
        match raw {
            "Generated" => Origin::Generated,
            "Override" => Origin::Override,
            other => panic!("unexpected origin {other}"),
        }
    }

    #[test]
    fn conformance_generate_vectors_match_builtin() {
        let suite = load_suite();
        let morph = Morphology::builtin();

        for vec in &suite.generate {
            let stems = vec.stems.as_ref().map(|s| PrincipalParts {
                present: s.present.clone(),
                past_sing: s.past_sing.clone(),
                past_plur: s.past_plur.clone(),
                past_participle: s.past_participle.clone(),
            });
            let overrides: Vec<Override> = vec
                .overrides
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
                                        origin: Origin::Override,
                                        rules: Vec::new(),
                                    })
                                    .collect(),
                            })
                            .collect(),
                    },
                })
                .collect();

            let paradigm = morph
                .generate(&GenerateRequest {
                    language: &suite.language,
                    lemma: &vec.lemma,
                    class: &vec.class,
                    gender: parse_gender(vec.gender.as_deref()),
                    stems: stems.as_ref(),
                    overrides: &overrides,
                })
                .unwrap_or_else(|e| panic!("vector {} generate failed: {e}", vec.id));

            assert_eq!(
                paradigm.rows.len(),
                vec.expected_slot_count,
                "slot count mismatch for {}",
                vec.id
            );

            for (slot_str, expected_forms) in &vec.slots {
                let row = paradigm
                    .rows
                    .iter()
                    .find(|r| r.slot.to_string() == *slot_str)
                    .unwrap_or_else(|| panic!("missing slot {slot_str} in {}", vec.id));
                let actual: Vec<(&str, Origin, Vec<&str>)> = row
                    .forms
                    .iter()
                    .map(|f| {
                        (
                            f.text.as_str(),
                            f.origin,
                            f.rules.iter().map(String::as_str).collect(),
                        )
                    })
                    .collect();
                let expected: Vec<(&str, Origin, Vec<&str>)> = expected_forms
                    .iter()
                    .map(|f| {
                        (
                            f.text.as_str(),
                            parse_origin(&f.origin),
                            f.rules.iter().map(String::as_str).collect(),
                        )
                    })
                    .collect();
                assert_eq!(actual, expected, "vector {} slot {slot_str}", vec.id);
            }
        }

        for err_vec in &suite.generate_errors {
            let lang = err_vec.language.as_deref().unwrap_or(&suite.language);
            let err = morph
                .generate(&GenerateRequest {
                    language: lang,
                    lemma: &err_vec.lemma,
                    class: &err_vec.class,
                    gender: parse_gender(err_vec.gender.as_deref()),
                    stems: None,
                    overrides: &[],
                })
                .expect_err(&err_vec.id);
            assert_eq!(err.code(), err_vec.expected_code, "error {}", err_vec.id);
        }
    }

    #[test]
    fn conformance_analyse_vectors_match_builtin() {
        let suite = load_suite();
        let morph = Morphology::builtin();

        for vec in &suite.analyse {
            let results = morph
                .analyse(&AnalyseRequest {
                    language: &suite.language,
                    form: &vec.form,
                    max: vec.max,
                })
                .unwrap_or_else(|e| panic!("analyse {} failed: {e}", vec.id));

            if let Some(cap) = vec.max_results {
                assert!(results.len() <= cap, "analyse {} exceeded cap", vec.id);
            }
            if let Some(len) = vec.expected_len {
                assert_eq!(results.len(), len, "analyse {} exact length", vec.id);
            }
            for (idx, exp) in vec.expected_prefix.iter().enumerate() {
                let got = results
                    .get(idx)
                    .unwrap_or_else(|| panic!("analyse {} missing prefix[{idx}]", vec.id));
                assert_eq!(got.lemma, exp.lemma, "{} prefix[{idx}] lemma", vec.id);
                assert_eq!(got.class, exp.class, "{} prefix[{idx}] class", vec.id);
                assert_eq!(
                    got.slot.to_string(),
                    exp.slot,
                    "{} prefix[{idx}] slot",
                    vec.id
                );
                if let Some(score) = exp.score {
                    assert_eq!(got.score, score, "{} prefix[{idx}] score", vec.id);
                }
                assert_eq!(
                    got.undone_rules, exp.undone_rules,
                    "{} prefix[{idx}] undone_rules",
                    vec.id
                );
            }
            for exp in &vec.contains {
                let hit = results.iter().find(|a| {
                    a.lemma == exp.lemma
                        && a.class == exp.class
                        && a.slot.to_string() == exp.slot
                        && a.undone_rules == exp.undone_rules
                        && exp.score.is_none_or(|s| a.score == s)
                });
                assert!(
                    hit.is_some(),
                    "analyse {} missing expected candidate ({}, {}, {}) in {:?}",
                    vec.id,
                    exp.lemma,
                    exp.class,
                    exp.slot,
                    results
                );
            }
            for absent in &vec.absent_candidates {
                assert!(
                    !results
                        .iter()
                        .any(|a| a.lemma == absent.lemma && a.class == absent.class),
                    "analyse {} unexpectedly returned ({}, {}): {:?}",
                    vec.id,
                    absent.lemma,
                    absent.class,
                    results
                );
            }
        }

        for err_vec in &suite.analyse_errors {
            let lang = err_vec.language.as_deref().unwrap_or(&suite.language);
            let err = morph
                .analyse(&AnalyseRequest {
                    language: lang,
                    form: &err_vec.form,
                    max: err_vec.max,
                })
                .expect_err(&err_vec.id);
            assert_eq!(err.code(), err_vec.expected_code, "error {}", err_vec.id);
        }
    }

    #[test]
    fn conformance_compare_and_accept_vectors_match() {
        let suite = load_suite();
        let vec = &suite.compare_and_accept;
        let morph = Morphology::builtin();

        let paradigm = morph
            .generate(&GenerateRequest {
                language: &suite.language,
                lemma: &vec.lemma,
                class: &vec.class,
                gender: parse_gender(vec.gender.as_deref()),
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
            .find(|r| r.slot.to_string() == "Case=Gen|Number=Sing")
            .expect("Gen Sing")
            .forms = vec!["swerdas".to_string()];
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
        let got_summary: Vec<(String, &str)> = diffs
            .iter()
            .map(|d| (d.slot.to_string(), d.kind.as_str()))
            .collect();
        let exp_summary: Vec<(String, &str)> = vec
            .expected_unfiltered_diffs
            .iter()
            .map(|d| (d.slot.clone(), d.kind.as_str()))
            .collect();
        assert_eq!(got_summary, exp_summary);

        // Build a synthetic pack with an AcceptedDifference keyed by `<lang>/<slug>-<n>`.
        let lang_table = wurda_morphology::LanguageTable {
            language: suite.language.clone(),
            classes: morph.classes(&suite.language).expect("classes").to_vec(),
            rules: morph.rules(&suite.language).expect("rules").to_vec(),
            rule_classes: morph
                .rule_classes(&suite.language)
                .expect("rule_classes")
                .clone(),
            accepted: vec![AcceptedDifference {
                entry_id: vec.accepted_entry_id.clone(),
                slot: Slot::parse(&vec.accepted_slot).expect("accepted slot"),
                wurda_forms: vec.accepted_wurda_forms.clone(),
                wiktionary_forms: vec.accepted_wiktionary_forms.clone(),
                reason: "Conformance vector accepted entry check".to_string(),
                reviewer: "test-suite".to_string(),
                date: "2026-12-18".to_string(),
            }],
        };
        let payload = TablePackPayload {
            format_version: 1,
            tags: morph.tags().clone(),
            languages: vec![lang_table],
        };
        let bytes = encode_table_pack("vectors-test", &payload).expect("encode test pack");
        let custom_morph = Morphology::from_table_pack(&bytes).expect("load test pack");

        let filtered = custom_morph
            .filter_accepted_differences(&suite.language, &vec.accepted_entry_id, diffs.clone())
            .expect("filter matching entry_id");
        assert_eq!(filtered.len(), 4);
        assert!(
            !filtered
                .iter()
                .any(|d| d.slot.to_string() == vec.accepted_slot),
            "accepted slot must be filtered when entry_id matches"
        );

        let unfiltered = custom_morph
            .filter_accepted_differences(&suite.language, &vec.non_matching_entry_id, diffs)
            .expect("filter bare lemma");
        assert_eq!(unfiltered.len(), 5);
    }

    #[test]
    fn conformance_wiktionary_oracle_fixture_has_zero_unexpected_drift() {
        let suite = load_suite();
        let oracle = &suite.wiktionary_oracle;
        let morph = Morphology::builtin();
        let fixture_jsonl = std::fs::read_to_string(&oracle.fixture_file)
            .unwrap_or_else(|e| panic!("read {}: {e}", oracle.fixture_file));
        let report = wurda_morphology::authoring::report::compare_extract_jsonl(
            morph,
            &suite.language,
            &fixture_jsonl,
        )
        .expect("run oracle comparison");

        assert_eq!(report.total_lines, oracle.expected_total_lines);
        assert_eq!(report.total_unexplained, oracle.expected_total_unexplained);
        assert!(report.generation_errors.is_empty());
        assert!(report.suffix_only_wiktionary_cells.is_empty());
        assert!(report.uncompared_verb_slots.is_empty());

        for clean_cls in &oracle.expected_clean_classes {
            assert_eq!(
                report.by_class[clean_cls].diff_entries, 0,
                "expected clean class {clean_cls}"
            );
        }

        let mut actual_diffs: Vec<(String, String, String, &str)> = report
            .by_class
            .values()
            .flat_map(|s| s.examples.iter())
            .map(|e| {
                (
                    e.entry_id.clone(),
                    e.class_id.clone(),
                    e.slot.to_string(),
                    e.kind.as_str(),
                )
            })
            .collect();
        actual_diffs.sort();

        let mut expected_diffs: Vec<(String, String, String, &str)> = oracle
            .expected_diffs
            .iter()
            .map(|e| {
                (
                    e.entry_id.clone(),
                    e.class_id.clone(),
                    e.slot.clone(),
                    e.kind.as_str(),
                )
            })
            .collect();
        expected_diffs.sort();

        assert_eq!(actual_diffs, expected_diffs);
    }
}
