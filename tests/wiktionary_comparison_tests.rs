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

    // filter_accepted_differences matches `<lang>/<slug>-<n>` entry IDs cleanly.
    let remaining = morph
        .filter_accepted_differences("gem-pro", "gem-pro/swerda-1", diffs)
        .expect("filter accepted");
    assert_eq!(remaining.len(), 5);
}

#[cfg(feature = "authoring")]
#[test]
fn report_parser_handles_lexicon_conventions_verbatim_placeholders_and_multi_table_tense() {
    let morph = Morphology::builtin();
    // Single synthetic test fixture exercising:
    // 1. Sibling suffix expansion (`sēlijas` + `-īs` -> `sēlīs`, `hardų` + `-jatō` -> `hardjatō`)
    // 2. Placeholder tokens (`-`, U+2014, U+2013, `?`) dropped cleanly
    // 3. Verb tense block state machine resetting on `table-tags` across multi-table entries
    let synthetic = concat!(
        r#"{"word":"sturnāną","pos":"verb","inflection_templates":[{"name":"gem-conj-wk3","args":{"1":"sturn"}}],"forms":["#,
        r#"{"form":"no-table-tags","tags":["table-tags"]},"#,
        r#"{"form":"sturnō","tags":["active","first-person","indicative","singular"]},"#,
        r#"{"form":"sturnai","tags":["active","imperative","second-person","singular"]},"#,
        r#"{"form":"-","tags":["first-person","indicative","passive","singular"]},"#,
        r#"{"form":"\u2014","tags":["first-person","indicative","passive","plural"]},"#,
        r#"{"form":"\u2013","tags":["second-person","indicative","passive","plural"]},"#,
        r#"{"form":"?","tags":["active","first-person","subjunctive","singular"]},"#,
        r#"{"form":"sturnaidē","tags":["active","first-person","indicative","singular"]},"#,
        r#"{"form":"no-table-tags","tags":["table-tags"]},"#,
        r#"{"form":"sturrō","tags":["active","first-person","indicative","singular"]}"#,
        r#"]}"#,
        "\n",
        r#"{"word":"sēliz","pos":"adj","inflection_templates":[{"name":"gem-decl-adj","args":{}}],"forms":["#,
        r#"{"form":"i-stem","tags":["class"]},"#,
        r#"{"form":"sēlijas","tags":["genitive","masculine","singular","strong"]},"#,
        r#"{"form":"-īs","tags":["genitive","masculine","singular","strong"]}"#,
        r#"]}"#
    );
    let rep =
        wurda_morphology::authoring::report::compare_extract_jsonl(morph, "gem-pro", synthetic)
            .expect("synthetic report");
    assert!(rep.suffix_only_wiktionary_cells.is_empty());
    let sum = &rep.by_class["verb.wk.3"];
    assert_eq!(sum.total_entries, 1);
    assert!(rep.uncompared_verb_slots.is_empty());
    // Both `sturnō` and second-table `sturrō` must land in Tense=Pres (not Tense=Past!).
    let pres_1s = sum
        .examples
        .iter()
        .find(|e| {
            e.slot.to_string() == "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act"
        })
        .expect("1s Pres Ind Act diff for sturnō vs sturnō/sturrō");
    assert_eq!(pres_1s.entry_id, "gem-pro/sturnana-1");
    assert_eq!(
        pres_1s.wiktionary_forms,
        vec!["sturnō".to_string(), "sturrō".to_string()]
    );
    // Sibling suffix expansion: `sēlijas` + `-īs` -> `sēlīs` matches Wurda's generated Gen Masc Sing.
    assert!(
        !rep.by_class["adj.i"]
            .examples
            .iter()
            .any(|e| { e.slot.to_string() == "Case=Gen|Gender=Masc|Number=Sing|Strength=Strong" })
    );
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
    assert!(report.suffix_only_wiktionary_cells.is_empty());
    assert!(report.uncompared_verb_slots.is_empty());

    let i_masc = &report.by_class["noun.i.m"];
    assert_eq!(i_masc.matched_entries, 1); // gastiz clean
    assert_eq!(i_masc.diff_entries, 1); // winiz
    assert_eq!(i_masc.examples.len(), 1);
    assert_eq!(i_masc.examples[0].entry_id, "gem-pro/winiz-1");
    assert_eq!(i_masc.examples[0].lemma, "winiz");
    assert_eq!(i_masc.examples[0].slot.to_string(), "Case=Gen|Number=Plur");
    assert_eq!(i_masc.examples[0].kind, DifferenceKind::DifferentForm);

    let a_masc = &report.by_class["noun.a.m"];
    assert_eq!(a_masc.matched_entries, 1); // beudaz clean
    assert_eq!(a_masc.diff_entries, 1); // ehwaz
    assert_eq!(a_masc.examples.len(), 1);
    assert_eq!(a_masc.examples[0].entry_id, "gem-pro/ehwaz-1");
    assert_eq!(a_masc.examples[0].lemma, "ehwaz");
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

    // Ensure full-report helper builds deterministic non-empty Markdown with kind details & no em/en dashes.
    let md = report.to_markdown();
    assert!(md.contains("# Wiktionary Comparison Report"));
    assert!(md.contains("## Unexplained Differences by Category"));
    assert!(md.contains("## Class Details and Examples"));
    assert!(md.contains("### `noun.i.m`"));
    assert!(!md.contains('\u{2014}') && !md.contains('\u{2013}'));
}

/// Full pinned extract audit (`gem-pro-2026-10-01.jsonl`, 5,764 entries).
///
/// Every CI build (`andskur/wurda-ci/.github/workflows/rust-ci.yml@main` running
/// `cargo test --workspace --all-features`) runs `wiktionary_committed_samples_verify_oracle_and_report`
/// against the committed 49-entry fixture `tests/wiktionary/gem-pro-samples.jsonl`.
/// Running this full-extract comparison in CI on every data release waits on uploading
/// `gem-pro-2026-10-01.jsonl.zst` in `SF-378` (tracked on `SF-426`).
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

    assert_eq!(report.total_lines, 5_764);
    let total_entries: usize = report.by_class.values().map(|s| s.total_entries).sum();
    let clean_entries: usize = report.by_class.values().map(|s| s.matched_entries).sum();
    let diff_entries: usize = report.by_class.values().map(|s| s.diff_entries).sum();
    let gen_errors: usize = report.generation_errors.values().map(Vec::len).sum();
    let skipped: usize = report.skipped_by_reason.values().sum();
    assert_eq!(total_entries, 5_007);
    assert_eq!(clean_entries, 4_121);
    assert_eq!(diff_entries, 886);
    assert_eq!(gen_errors, 6);
    assert_eq!(skipped, 751);
    assert_eq!(total_entries + gen_errors + skipped, report.total_lines);
    assert_eq!(report.total_accepted, 0);
    assert_eq!(report.total_unexplained, 4_578);
    assert!(report.suffix_only_wiktionary_cells.is_empty());
    assert!(report.uncompared_verb_slots.is_empty());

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

    assert_eq!(
        report.to_markdown(),
        include_str!("../docs/comparison-report.md")
    );
}
