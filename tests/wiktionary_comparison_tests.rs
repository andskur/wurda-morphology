use wurda_morphology::{DifferenceKind, GenerateRequest, Morphology, ReferenceForm};

#[test]
fn compare_classifies_all_five_difference_kinds_and_accepted_filters() {
    let morph = Morphology::builtin();
    let paradigm = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma: "swerdą",
            class: "noun.a.n",
            gender: Some(wurda_morphology::Gender::Neut),
            stems: None,
            overrides: &[],
        })
        .expect("generate swerdą");

    // Identical reference forms with NFD decomposed characters must produce 0 differences.
    let nfd_matching_refs: Vec<ReferenceForm> = paradigm
        .rows
        .iter()
        .map(|row| ReferenceForm {
            slot: row.slot.clone(),
            forms: row
                .forms
                .iter()
                .map(|f| {
                    use unicode_normalization::UnicodeNormalization;
                    f.text.nfd().collect()
                })
                .collect(),
        })
        .collect();
    assert!(morph.compare(&paradigm, &nfd_matching_refs).is_empty());

    // Build synthetic reference forms exercising all 5 DifferenceKind variants:
    let mut mixed_refs = nfd_matching_refs;
    // 1. MissingInWurda: Wiktionary has extra variant alongside Wurda's form.
    mixed_refs[0].forms.push("swerdat".to_string());
    // 2. ExtraInWurda: Wurda has ["swerdaz"? no, swerdas, swirdis] and Wiktionary lacks "swirdis".
    let gen_sing = mixed_refs
        .iter_mut()
        .find(|r| r.slot.to_string() == "Case=Gen|Number=Sing")
        .expect("Gen Sing");
    gen_sing.forms = vec!["swerdas".to_string()];
    // 3. DifferentForm: disjoint/different surface form.
    let dat_sing = mixed_refs
        .iter_mut()
        .find(|r| r.slot.to_string() == "Case=Dat|Number=Sing")
        .expect("Dat Sing");
    dat_sing.forms = vec!["swerde".to_string()];
    // 4. WiktionaryDefective: Wiktionary marks slot defective ([]), while Wurda generates form(s).
    let ins_plur = mixed_refs
        .iter_mut()
        .find(|r| r.slot.to_string() == "Case=Ins|Number=Plur")
        .expect("Ins Plur");
    ins_plur.forms.clear();
    // 5. WurdaDefective: generate a defective slot paradigm and give Wiktionary a form.
    let mut defective_paradigm = paradigm.clone();
    defective_paradigm.rows[1].forms.clear();
    mixed_refs[1].forms = vec!["swerdō".to_string()];

    let diffs = morph.compare(&defective_paradigm, &mixed_refs);
    let kinds: Vec<(&str, DifferenceKind)> = diffs
        .iter()
        .map(|d| (d.slot.to_string().leak() as &str, d.kind))
        .collect();
    assert_eq!(
        kinds,
        vec![
            ("Case=Nom|Number=Sing", DifferenceKind::MissingInWurda),
            ("Case=Nom|Number=Plur", DifferenceKind::WurdaDefective),
            ("Case=Gen|Number=Sing", DifferenceKind::ExtraInWurda),
            ("Case=Dat|Number=Sing", DifferenceKind::DifferentForm),
            ("Case=Ins|Number=Plur", DifferenceKind::WiktionaryDefective),
        ]
    );

    // filter_accepted_differences works cleanly (accepted.toml is currently empty until SF-426 sign-off).
    let remaining = morph
        .filter_accepted_differences("gem-pro", "swerdą", diffs)
        .expect("filter accepted");
    assert_eq!(remaining.len(), 5);
}

#[cfg(feature = "authoring")]
#[test]
fn wiktionary_committed_samples_verify_oracle_and_report() {
    let sample_jsonl = include_str!("wiktionary/gem-pro-samples.jsonl");
    let morph = Morphology::builtin();
    let report =
        wurda_morphology::authoring::report::compare_extract_jsonl(morph, "gem-pro", sample_jsonl)
            .expect("compare sample fixture");

    assert_eq!(report.total_lines, 49);
    assert!(report.generation_errors.is_empty());

    // 47 clean representative entries across noun, adj, and verb classes have 0 diffs;
    // winiz (light i-stem Gen Plur -jǫ̂ vs -ijǫ̂) and ehwaz (ehwis vs ihwis) each produce
    // exactly 1 documented DifferentForm slot difference.
    assert_eq!(report.total_unexplained, 2);

    let i_masc = &report.by_class["noun.i.m"];
    assert_eq!(i_masc.matched_entries, 1); // gastiz clean
    assert_eq!(i_masc.diff_entries, 1); // winiz
    assert_eq!(i_masc.examples.len(), 1);
    assert_eq!(i_masc.examples[0].entry_id, "winiz");
    assert_eq!(i_masc.examples[0].slot.to_string(), "Case=Gen|Number=Plur");
    assert_eq!(i_masc.examples[0].kind, DifferenceKind::DifferentForm);

    let a_masc = &report.by_class["noun.a.m"];
    assert_eq!(a_masc.matched_entries, 1); // beudaz clean
    assert_eq!(a_masc.diff_entries, 1); // ehwaz
    assert_eq!(a_masc.examples.len(), 1);
    assert_eq!(a_masc.examples[0].entry_id, "ehwaz");
    assert_eq!(a_masc.examples[0].slot.to_string(), "Case=Gen|Number=Sing");
    assert_eq!(a_masc.examples[0].kind, DifferenceKind::DifferentForm);

    // Representative classes must be 100% clean in the fixture.
    for clean_cls in [
        "noun.a.n",
        "noun.ja.m",
        "noun.ja.n",
        "noun.o.f",
        "noun.i-jo.f",
        "noun.i.f",
        "noun.u.m",
        "noun.u.f",
        "noun.an.m",
        "noun.an.n",
        "noun.on.f",
        "noun.in.f",
        "noun.r",
        "noun.z.n",
        "noun.root",
        "noun.root.s",
        "adj.i",
        "adj.u",
        "adj.n",
        "adj.in",
        "verb.st.1",
        "verb.st.2",
        "verb.st.3",
        "verb.st.4",
        "verb.st.5",
        "verb.st.6",
        "verb.st.7",
        "verb.st-j.5",
        "verb.st-j.6",
        "verb.st-j.7",
        "verb.pp",
        "verb.wk.1",
        "verb.wk.2",
        "verb.wk.3",
        "verb.wk.3-j",
        "verb.wk.4",
    ] {
        let sum = &report.by_class[clean_cls];
        assert_eq!(
            sum.diff_entries, 0,
            "expected clean class {clean_cls}, got {:?}",
            sum.examples
        );
    }

    // Verify full round-trip on every clean strong/pp verb (confirming Tense=Pres/Past split).
    let st_pp_clean: usize = [
        "verb.st.1",
        "verb.st.2",
        "verb.st.3",
        "verb.st.4",
        "verb.st.5",
        "verb.st.6",
        "verb.st.7",
        "verb.st-j.5",
        "verb.st-j.6",
        "verb.st-j.7",
        "verb.pp",
    ]
    .iter()
    .map(|id| report.by_class[*id].matched_entries)
    .sum();
    assert_eq!(st_pp_clean, 12);

    // Ensure full-report helper builds deterministic non-empty Markdown with no em/en dashes.
    let md = report.to_markdown();
    assert!(md.contains("# Wiktionary Comparison Report"));
    assert!(md.contains("## Remaining Differences by Category"));
    assert!(!md.contains('\u{2014}') && !md.contains('\u{2013}'));
}

#[cfg(feature = "authoring")]
#[test]
#[ignore]
fn wiktionary_full_extract_comparison_audit() {
    let Ok(path) = std::env::var("WURDA_EXTRACT_PATH") else {
        panic!("set WURDA_EXTRACT_PATH to run full Wiktionary extract comparison");
    };
    let jsonl = std::fs::read_to_string(path).expect("read extract JSONL");
    let morph = Morphology::builtin();
    let report =
        wurda_morphology::authoring::report::compare_extract_jsonl(morph, "gem-pro", &jsonl)
            .expect("run full extract comparison");

    eprintln!("{}", report.to_markdown());

    // Classes verified 100% clean across all entries in the pinned 2026-10-01 extract:
    for zero_diff_cls in [
        "adj.n",
        "noun.in.f",
        "noun.r",
        "noun.u.f",
        "verb.pp",
        "verb.st-j.5",
        "verb.st-j.6",
        "verb.st-j.7",
        "verb.wk.3-j",
        "verb.wk.4",
    ] {
        assert_eq!(
            report.by_class[zero_diff_cls].diff_entries, 0,
            "expected 0 diffs on {zero_diff_cls}, got {:?}",
            report.by_class[zero_diff_cls].examples
        );
    }

    // Explicit regression ceiling across all 4,300+ compared entries (4,410 remaining
    // SF-426 / SF-436 differences; 0 unexplained categories).
    assert!(
        report.total_unexplained <= 4_450,
        "unexplained differences exceeded ceiling: {}",
        report.total_unexplained
    );
}
