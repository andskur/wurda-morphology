use std::collections::BTreeMap;

use wurda_morphology::tablepack::encode_table_pack;
use wurda_morphology::{
    ClassInfo, LanguageTable, Morphology, PartOfSpeech, RuleAction, StemRule, TablePackPayload,
};

fn expected_adj_slots(include_strong: bool, include_degree: bool) -> Vec<String> {
    let mut slots = Vec::new();
    let strengths: &[&str] = if include_strong {
        &["Strong", "Weak"]
    } else {
        &["Weak"]
    };
    for strength in strengths {
        for number in ["Sing", "Plur"] {
            for case in ["Nom", "Acc", "Gen", "Dat", "Ins"] {
                for gender in ["Masc", "Fem", "Neut"] {
                    slots.push(format!(
                        "Case={case}|Gender={gender}|Number={number}|Strength={strength}"
                    ));
                }
            }
        }
    }
    if include_degree {
        slots.push("Degree=Cmp".to_string());
        slots.push("Degree=Sup".to_string());
    }
    slots
}

fn strip_stem<'a>(lemma: &'a str, stem: &StemRule) -> &'a str {
    match stem {
        StemRule::Strip { strip } => lemma
            .strip_suffix(strip.as_str())
            .expect("lemma must match stem.strip"),
        other => panic!("unexpected adjective stem rule {other:?}"),
    }
}

/// Temporary SF-371 stand-in helper simulating stem extraction, slot ending concatenation,
/// and the declared `ja`-stem junction rules (`gem.sievers-ij`, `gem.vocalize-ji`).
/// All reference paradigms below must be re-run through `Morphology::generate()` in SF-374.
fn build_adj_slot_forms(
    morph: &Morphology,
    class: &ClassInfo,
    lemma: &str,
) -> Vec<(String, Vec<String>)> {
    let rules = morph.rules("gem-pro").expect("gem-pro rules");
    let c_class: &[&str] = &[
        "b", "d", "f", "g", "h", "k", "l", "m", "n", "p", "r", "s", "t", "w", "þ", "z",
    ];
    let stem = strip_stem(lemma, &class.stem);

    class
        .slots
        .iter()
        .map(|cs| {
            assert!(!cs.endings.is_empty());
            let mut forms = Vec::new();
            for ending in &cs.endings {
                let mut joined = format!("{stem}+{}", ending.text);
                for rule_id in &class.rules {
                    let rule = rules
                        .iter()
                        .find(|r| r.id == *rule_id)
                        .expect("declared rule must exist");
                    match rule.id.as_str() {
                        "gem.sievers-ij" => {
                            let RuleAction::Replace { replace } = &rule.action;
                            if let Some(pos) = joined.find(&rule.match_pattern) {
                                joined.replace_range(pos..pos + rule.match_pattern.len(), replace);
                            }
                        }
                        "gem.vocalize-ji" => {
                            let RuleAction::Replace { replace } = &rule.action;
                            if let Some(pos) = joined.find(&rule.match_pattern) {
                                let prev = joined[..pos].chars().next_back();
                                if prev.is_some_and(|ch| {
                                    let mut buf = [0u8; 4];
                                    let s: &str = ch.encode_utf8(&mut buf);
                                    c_class.contains(&s)
                                }) {
                                    joined.replace_range(
                                        pos..pos + rule.match_pattern.len(),
                                        replace,
                                    );
                                }
                            }
                        }
                        other => panic!("unexpected rule {other}"),
                    }
                }
                forms.push(joined.replace('+', ""));
            }
            (cs.slot.to_string(), forms)
        })
        .collect()
}

fn find_slot<'a>(rows: &'a [(String, Vec<String>)], slot: &str) -> &'a [String] {
    rows.iter()
        .find(|(s, _)| s == slot)
        .map(|(_, forms)| forms.as_slice())
        .unwrap_or_else(|| panic!("missing slot {slot}"))
}

#[test]
fn all_seven_adjective_classes_load_from_builtin_and_runtime_pack() {
    let morph = Morphology::builtin();
    let payload = TablePackPayload {
        format_version: 1,
        tags: morph.tags().clone(),
        languages: vec![LanguageTable {
            language: "gem-pro".to_string(),
            classes: morph.classes("gem-pro").expect("classes").to_vec(),
            rule_classes: BTreeMap::from([(
                "C".to_string(),
                vec![
                    "b", "d", "f", "g", "h", "k", "l", "m", "n", "p", "r", "s", "t", "w", "þ", "z",
                ]
                .into_iter()
                .map(str::to_string)
                .collect(),
            )]),
            rules: morph.rules("gem-pro").expect("rules").to_vec(),
            accepted: morph.accepted("gem-pro").expect("accepted").to_vec(),
        }],
    };
    let bytes = encode_table_pack("2026.12.3", &payload).expect("encode");
    let runtime = Morphology::from_table_pack(&bytes).expect("decode");

    let adj_classes: Vec<&ClassInfo> = runtime
        .classes("gem-pro")
        .expect("classes")
        .iter()
        .filter(|c| c.pos == PartOfSpeech::Adj)
        .collect();
    assert_eq!(adj_classes.len(), 7);

    let full_slots = expected_adj_slots(true, true);
    let weak_slots = expected_adj_slots(false, false);

    for class in adj_classes {
        let actual: Vec<String> = class.slots.iter().map(|s| s.slot.to_string()).collect();
        match class.id.as_str() {
            "adj.a" | "adj.ja" | "adj.wa" | "adj.i" | "adj.u" => {
                assert_eq!(actual, full_slots, "slot mismatch in {}", class.id);
            }
            "adj.n" | "adj.in" => {
                assert_eq!(actual, weak_slots, "slot mismatch in {}", class.id);
            }
            other => panic!("unexpected adjective class {other}"),
        }
        assert!(!class.source.is_empty());
    }

    assert!(
        runtime.accepted("gem-pro").expect("accepted").is_empty(),
        "accepted.toml must remain empty until signed by a human reviewer"
    );
}

#[test]
fn adjective_classes_match_reference_paradigms() {
    let morph = Morphology::builtin();

    // To be re-run through Morphology::generate() in SF-374.
    // 1. adj.a: mikilaz + langaz
    // Sources:
    // - ProtoGermanicDictionary@6879580:ProtoGermanicDictionaryTests/AdjectiveInflectionServiceTests.swift:13-87
    // - wiktionary:Reconstruction:Proto-Germanic/mikilaz (adds -at/-atō/-is strong variants)
    // - wiktionary:Reconstruction:Proto-Germanic/langaz (regular langizô / langistaz comparison)
    let adj_a = morph.class("gem-pro", "adj.a").expect("adj.a");
    let mikil = build_adj_slot_forms(morph, adj_a, "mikilaz");
    assert_eq!(
        find_slot(&mikil, "Case=Nom|Gender=Masc|Number=Sing|Strength=Strong"),
        &["mikilaz"]
    );
    assert_eq!(
        find_slot(&mikil, "Case=Nom|Gender=Fem|Number=Sing|Strength=Strong"),
        &["mikilō"]
    );
    assert_eq!(
        find_slot(&mikil, "Case=Nom|Gender=Neut|Number=Sing|Strength=Strong"),
        &["mikilą", "mikilat", "mikilatō"]
    );
    assert_eq!(
        find_slot(&mikil, "Case=Acc|Gender=Masc|Number=Sing|Strength=Strong"),
        &["mikilanǭ"]
    );
    assert_eq!(
        find_slot(&mikil, "Case=Acc|Gender=Fem|Number=Sing|Strength=Strong"),
        &["mikilǭ"]
    );
    assert_eq!(
        find_slot(&mikil, "Case=Gen|Gender=Masc|Number=Sing|Strength=Strong"),
        &["mikilas", "mikilis"]
    );
    assert_eq!(
        find_slot(&mikil, "Case=Gen|Gender=Fem|Number=Sing|Strength=Strong"),
        &["mikilaizōz"]
    );
    assert_eq!(
        find_slot(&mikil, "Case=Dat|Gender=Masc|Number=Sing|Strength=Strong"),
        &["mikilammai"]
    );
    assert_eq!(
        find_slot(&mikil, "Case=Ins|Gender=Neut|Number=Plur|Strength=Strong"),
        &["mikilaimiz"]
    );
    assert_eq!(
        find_slot(&mikil, "Case=Nom|Gender=Masc|Number=Sing|Strength=Weak"),
        &["mikilô"]
    );
    assert_eq!(
        find_slot(&mikil, "Case=Nom|Gender=Fem|Number=Sing|Strength=Weak"),
        &["mikilǭ"]
    );
    assert_eq!(
        find_slot(&mikil, "Case=Gen|Gender=Masc|Number=Sing|Strength=Weak"),
        &["mikiliniz"]
    );
    assert_eq!(
        find_slot(&mikil, "Case=Nom|Gender=Neut|Number=Plur|Strength=Weak"),
        &["mikilōnō"]
    );
    assert_eq!(
        find_slot(&mikil, "Case=Ins|Gender=Neut|Number=Plur|Strength=Weak"),
        &["mikilammiz"]
    );
    let lang = build_adj_slot_forms(morph, adj_a, "langaz");
    assert_eq!(find_slot(&lang, "Degree=Cmp"), &["langizô"]);
    assert_eq!(find_slot(&lang, "Degree=Sup"), &["langistaz"]);

    // 2. adj.ja: midjaz (light), wilþijaz (heavy), niwjaz (comparison)
    // Sources:
    // - wiktionary:Reconstruction:Proto-Germanic/midjaz
    // - wiktionary:Reconstruction:Proto-Germanic/wilþijaz
    // - wiktionary:Reconstruction:Proto-Germanic/niwjaz
    let adj_ja = morph.class("gem-pro", "adj.ja").expect("adj.ja");
    let midj = build_adj_slot_forms(morph, adj_ja, "midjaz");
    assert_eq!(
        find_slot(&midj, "Case=Nom|Gender=Masc|Number=Sing|Strength=Strong"),
        &["midjaz"]
    );
    assert_eq!(
        find_slot(&midj, "Case=Nom|Gender=Neut|Number=Sing|Strength=Strong"),
        &["midją", "midjatō"]
    );
    assert_eq!(
        find_slot(&midj, "Case=Gen|Gender=Masc|Number=Sing|Strength=Strong"),
        &["midjas", "midis"]
    );
    assert_eq!(
        find_slot(&midj, "Case=Gen|Gender=Masc|Number=Sing|Strength=Weak"),
        &["midiniz"]
    );
    assert_eq!(
        find_slot(&midj, "Case=Dat|Gender=Neut|Number=Sing|Strength=Weak"),
        &["midini"]
    );
    assert_eq!(
        find_slot(&midj, "Case=Ins|Gender=Masc|Number=Sing|Strength=Weak"),
        &["midinē"]
    );
    let wilþ = build_adj_slot_forms(morph, adj_ja, "wilþijaz");
    assert_eq!(
        find_slot(&wilþ, "Case=Nom|Gender=Masc|Number=Sing|Strength=Strong"),
        &["wilþijaz"]
    );
    assert_eq!(
        find_slot(&wilþ, "Case=Gen|Gender=Masc|Number=Sing|Strength=Strong"),
        &["wilþijas", "wilþīs"]
    );
    assert_eq!(
        find_slot(&wilþ, "Case=Gen|Gender=Masc|Number=Sing|Strength=Weak"),
        &["wilþīniz"]
    );
    assert_eq!(
        find_slot(&wilþ, "Case=Dat|Gender=Neut|Number=Sing|Strength=Weak"),
        &["wilþīni"]
    );
    assert_eq!(
        find_slot(&wilþ, "Case=Ins|Gender=Masc|Number=Sing|Strength=Weak"),
        &["wilþīnē"]
    );
    let niwj = build_adj_slot_forms(morph, adj_ja, "niwjaz");
    assert_eq!(find_slot(&niwj, "Degree=Cmp"), &["niwizô"]);
    assert_eq!(find_slot(&niwj, "Degree=Sup"), &["niwistaz"]);

    // 3. adj.wa: garwaz
    // Source: wiktionary:Reconstruction:Proto-Germanic/garwaz
    // Note: Wiktionary classifies *garwaz as a-stem; adj.wa has 0 separate wa-stem tags in the
    // 2026-10-01 extract and is retained as a spec row sharing adj.a endings.
    let adj_wa = morph.class("gem-pro", "adj.wa").expect("adj.wa");
    let garw = build_adj_slot_forms(morph, adj_wa, "garwaz");
    assert_eq!(
        find_slot(&garw, "Case=Nom|Gender=Masc|Number=Sing|Strength=Strong"),
        &["garwaz"]
    );
    assert_eq!(
        find_slot(&garw, "Case=Nom|Gender=Fem|Number=Sing|Strength=Strong"),
        &["garwō"]
    );
    assert_eq!(
        find_slot(&garw, "Case=Nom|Gender=Neut|Number=Sing|Strength=Strong"),
        &["garwą", "garwat", "garwatō"]
    );
    assert_eq!(
        find_slot(&garw, "Case=Gen|Gender=Masc|Number=Sing|Strength=Weak"),
        &["garwiniz"]
    );
    assert_eq!(
        find_slot(&garw, "Case=Ins|Gender=Fem|Number=Plur|Strength=Weak"),
        &["garwōmiz"]
    );

    // 4. adj.i: sēliz
    // Sources:
    // - ProtoGermanicDictionary@6879580:ProtoGermanicDictionaryTests/AdjectiveInflectionServiceTests.swift:89-167
    // - wiktionary:Reconstruction:Proto-Germanic/sēliz (adds -jatō, -īs, sēlizô, sēlistaz)
    let adj_i = morph.class("gem-pro", "adj.i").expect("adj.i");
    let sēl = build_adj_slot_forms(morph, adj_i, "sēliz");
    assert_eq!(
        find_slot(&sēl, "Case=Nom|Gender=Masc|Number=Sing|Strength=Strong"),
        &["sēliz"]
    );
    assert_eq!(
        find_slot(&sēl, "Case=Nom|Gender=Fem|Number=Sing|Strength=Strong"),
        &["sēlī"]
    );
    assert_eq!(
        find_slot(&sēl, "Case=Nom|Gender=Neut|Number=Sing|Strength=Strong"),
        &["sēlį", "sēljatō"]
    );
    assert_eq!(
        find_slot(&sēl, "Case=Gen|Gender=Masc|Number=Sing|Strength=Strong"),
        &["sēlijas", "sēlīs"]
    );
    assert_eq!(
        find_slot(&sēl, "Case=Nom|Gender=Masc|Number=Plur|Strength=Strong"),
        &["sēlijai"]
    );
    assert_eq!(
        find_slot(&sēl, "Case=Gen|Gender=Masc|Number=Sing|Strength=Weak"),
        &["sēlīniz"]
    );
    assert_eq!(
        find_slot(&sēl, "Case=Nom|Gender=Fem|Number=Sing|Strength=Weak"),
        &["sēlijǭ"]
    );
    assert_eq!(
        find_slot(&sēl, "Case=Ins|Gender=Neut|Number=Plur|Strength=Weak"),
        &["sēlijammiz"]
    );
    assert_eq!(find_slot(&sēl, "Degree=Cmp"), &["sēlizô"]);
    assert_eq!(find_slot(&sēl, "Degree=Sup"), &["sēlistaz"]);

    // 5. adj.u: harduz
    // Sources:
    // - ProtoGermanicDictionary@6879580:ProtoGermanicDictionaryTests/AdjectiveInflectionServiceTests.swift:169-247
    // - wiktionary:Reconstruction:Proto-Germanic/harduz (adds -jatō, -īs, hardizô, hardistaz)
    let adj_u = morph.class("gem-pro", "adj.u").expect("adj.u");
    let hard = build_adj_slot_forms(morph, adj_u, "harduz");
    assert_eq!(
        find_slot(&hard, "Case=Nom|Gender=Masc|Number=Sing|Strength=Strong"),
        &["harduz"]
    );
    assert_eq!(
        find_slot(&hard, "Case=Nom|Gender=Fem|Number=Sing|Strength=Strong"),
        &["hardī"]
    );
    assert_eq!(
        find_slot(&hard, "Case=Nom|Gender=Neut|Number=Sing|Strength=Strong"),
        &["hardų", "hardjatō"]
    );
    assert_eq!(
        find_slot(&hard, "Case=Gen|Gender=Masc|Number=Sing|Strength=Strong"),
        &["hardijas", "hardīs"]
    );
    assert_eq!(
        find_slot(&hard, "Case=Gen|Gender=Masc|Number=Sing|Strength=Weak"),
        &["hardīniz"]
    );
    assert_eq!(
        find_slot(&hard, "Case=Ins|Gender=Fem|Number=Plur|Strength=Weak"),
        &["hardijōmiz"]
    );
    assert_eq!(find_slot(&hard, "Degree=Cmp"), &["hardizô"]);
    assert_eq!(find_slot(&hard, "Degree=Sup"), &["hardistaz"]);

    // 6. adj.n: flaizô + alþizô (weak only)
    // Sources:
    // - ProtoGermanicDictionary@6879580:ProtoGermanicDictionaryTests/AdjectiveInflectionServiceTests.swift:249-289
    // - wiktionary:Reconstruction:Proto-Germanic/alþizô
    let adj_n = morph.class("gem-pro", "adj.n").expect("adj.n");
    let flaiz = build_adj_slot_forms(morph, adj_n, "flaizô");
    assert_eq!(
        find_slot(&flaiz, "Case=Nom|Gender=Masc|Number=Sing|Strength=Weak"),
        &["flaizô"]
    );
    assert_eq!(
        find_slot(&flaiz, "Case=Nom|Gender=Fem|Number=Sing|Strength=Weak"),
        &["flaizǭ"]
    );
    assert_eq!(
        find_slot(&flaiz, "Case=Gen|Gender=Masc|Number=Sing|Strength=Weak"),
        &["flaiziniz"]
    );
    assert_eq!(
        find_slot(&flaiz, "Case=Nom|Gender=Neut|Number=Plur|Strength=Weak"),
        &["flaizōnō"]
    );
    let alþ = build_adj_slot_forms(morph, adj_n, "alþizô");
    assert_eq!(
        find_slot(&alþ, "Case=Nom|Gender=Fem|Number=Sing|Strength=Weak"),
        &["alþizǭ"]
    );
    assert_eq!(
        find_slot(&alþ, "Case=Ins|Gender=Fem|Number=Plur|Strength=Weak"),
        &["alþizōmiz"]
    );

    // 7. adj.in: ufumô + aftumô (weak only; NFC feminine į̄)
    // Sources:
    // - ProtoGermanicDictionary@6879580:ProtoGermanicDictionaryTests/AdjectiveInflectionServiceTests.swift:291-328
    // - wiktionary:Reconstruction:Proto-Germanic/aftumô
    let adj_in = morph.class("gem-pro", "adj.in").expect("adj.in");
    let ufum = build_adj_slot_forms(morph, adj_in, "ufumô");
    assert_eq!(
        find_slot(&ufum, "Case=Nom|Gender=Masc|Number=Sing|Strength=Weak"),
        &["ufumô"]
    );
    assert_eq!(
        find_slot(&ufum, "Case=Nom|Gender=Fem|Number=Sing|Strength=Weak"),
        &["ufumį̄"]
    );
    assert_eq!(
        find_slot(&ufum, "Case=Gen|Gender=Fem|Number=Sing|Strength=Weak"),
        &["ufumīniz"]
    );
    assert_eq!(
        find_slot(&ufum, "Case=Nom|Gender=Neut|Number=Plur|Strength=Weak"),
        &["ufumōnō"]
    );
    let aftum = build_adj_slot_forms(morph, adj_in, "aftumô");
    assert_eq!(
        find_slot(&aftum, "Case=Nom|Gender=Fem|Number=Sing|Strength=Weak"),
        &["aftumį̄"]
    );
    assert_eq!(
        find_slot(&aftum, "Case=Ins|Gender=Fem|Number=Plur|Strength=Weak"),
        &["aftumīmiz"]
    );
}
