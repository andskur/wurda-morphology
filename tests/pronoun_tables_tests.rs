use std::collections::BTreeMap;

use wurda_morphology::tablepack::encode_table_pack;
use wurda_morphology::{
    Form, GenerateRequest, LanguageTable, Morphology, Origin, Override, Paradigm, PartOfSpeech,
    Row, Slot, StemRule, TablePackPayload,
};

const PRONOUN_FIXTURE: &str = include_str!("fixtures/gem-pro-pronoun-paradigms.tsv");

struct FixtureRow<'a> {
    verification: &'a str,
    source: &'a str,
    slot: &'a str,
    forms: Vec<&'a str>,
    note: &'a str,
}

fn load_fixture() -> BTreeMap<&'static str, Vec<FixtureRow<'static>>> {
    let mut map: BTreeMap<&'static str, Vec<FixtureRow<'static>>> = BTreeMap::new();
    for (idx, line) in PRONOUN_FIXTURE.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        assert_eq!(
            cols.len(),
            6,
            "fixture line {} must have 6 tab-separated columns: {line}",
            idx + 1
        );
        let forms = if cols[4] == "-" {
            Vec::new()
        } else {
            cols[4].split(',').collect()
        };
        map.entry(cols[0]).or_default().push(FixtureRow {
            verification: cols[1],
            source: cols[2],
            slot: cols[3],
            forms,
            note: cols[5],
        });
    }
    map
}

/// Builds `Override::Full` from the committed provenance-attributed fixture and verifies:
/// 1. Every slot exists in `slot_order.PRON` in canonical monotonic order.
/// 2. `Override::Full` and generated `Paradigm` roundtrip cleanly through `postcard`.
/// 3. `Morphology::generate` output matches the committed provenance fixture row-for-row.
fn assert_override_matches_fixture<'a>(
    morph: &Morphology,
    fixture: &'a BTreeMap<&'static str, Vec<FixtureRow<'static>>>,
    lemma: &str,
    expected_verification: &str,
    expected_slot_count: usize,
) -> &'a [FixtureRow<'static>] {
    let expected_rows = fixture
        .get(lemma)
        .unwrap_or_else(|| panic!("missing fixture lemma {lemma}"));
    assert_eq!(
        expected_rows.len(),
        expected_slot_count,
        "unexpected slot count for {lemma}"
    );

    let valid_order: Vec<String> = morph
        .tags()
        .slot_order
        .get(&PartOfSpeech::Pron)
        .expect("PRON slot_order")
        .iter()
        .map(ToString::to_string)
        .collect();

    let mut last_idx: Option<usize> = None;
    let rows = expected_rows
        .iter()
        .map(|frow| {
            assert_eq!(
                frow.verification, expected_verification,
                "verification mismatch for {lemma} at {}",
                frow.slot
            );
            assert!(
                !frow.source.is_empty(),
                "missing provenance for {lemma} at {}",
                frow.slot
            );

            let idx = valid_order
                .iter()
                .position(|s| s == frow.slot)
                .unwrap_or_else(|| panic!("slot '{}' missing from slot_order.PRON", frow.slot));
            if let Some(prev) = last_idx {
                assert!(
                    idx > prev,
                    "slot '{}' ({idx}) must appear after previous slot ({prev})",
                    frow.slot
                );
            }
            last_idx = Some(idx);

            let slot = Slot::parse(frow.slot)
                .unwrap_or_else(|e| panic!("invalid slot '{}': {e}", frow.slot));
            let forms = frow
                .forms
                .iter()
                .map(|text| Form {
                    text: (*text).to_string(),
                    runic_text: None,
                    origin: Origin::Override,
                    rules: Vec::new(),
                })
                .collect();
            Row { slot, forms }
        })
        .collect();

    let ov = Override::Full { rows };
    let encoded = postcard::to_allocvec(&ov).expect("serialize Override::Full");
    let decoded: Override = postcard::from_bytes(&encoded).expect("deserialize Override::Full");
    assert_eq!(decoded, ov, "roundtrip mismatch for {lemma}");

    let paradigm = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma,
            class: "pron.full",
            gender: None,
            stems: None,
            overrides: &[decoded],
        })
        .expect("generate pron.full paradigm");
    let p_bytes = postcard::to_allocvec(&paradigm).expect("serialize Paradigm");
    let p_decoded: Paradigm = postcard::from_bytes(&p_bytes).expect("deserialize Paradigm");
    assert_eq!(
        p_decoded, paradigm,
        "Paradigm roundtrip mismatch for {lemma}"
    );

    assert_eq!(p_decoded.lemma, lemma);
    assert_eq!(p_decoded.class, "pron.full");
    assert_eq!(p_decoded.table_version, morph.table_pack_version());
    assert_eq!(p_decoded.rows.len(), expected_rows.len());

    for (row, expected) in p_decoded.rows.iter().zip(expected_rows.iter()) {
        assert_eq!(
            row.slot.to_string(),
            expected.slot,
            "slot mismatch for {lemma}"
        );
        assert!(
            row.forms.iter().all(|f| f.origin == Origin::Override),
            "expected Origin::Override for {lemma} at {}",
            expected.slot
        );
        let actual_texts: Vec<&str> = row.forms.iter().map(|f| f.text.as_str()).collect();
        assert_eq!(
            actual_texts, expected.forms,
            "forms mismatch for {lemma} at {}",
            expected.slot
        );
    }

    expected_rows.as_slice()
}

#[test]
fn pron_full_and_fifty_slot_order_load_from_builtin_and_runtime_pack() {
    let morph = Morphology::builtin();
    assert_eq!(morph.table_pack_version(), "2026.12.11");

    let pron_full = morph.class("gem-pro", "pron.full").expect("pron.full");
    assert_eq!(pron_full.pos, PartOfSpeech::Pron);
    assert_eq!(pron_full.gender, None);
    assert_eq!(pron_full.lemma_ending, None);
    assert_eq!(pron_full.stem, StemRule::FullOverride);

    let pron_slots: Vec<String> = morph
        .tags()
        .slot_order
        .get(&PartOfSpeech::Pron)
        .expect("PRON slot_order")
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(pron_slots.len(), 50);

    // 15 Case|Number slots for ungendered personal pronouns (Sing, Dual, Plur)
    assert_eq!(pron_slots[0], "Case=Nom|Number=Sing");
    assert_eq!(pron_slots[14], "Case=Ins|Number=Plur");
    // 5 transnumeral Case slots for reflexive *se-
    assert_eq!(
        &pron_slots[15..20],
        &["Case=Nom", "Case=Acc", "Case=Gen", "Case=Dat", "Case=Ins"]
    );
    // 30 Case|Gender|Number slots for gendered pronouns and irregular determiners
    assert_eq!(pron_slots[20], "Case=Nom|Gender=Masc|Number=Sing");
    assert_eq!(pron_slots[49], "Case=Ins|Gender=Neut|Number=Plur");

    assert!(
        morph.accepted("gem-pro").expect("accepted").is_empty(),
        "accepted.toml must remain empty until human sign-off"
    );

    let payload = TablePackPayload {
        format_version: 1,
        tags: morph.tags().clone(),
        languages: vec![LanguageTable {
            language: "gem-pro".to_string(),
            classes: morph.classes("gem-pro").expect("classes").to_vec(),
            rule_classes: morph.rule_classes("gem-pro").expect("rule_classes").clone(),
            rules: morph.rules("gem-pro").expect("rules").to_vec(),
            accepted: morph.accepted("gem-pro").expect("accepted").to_vec(),
            name_rules: Default::default(),
        }],
    };
    let bytes = encode_table_pack("2026.12.6", &payload).expect("encode");
    let runtime = Morphology::from_table_pack(&bytes).expect("decode");
    let runtime_pron = runtime
        .class("gem-pro", "pron.full")
        .expect("runtime pron.full");
    assert_eq!(runtime_pron.stem, StemRule::FullOverride);
    assert_eq!(
        runtime
            .tags()
            .slot_order
            .get(&PartOfSpeech::Pron)
            .expect("runtime PRON slot_order")
            .len(),
        50
    );
}

#[test]
fn personal_and_reflexive_pronouns_match_wiktionary() {
    let morph = Morphology::builtin();
    let fixture = load_fixture();

    // Source: wiktionary:Reconstruction:Proto-Germanic/ek ({{gem-pro-personal pronouns}}),
    // cross-checked with PronounInflectionData.swift:18-40.
    // Template omits genitive and merges Dat/Ins; Wiktionary adds unstressed *ik, *mik, *wit, *wiz.
    let ek_rows = assert_override_matches_fixture(morph, &fixture, "ek", "wiktionary", 15);
    assert!(
        ek_rows[2].forms.is_empty(),
        "personal Gen Sing is defective"
    );
    assert_eq!(ek_rows[0].forms, vec!["ek", "ik"]);

    // Source: wiktionary:Reconstruction:Proto-Germanic/þū ({{gem-pro-personal pronouns}}),
    // cross-checked with PronounInflectionData.swift:18-40.
    // Template omits genitive and merges Dat/Ins; Wiktionary adds *þik, *jit, *jīz.
    let thu_rows = assert_override_matches_fixture(morph, &fixture, "þū", "wiktionary", 15);
    assert_eq!(thu_rows[5].forms, vec!["jut", "jit"]);
    assert_eq!(thu_rows[10].forms, vec!["jūz", "jīz"]);

    // Source: wiktionary:Reconstruction:Proto-Germanic/se- (transnumeral {{gem-pro-personal pronouns}}),
    // differing from PronounInflectionData.swift:20-38 (which repeats se/sek/siz across numbers).
    // Reflexive has no nominative (Wiktionary shows the stem (*se-) in parentheses), so Case=Nom
    // stays defective (pending expert review).
    let se_rows = assert_override_matches_fixture(morph, &fixture, "se-", "wiktionary", 5);
    assert!(se_rows[0].forms.is_empty());
    assert!(
        se_rows[0].note.contains("no nominative") && se_rows[0].note.contains("(*se-)"),
        "expected *se- nominative note, got {:?}",
        se_rows[0].note
    );

    // Wiktionary expands *mīnaz and the other 6 Swift .possessive determiners as "a-stem, strong
    // only" ({{gem-decl-adj}}), lacking weak forms. Plain adj.a supplies 30 strong + 30 weak
    // slots, so moving possessives to adj.a requires marking weak slots defective in curated data.
    let adj_a = morph.class("gem-pro", "adj.a").expect("adj.a");
    let strong_slots: Vec<_> = adj_a
        .slots
        .iter()
        .filter(|s| s.slot.to_string().contains("Strength=Strong"))
        .collect();
    let weak_slots: Vec<_> = adj_a
        .slots
        .iter()
        .filter(|s| s.slot.to_string().contains("Strength=Weak"))
        .collect();
    assert_eq!(strong_slots.len(), 30);
    assert_eq!(weak_slots.len(), 30);

    let StemRule::Strip { strip } = &adj_a.stem else {
        panic!("expected Strip stem rule on adj.a");
    };
    assert_eq!(strip, "az");

    let weak_defective: Vec<Override> = weak_slots
        .iter()
        .map(|s| Override::Defective {
            slot: s.slot.clone(),
        })
        .collect();
    assert_eq!(weak_defective.len(), 30);

    for (poss, expected_neut) in [
        ("mīnaz", &["mīną", "mīnat", "mīnatō"][..]),
        ("þīnaz", &["þīną", "þīnat", "þīnatō"]),
        ("sīnaz", &["sīną", "sīnat", "sīnatō"]),
        ("unkeraz", &["unkerą", "unkerat", "unkeratō"]),
        ("inkweraz", &["inkwerą", "inkwerat", "inkweratō"]),
        ("unseraz", &["unserą", "unserat", "unseratō"]),
        ("izweraz", &["izwerą", "izwerat", "izweratō"]),
    ] {
        let stem = poss
            .strip_suffix(strip.as_str())
            .unwrap_or_else(|| panic!("possessive {poss} must strip -az"));
        let paradigm = morph
            .generate(&GenerateRequest {
                language: "gem-pro",
                lemma: poss,
                class: "adj.a",
                gender: None,
                stems: None,
                overrides: &weak_defective,
            })
            .expect("generate possessive adj.a");
        assert_eq!(paradigm.rows.len(), 62);
        assert_eq!(paradigm.rows[0].forms[0].text, poss);
        assert_eq!(paradigm.rows[1].forms[0].text, format!("{stem}ō"));
        let neut_forms: Vec<&str> = paradigm.rows[2]
            .forms
            .iter()
            .map(|f| f.text.as_str())
            .collect();
        assert_eq!(neut_forms, expected_neut);
        assert!(
            paradigm
                .rows
                .iter()
                .filter(|r| r.slot.to_string().contains("Strength=Weak"))
                .all(|r| r.forms.is_empty()),
            "all 30 weak slots must be defective for possessive {poss}"
        );
    }
}

#[test]
fn gendered_pronouns_and_determiners_match_wiktionary() {
    let morph = Morphology::builtin();
    let fixture = load_fixture();

    // iz ({{gem-decl-adj-irreg}} / PronounInflectionData.swift:109-124; 0 diffs)
    assert_override_matches_fixture(morph, &fixture, "iz", "wiktionary", 30);

    // bai ({{gem-decl-num-pron}} / IrregularDeterminers.swift:13-23; plural-only, 0 diffs)
    assert_override_matches_fixture(morph, &fixture, "bai", "wiktionary", 15);

    // sa ({{gem-decl-adj-irreg}} / IrregularDeterminers.swift:24-41; Wiktionary adds þatō)
    let sa_rows = assert_override_matches_fixture(morph, &fixture, "sa", "wiktionary", 30);
    assert_eq!(sa_rows[2].forms, vec!["þat", "þatō"]);

    // hiz ({{gem-decl-adj-irreg}} / IrregularDeterminers.swift:42-59; Fem Nom Sing hijō? uncertain)
    let hiz_rows = assert_override_matches_fixture(morph, &fixture, "hiz", "wiktionary", 30);
    assert_eq!(hiz_rows[1].slot, "Case=Nom|Gender=Fem|Number=Sing");
    assert_eq!(hiz_rows[1].forms, vec!["hijō"]);
    assert!(
        hiz_rows[1].note.contains("hijō?") && hiz_rows[1].note.contains("pending expert review"),
        "expected hijō? uncertainty note on hiz Fem Nom Sing, got {:?}",
        hiz_rows[1].note
    );

    // hwaz ({{gem-decl-pron-hwaz}} / PronounInflectionData.swift:52-59; Ins lists hwē/hwī/hwō)
    let hwaz_rows = assert_override_matches_fixture(morph, &fixture, "hwaz", "wiktionary", 15);
    assert_eq!(hwaz_rows[12].forms, vec!["hwē", "hwī", "hwō"]);
    assert_eq!(hwaz_rows[14].forms, vec!["hwē", "hwī", "hwō"]);

    // hwazuh ({{gem-decl-pron-hwazuh}}; Swift PronounInflectionData.swift:46 has typo "hwōhw")
    let hwazuh_rows = assert_override_matches_fixture(morph, &fixture, "hwazuh", "wiktionary", 15);
    assert_eq!(hwazuh_rows[4].forms, vec!["hwǭhw"]);
    assert!(hwazuh_rows[4].note.contains("pending expert review"));

    // saī ({{gem-decl-sa|clitic=ī}}; Swift PronounInflectionData.swift:87 has "þanzuh"/"þôzī")
    let sai_rows = assert_override_matches_fixture(morph, &fixture, "saī", "wiktionary", 30);
    assert_eq!(sai_rows[18].forms, vec!["þanzī"]);
    assert_eq!(sai_rows[19].forms, vec!["þōzī"]);

    // selbaz: Swift PronounInflectionData.swift:93-108 models 30 strong slots only, whereas
    // wiktionary:Reconstruction:Proto-Germanic/selbaz ({{gem-decl-adj-a|selb}}) has all 60
    // strong+weak adj.a slots (*selbą, -atō in Neut Nom/Acc Sing; moving to adj.a pending expert review).
    let selbaz = morph
        .generate(&GenerateRequest {
            language: "gem-pro",
            lemma: "selbaz",
            class: "adj.a",
            gender: None,
            stems: None,
            overrides: &[],
        })
        .expect("generate selbaz adj.a");
    assert_eq!(selbaz.rows.len(), 62);
    assert_eq!(selbaz.rows[0].forms[0].text, "selbaz");
    assert_eq!(selbaz.rows[30].forms[0].text, "selbô");
}

#[test]
fn old_app_only_sahw_unverified() {
    let morph = Morphology::builtin();
    let fixture = load_fixture();

    // Old app only, unverified on Wiktionary (no Reconstruction:Proto-Germanic/sahw page exists).
    // Source: ProtoGermanicDictionary@6879580:ProtoGermanicDictionary/Services/Inflections/PronounInflectionData.swift:61-76
    // Expert check of *sahw is pending before writing it as Override::Full data.
    let sahw_rows =
        assert_override_matches_fixture(morph, &fixture, "sahw", "old-app-only-unverified", 30);
    assert_eq!(sahw_rows[0].forms, vec!["sahw"]);
    assert!(sahw_rows[0].note.contains("old app only, unverified"));
    assert!(sahw_rows[0].note.contains("pending expert review"));
}
