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
/// Limitations of this temporary stand-in: each rule rewrites only its first match (`find`)
/// rather than iterating or handling overlapping matches.
/// All reference paradigms below must be re-run through `Morphology::generate()` in SF-374.
fn build_adj_slot_forms(
    morph: &Morphology,
    class: &ClassInfo,
    lemma: &str,
) -> Vec<(String, Vec<String>)> {
    let rules = morph.rules("gem-pro").expect("gem-pro rules");
    let rule_classes = morph.rule_classes("gem-pro").expect("gem-pro rule_classes");
    let c_class = rule_classes.get("C").expect("@C rule class");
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
                                    c_class.iter().any(|c| c == s)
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

fn assert_full_paradigm(
    actual: &[(String, Vec<String>)],
    expected: &[(&str, &[&str])],
    label: &str,
) {
    assert_eq!(
        actual.len(),
        expected.len(),
        "slot count mismatch for {label}"
    );
    assert_paradigm_prefix(actual, expected, label);
}

fn assert_positive_paradigm(
    actual: &[(String, Vec<String>)],
    expected: &[(&str, &[&str])],
    label: &str,
) {
    assert_eq!(
        actual.len(),
        62,
        "full class slot count mismatch for {label}"
    );
    assert_eq!(
        expected.len(),
        60,
        "expected positive slot count for {label}"
    );
    assert_paradigm_prefix(&actual[..60], expected, label);
}

fn assert_paradigm_prefix(
    actual: &[(String, Vec<String>)],
    expected: &[(&str, &[&str])],
    label: &str,
) {
    for ((actual_slot, actual_forms), (expected_slot, expected_forms)) in
        actual.iter().zip(expected.iter())
    {
        assert_eq!(
            actual_slot, expected_slot,
            "slot order mismatch for {label}"
        );
        let actual_refs: Vec<&str> = actual_forms.iter().map(String::as_str).collect();
        assert_eq!(
            actual_refs.as_slice(),
            *expected_forms,
            "form mismatch for {label} slot {expected_slot}"
        );
    }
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
            rule_classes: morph.rule_classes("gem-pro").expect("rule_classes").clone(),
            rules: morph.rules("gem-pro").expect("rules").to_vec(),
            accepted: morph.accepted("gem-pro").expect("accepted").to_vec(),
        }],
    };
    let bytes = encode_table_pack("2026.12.4", &payload).expect("encode");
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
    // 1. adj.a: ainaburanaz (all 60 attested positive slots), plus mikilaz and langaz.
    // Sources:
    // - wiktionary:Reconstruction:Proto-Germanic/ainaburanaz (unified gem-decl-adj: all 60 positive
    //   slots including -at/-atō/-is; bare {{gem-adj}} headword, so no comparative/superlative asserted)
    // - ProtoGermanicDictionary@6879580:ProtoGermanicDictionaryTests/AdjectiveInflectionServiceTests.swift:13-87 (mikilaz)
    // - wiktionary:Reconstruction:Proto-Germanic/langaz (regular langizô / langistaz comparison)
    let adj_a = morph.class("gem-pro", "adj.a").expect("adj.a");
    let ainaburan = build_adj_slot_forms(morph, adj_a, "ainaburanaz");
    assert_positive_paradigm(
        &ainaburan,
        &[
            (
                "Case=Nom|Gender=Masc|Number=Sing|Strength=Strong",
                &["ainaburanaz"],
            ),
            (
                "Case=Nom|Gender=Fem|Number=Sing|Strength=Strong",
                &["ainaburanō"],
            ),
            (
                "Case=Nom|Gender=Neut|Number=Sing|Strength=Strong",
                &["ainaburaną", "ainaburanat", "ainaburanatō"],
            ),
            (
                "Case=Acc|Gender=Masc|Number=Sing|Strength=Strong",
                &["ainaburananǭ"],
            ),
            (
                "Case=Acc|Gender=Fem|Number=Sing|Strength=Strong",
                &["ainaburanǭ"],
            ),
            (
                "Case=Acc|Gender=Neut|Number=Sing|Strength=Strong",
                &["ainaburaną", "ainaburanat", "ainaburanatō"],
            ),
            (
                "Case=Gen|Gender=Masc|Number=Sing|Strength=Strong",
                &["ainaburanas", "ainaburanis"],
            ),
            (
                "Case=Gen|Gender=Fem|Number=Sing|Strength=Strong",
                &["ainaburanaizōz"],
            ),
            (
                "Case=Gen|Gender=Neut|Number=Sing|Strength=Strong",
                &["ainaburanas", "ainaburanis"],
            ),
            (
                "Case=Dat|Gender=Masc|Number=Sing|Strength=Strong",
                &["ainaburanammai"],
            ),
            (
                "Case=Dat|Gender=Fem|Number=Sing|Strength=Strong",
                &["ainaburanaizōi"],
            ),
            (
                "Case=Dat|Gender=Neut|Number=Sing|Strength=Strong",
                &["ainaburanammai"],
            ),
            (
                "Case=Ins|Gender=Masc|Number=Sing|Strength=Strong",
                &["ainaburananō"],
            ),
            (
                "Case=Ins|Gender=Fem|Number=Sing|Strength=Strong",
                &["ainaburanaizō"],
            ),
            (
                "Case=Ins|Gender=Neut|Number=Sing|Strength=Strong",
                &["ainaburananō"],
            ),
            (
                "Case=Nom|Gender=Masc|Number=Plur|Strength=Strong",
                &["ainaburanai"],
            ),
            (
                "Case=Nom|Gender=Fem|Number=Plur|Strength=Strong",
                &["ainaburanôz"],
            ),
            (
                "Case=Nom|Gender=Neut|Number=Plur|Strength=Strong",
                &["ainaburanō"],
            ),
            (
                "Case=Acc|Gender=Masc|Number=Plur|Strength=Strong",
                &["ainaburananz"],
            ),
            (
                "Case=Acc|Gender=Fem|Number=Plur|Strength=Strong",
                &["ainaburanōz"],
            ),
            (
                "Case=Acc|Gender=Neut|Number=Plur|Strength=Strong",
                &["ainaburanō"],
            ),
            (
                "Case=Gen|Gender=Masc|Number=Plur|Strength=Strong",
                &["ainaburanaizǫ̂"],
            ),
            (
                "Case=Gen|Gender=Fem|Number=Plur|Strength=Strong",
                &["ainaburanaizǫ̂"],
            ),
            (
                "Case=Gen|Gender=Neut|Number=Plur|Strength=Strong",
                &["ainaburanaizǫ̂"],
            ),
            (
                "Case=Dat|Gender=Masc|Number=Plur|Strength=Strong",
                &["ainaburanaimaz"],
            ),
            (
                "Case=Dat|Gender=Fem|Number=Plur|Strength=Strong",
                &["ainaburanaimaz"],
            ),
            (
                "Case=Dat|Gender=Neut|Number=Plur|Strength=Strong",
                &["ainaburanaimaz"],
            ),
            (
                "Case=Ins|Gender=Masc|Number=Plur|Strength=Strong",
                &["ainaburanaimiz"],
            ),
            (
                "Case=Ins|Gender=Fem|Number=Plur|Strength=Strong",
                &["ainaburanaimiz"],
            ),
            (
                "Case=Ins|Gender=Neut|Number=Plur|Strength=Strong",
                &["ainaburanaimiz"],
            ),
            (
                "Case=Nom|Gender=Masc|Number=Sing|Strength=Weak",
                &["ainaburanô"],
            ),
            (
                "Case=Nom|Gender=Fem|Number=Sing|Strength=Weak",
                &["ainaburanǭ"],
            ),
            (
                "Case=Nom|Gender=Neut|Number=Sing|Strength=Weak",
                &["ainaburanô"],
            ),
            (
                "Case=Acc|Gender=Masc|Number=Sing|Strength=Weak",
                &["ainaburananų"],
            ),
            (
                "Case=Acc|Gender=Fem|Number=Sing|Strength=Weak",
                &["ainaburanōnų"],
            ),
            (
                "Case=Acc|Gender=Neut|Number=Sing|Strength=Weak",
                &["ainaburanô"],
            ),
            (
                "Case=Gen|Gender=Masc|Number=Sing|Strength=Weak",
                &["ainaburaniniz"],
            ),
            (
                "Case=Gen|Gender=Fem|Number=Sing|Strength=Weak",
                &["ainaburanōniz"],
            ),
            (
                "Case=Gen|Gender=Neut|Number=Sing|Strength=Weak",
                &["ainaburaniniz"],
            ),
            (
                "Case=Dat|Gender=Masc|Number=Sing|Strength=Weak",
                &["ainaburanini"],
            ),
            (
                "Case=Dat|Gender=Fem|Number=Sing|Strength=Weak",
                &["ainaburanōni"],
            ),
            (
                "Case=Dat|Gender=Neut|Number=Sing|Strength=Weak",
                &["ainaburanini"],
            ),
            (
                "Case=Ins|Gender=Masc|Number=Sing|Strength=Weak",
                &["ainaburaninē"],
            ),
            (
                "Case=Ins|Gender=Fem|Number=Sing|Strength=Weak",
                &["ainaburanōnē"],
            ),
            (
                "Case=Ins|Gender=Neut|Number=Sing|Strength=Weak",
                &["ainaburaninē"],
            ),
            (
                "Case=Nom|Gender=Masc|Number=Plur|Strength=Weak",
                &["ainaburananiz"],
            ),
            (
                "Case=Nom|Gender=Fem|Number=Plur|Strength=Weak",
                &["ainaburanōniz"],
            ),
            (
                "Case=Nom|Gender=Neut|Number=Plur|Strength=Weak",
                &["ainaburanōnō"],
            ),
            (
                "Case=Acc|Gender=Masc|Number=Plur|Strength=Weak",
                &["ainaburananunz"],
            ),
            (
                "Case=Acc|Gender=Fem|Number=Plur|Strength=Weak",
                &["ainaburanōnunz"],
            ),
            (
                "Case=Acc|Gender=Neut|Number=Plur|Strength=Weak",
                &["ainaburanōnō"],
            ),
            (
                "Case=Gen|Gender=Masc|Number=Plur|Strength=Weak",
                &["ainaburananǫ̂"],
            ),
            (
                "Case=Gen|Gender=Fem|Number=Plur|Strength=Weak",
                &["ainaburanōnǫ̂"],
            ),
            (
                "Case=Gen|Gender=Neut|Number=Plur|Strength=Weak",
                &["ainaburananǫ̂"],
            ),
            (
                "Case=Dat|Gender=Masc|Number=Plur|Strength=Weak",
                &["ainaburanammaz"],
            ),
            (
                "Case=Dat|Gender=Fem|Number=Plur|Strength=Weak",
                &["ainaburanōmaz"],
            ),
            (
                "Case=Dat|Gender=Neut|Number=Plur|Strength=Weak",
                &["ainaburanammaz"],
            ),
            (
                "Case=Ins|Gender=Masc|Number=Plur|Strength=Weak",
                &["ainaburanammiz"],
            ),
            (
                "Case=Ins|Gender=Fem|Number=Plur|Strength=Weak",
                &["ainaburanōmiz"],
            ),
            (
                "Case=Ins|Gender=Neut|Number=Plur|Strength=Weak",
                &["ainaburanammiz"],
            ),
        ],
        "adj.a (ainaburanaz)",
    );
    let mikil = build_adj_slot_forms(morph, adj_a, "mikilaz");
    // old app: mikilą; old {{gem-decl-adj-a}}: mikilą, mikilatō (without -at, which adj.a
    // includes per unified {{gem-decl-adj}}).
    assert_eq!(
        find_slot(&mikil, "Case=Nom|Gender=Masc|Number=Sing|Strength=Strong"),
        &["mikilaz"]
    );
    assert_eq!(
        find_slot(&mikil, "Case=Gen|Gender=Masc|Number=Sing|Strength=Strong"),
        &["mikilas", "mikilis"]
    );
    assert_eq!(
        find_slot(&mikil, "Case=Ins|Gender=Neut|Number=Plur|Strength=Weak"),
        &["mikilammiz"]
    );
    let lang = build_adj_slot_forms(morph, adj_a, "langaz");
    assert_eq!(find_slot(&lang, "Degree=Cmp"), &["langizô"]);
    assert_eq!(find_slot(&lang, "Degree=Sup"), &["langistaz"]);

    // 2. adj.ja: midjaz (all 60 attested positive slots), wilþijaz (heavy), niwjaz (comparison).
    // Sources:
    // - wiktionary:Reconstruction:Proto-Germanic/midjaz (unified gem-decl-adj: all 60 positive slots
    //   including midją/midjat/midjatō; bare {{gem-adj}} headword, so no comparative/superlative asserted)
    // - wiktionary:Reconstruction:Proto-Germanic/wilþijaz
    // - wiktionary:Reconstruction:Proto-Germanic/niwjaz (regular niwizô / niwistaz comparison)
    let adj_ja = morph.class("gem-pro", "adj.ja").expect("adj.ja");
    let midj = build_adj_slot_forms(morph, adj_ja, "midjaz");
    assert_positive_paradigm(
        &midj,
        &[
            (
                "Case=Nom|Gender=Masc|Number=Sing|Strength=Strong",
                &["midjaz"],
            ),
            (
                "Case=Nom|Gender=Fem|Number=Sing|Strength=Strong",
                &["midjō"],
            ),
            (
                "Case=Nom|Gender=Neut|Number=Sing|Strength=Strong",
                &["midją", "midjat", "midjatō"],
            ),
            (
                "Case=Acc|Gender=Masc|Number=Sing|Strength=Strong",
                &["midjanǭ"],
            ),
            (
                "Case=Acc|Gender=Fem|Number=Sing|Strength=Strong",
                &["midjǭ"],
            ),
            (
                "Case=Acc|Gender=Neut|Number=Sing|Strength=Strong",
                &["midją", "midjat", "midjatō"],
            ),
            (
                "Case=Gen|Gender=Masc|Number=Sing|Strength=Strong",
                &["midjas", "midis"],
            ),
            (
                "Case=Gen|Gender=Fem|Number=Sing|Strength=Strong",
                &["midjaizōz"],
            ),
            (
                "Case=Gen|Gender=Neut|Number=Sing|Strength=Strong",
                &["midjas", "midis"],
            ),
            (
                "Case=Dat|Gender=Masc|Number=Sing|Strength=Strong",
                &["midjammai"],
            ),
            (
                "Case=Dat|Gender=Fem|Number=Sing|Strength=Strong",
                &["midjaizōi"],
            ),
            (
                "Case=Dat|Gender=Neut|Number=Sing|Strength=Strong",
                &["midjammai"],
            ),
            (
                "Case=Ins|Gender=Masc|Number=Sing|Strength=Strong",
                &["midjanō"],
            ),
            (
                "Case=Ins|Gender=Fem|Number=Sing|Strength=Strong",
                &["midjaizō"],
            ),
            (
                "Case=Ins|Gender=Neut|Number=Sing|Strength=Strong",
                &["midjanō"],
            ),
            (
                "Case=Nom|Gender=Masc|Number=Plur|Strength=Strong",
                &["midjai"],
            ),
            (
                "Case=Nom|Gender=Fem|Number=Plur|Strength=Strong",
                &["midjôz"],
            ),
            (
                "Case=Nom|Gender=Neut|Number=Plur|Strength=Strong",
                &["midjō"],
            ),
            (
                "Case=Acc|Gender=Masc|Number=Plur|Strength=Strong",
                &["midjanz"],
            ),
            (
                "Case=Acc|Gender=Fem|Number=Plur|Strength=Strong",
                &["midjōz"],
            ),
            (
                "Case=Acc|Gender=Neut|Number=Plur|Strength=Strong",
                &["midjō"],
            ),
            (
                "Case=Gen|Gender=Masc|Number=Plur|Strength=Strong",
                &["midjaizǫ̂"],
            ),
            (
                "Case=Gen|Gender=Fem|Number=Plur|Strength=Strong",
                &["midjaizǫ̂"],
            ),
            (
                "Case=Gen|Gender=Neut|Number=Plur|Strength=Strong",
                &["midjaizǫ̂"],
            ),
            (
                "Case=Dat|Gender=Masc|Number=Plur|Strength=Strong",
                &["midjaimaz"],
            ),
            (
                "Case=Dat|Gender=Fem|Number=Plur|Strength=Strong",
                &["midjaimaz"],
            ),
            (
                "Case=Dat|Gender=Neut|Number=Plur|Strength=Strong",
                &["midjaimaz"],
            ),
            (
                "Case=Ins|Gender=Masc|Number=Plur|Strength=Strong",
                &["midjaimiz"],
            ),
            (
                "Case=Ins|Gender=Fem|Number=Plur|Strength=Strong",
                &["midjaimiz"],
            ),
            (
                "Case=Ins|Gender=Neut|Number=Plur|Strength=Strong",
                &["midjaimiz"],
            ),
            ("Case=Nom|Gender=Masc|Number=Sing|Strength=Weak", &["midjô"]),
            ("Case=Nom|Gender=Fem|Number=Sing|Strength=Weak", &["midjǭ"]),
            ("Case=Nom|Gender=Neut|Number=Sing|Strength=Weak", &["midjô"]),
            (
                "Case=Acc|Gender=Masc|Number=Sing|Strength=Weak",
                &["midjanų"],
            ),
            (
                "Case=Acc|Gender=Fem|Number=Sing|Strength=Weak",
                &["midjōnų"],
            ),
            ("Case=Acc|Gender=Neut|Number=Sing|Strength=Weak", &["midjô"]),
            (
                "Case=Gen|Gender=Masc|Number=Sing|Strength=Weak",
                &["midiniz"],
            ),
            (
                "Case=Gen|Gender=Fem|Number=Sing|Strength=Weak",
                &["midjōniz"],
            ),
            (
                "Case=Gen|Gender=Neut|Number=Sing|Strength=Weak",
                &["midiniz"],
            ),
            (
                "Case=Dat|Gender=Masc|Number=Sing|Strength=Weak",
                &["midini"],
            ),
            (
                "Case=Dat|Gender=Fem|Number=Sing|Strength=Weak",
                &["midjōni"],
            ),
            (
                "Case=Dat|Gender=Neut|Number=Sing|Strength=Weak",
                &["midini"],
            ),
            (
                "Case=Ins|Gender=Masc|Number=Sing|Strength=Weak",
                &["midinē"],
            ),
            (
                "Case=Ins|Gender=Fem|Number=Sing|Strength=Weak",
                &["midjōnē"],
            ),
            (
                "Case=Ins|Gender=Neut|Number=Sing|Strength=Weak",
                &["midinē"],
            ),
            (
                "Case=Nom|Gender=Masc|Number=Plur|Strength=Weak",
                &["midjaniz"],
            ),
            (
                "Case=Nom|Gender=Fem|Number=Plur|Strength=Weak",
                &["midjōniz"],
            ),
            (
                "Case=Nom|Gender=Neut|Number=Plur|Strength=Weak",
                &["midjōnō"],
            ),
            (
                "Case=Acc|Gender=Masc|Number=Plur|Strength=Weak",
                &["midjanunz"],
            ),
            (
                "Case=Acc|Gender=Fem|Number=Plur|Strength=Weak",
                &["midjōnunz"],
            ),
            (
                "Case=Acc|Gender=Neut|Number=Plur|Strength=Weak",
                &["midjōnō"],
            ),
            (
                "Case=Gen|Gender=Masc|Number=Plur|Strength=Weak",
                &["midjanǫ̂"],
            ),
            (
                "Case=Gen|Gender=Fem|Number=Plur|Strength=Weak",
                &["midjōnǫ̂"],
            ),
            (
                "Case=Gen|Gender=Neut|Number=Plur|Strength=Weak",
                &["midjanǫ̂"],
            ),
            (
                "Case=Dat|Gender=Masc|Number=Plur|Strength=Weak",
                &["midjammaz"],
            ),
            (
                "Case=Dat|Gender=Fem|Number=Plur|Strength=Weak",
                &["midjōmaz"],
            ),
            (
                "Case=Dat|Gender=Neut|Number=Plur|Strength=Weak",
                &["midjammaz"],
            ),
            (
                "Case=Ins|Gender=Masc|Number=Plur|Strength=Weak",
                &["midjammiz"],
            ),
            (
                "Case=Ins|Gender=Fem|Number=Plur|Strength=Weak",
                &["midjōmiz"],
            ),
            (
                "Case=Ins|Gender=Neut|Number=Plur|Strength=Weak",
                &["midjammiz"],
            ),
        ],
        "adj.ja (midjaz)",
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

    // 3. adj.wa: garwaz (60 positive slots).
    // Sources:
    // - wiktionary:Reconstruction:Proto-Germanic/garwaz ({{gem-decl-adj-a|garw}}, bare {{gem-adj}}):
    //   supplies 58 of the 60 positive slots (all positive slots except -at in Strong Neut Nom/Acc Sing).
    // - Copy of adj.a per docs/spec.md: supplies the -at variant in Strong Neut Nom/Acc Sing
    //   (from adj.a's unified {{gem-decl-adj}}). *garwaz uses bare {{gem-adj}}, so no Degree=Cmp/Sup
    //   forms are asserted here (keep-or-drop parked on SF-426).
    let adj_wa = morph.class("gem-pro", "adj.wa").expect("adj.wa");
    let garw = build_adj_slot_forms(morph, adj_wa, "garwaz");
    assert_positive_paradigm(
        &garw,
        &[
            (
                "Case=Nom|Gender=Masc|Number=Sing|Strength=Strong",
                &["garwaz"],
            ),
            (
                "Case=Nom|Gender=Fem|Number=Sing|Strength=Strong",
                &["garwō"],
            ),
            (
                "Case=Nom|Gender=Neut|Number=Sing|Strength=Strong",
                &["garwą", "garwat", "garwatō"],
            ),
            (
                "Case=Acc|Gender=Masc|Number=Sing|Strength=Strong",
                &["garwanǭ"],
            ),
            (
                "Case=Acc|Gender=Fem|Number=Sing|Strength=Strong",
                &["garwǭ"],
            ),
            (
                "Case=Acc|Gender=Neut|Number=Sing|Strength=Strong",
                &["garwą", "garwat", "garwatō"],
            ),
            (
                "Case=Gen|Gender=Masc|Number=Sing|Strength=Strong",
                &["garwas", "garwis"],
            ),
            (
                "Case=Gen|Gender=Fem|Number=Sing|Strength=Strong",
                &["garwaizōz"],
            ),
            (
                "Case=Gen|Gender=Neut|Number=Sing|Strength=Strong",
                &["garwas", "garwis"],
            ),
            (
                "Case=Dat|Gender=Masc|Number=Sing|Strength=Strong",
                &["garwammai"],
            ),
            (
                "Case=Dat|Gender=Fem|Number=Sing|Strength=Strong",
                &["garwaizōi"],
            ),
            (
                "Case=Dat|Gender=Neut|Number=Sing|Strength=Strong",
                &["garwammai"],
            ),
            (
                "Case=Ins|Gender=Masc|Number=Sing|Strength=Strong",
                &["garwanō"],
            ),
            (
                "Case=Ins|Gender=Fem|Number=Sing|Strength=Strong",
                &["garwaizō"],
            ),
            (
                "Case=Ins|Gender=Neut|Number=Sing|Strength=Strong",
                &["garwanō"],
            ),
            (
                "Case=Nom|Gender=Masc|Number=Plur|Strength=Strong",
                &["garwai"],
            ),
            (
                "Case=Nom|Gender=Fem|Number=Plur|Strength=Strong",
                &["garwôz"],
            ),
            (
                "Case=Nom|Gender=Neut|Number=Plur|Strength=Strong",
                &["garwō"],
            ),
            (
                "Case=Acc|Gender=Masc|Number=Plur|Strength=Strong",
                &["garwanz"],
            ),
            (
                "Case=Acc|Gender=Fem|Number=Plur|Strength=Strong",
                &["garwōz"],
            ),
            (
                "Case=Acc|Gender=Neut|Number=Plur|Strength=Strong",
                &["garwō"],
            ),
            (
                "Case=Gen|Gender=Masc|Number=Plur|Strength=Strong",
                &["garwaizǫ̂"],
            ),
            (
                "Case=Gen|Gender=Fem|Number=Plur|Strength=Strong",
                &["garwaizǫ̂"],
            ),
            (
                "Case=Gen|Gender=Neut|Number=Plur|Strength=Strong",
                &["garwaizǫ̂"],
            ),
            (
                "Case=Dat|Gender=Masc|Number=Plur|Strength=Strong",
                &["garwaimaz"],
            ),
            (
                "Case=Dat|Gender=Fem|Number=Plur|Strength=Strong",
                &["garwaimaz"],
            ),
            (
                "Case=Dat|Gender=Neut|Number=Plur|Strength=Strong",
                &["garwaimaz"],
            ),
            (
                "Case=Ins|Gender=Masc|Number=Plur|Strength=Strong",
                &["garwaimiz"],
            ),
            (
                "Case=Ins|Gender=Fem|Number=Plur|Strength=Strong",
                &["garwaimiz"],
            ),
            (
                "Case=Ins|Gender=Neut|Number=Plur|Strength=Strong",
                &["garwaimiz"],
            ),
            ("Case=Nom|Gender=Masc|Number=Sing|Strength=Weak", &["garwô"]),
            ("Case=Nom|Gender=Fem|Number=Sing|Strength=Weak", &["garwǭ"]),
            ("Case=Nom|Gender=Neut|Number=Sing|Strength=Weak", &["garwô"]),
            (
                "Case=Acc|Gender=Masc|Number=Sing|Strength=Weak",
                &["garwanų"],
            ),
            (
                "Case=Acc|Gender=Fem|Number=Sing|Strength=Weak",
                &["garwōnų"],
            ),
            ("Case=Acc|Gender=Neut|Number=Sing|Strength=Weak", &["garwô"]),
            (
                "Case=Gen|Gender=Masc|Number=Sing|Strength=Weak",
                &["garwiniz"],
            ),
            (
                "Case=Gen|Gender=Fem|Number=Sing|Strength=Weak",
                &["garwōniz"],
            ),
            (
                "Case=Gen|Gender=Neut|Number=Sing|Strength=Weak",
                &["garwiniz"],
            ),
            (
                "Case=Dat|Gender=Masc|Number=Sing|Strength=Weak",
                &["garwini"],
            ),
            (
                "Case=Dat|Gender=Fem|Number=Sing|Strength=Weak",
                &["garwōni"],
            ),
            (
                "Case=Dat|Gender=Neut|Number=Sing|Strength=Weak",
                &["garwini"],
            ),
            (
                "Case=Ins|Gender=Masc|Number=Sing|Strength=Weak",
                &["garwinē"],
            ),
            (
                "Case=Ins|Gender=Fem|Number=Sing|Strength=Weak",
                &["garwōnē"],
            ),
            (
                "Case=Ins|Gender=Neut|Number=Sing|Strength=Weak",
                &["garwinē"],
            ),
            (
                "Case=Nom|Gender=Masc|Number=Plur|Strength=Weak",
                &["garwaniz"],
            ),
            (
                "Case=Nom|Gender=Fem|Number=Plur|Strength=Weak",
                &["garwōniz"],
            ),
            (
                "Case=Nom|Gender=Neut|Number=Plur|Strength=Weak",
                &["garwōnō"],
            ),
            (
                "Case=Acc|Gender=Masc|Number=Plur|Strength=Weak",
                &["garwanunz"],
            ),
            (
                "Case=Acc|Gender=Fem|Number=Plur|Strength=Weak",
                &["garwōnunz"],
            ),
            (
                "Case=Acc|Gender=Neut|Number=Plur|Strength=Weak",
                &["garwōnō"],
            ),
            (
                "Case=Gen|Gender=Masc|Number=Plur|Strength=Weak",
                &["garwanǫ̂"],
            ),
            (
                "Case=Gen|Gender=Fem|Number=Plur|Strength=Weak",
                &["garwōnǫ̂"],
            ),
            (
                "Case=Gen|Gender=Neut|Number=Plur|Strength=Weak",
                &["garwanǫ̂"],
            ),
            (
                "Case=Dat|Gender=Masc|Number=Plur|Strength=Weak",
                &["garwammaz"],
            ),
            (
                "Case=Dat|Gender=Fem|Number=Plur|Strength=Weak",
                &["garwōmaz"],
            ),
            (
                "Case=Dat|Gender=Neut|Number=Plur|Strength=Weak",
                &["garwammaz"],
            ),
            (
                "Case=Ins|Gender=Masc|Number=Plur|Strength=Weak",
                &["garwammiz"],
            ),
            (
                "Case=Ins|Gender=Fem|Number=Plur|Strength=Weak",
                &["garwōmiz"],
            ),
            (
                "Case=Ins|Gender=Neut|Number=Plur|Strength=Weak",
                &["garwammiz"],
            ),
        ],
        "adj.wa (garwaz)",
    );

    // 4. adj.i: sēliz (full 62-slot table).
    // Sources:
    // - ProtoGermanicDictionary@6879580:ProtoGermanicDictionaryTests/AdjectiveInflectionServiceTests.swift:89-167
    // - wiktionary:Reconstruction:Proto-Germanic/sēliz (adds -jatō, -īs, sēlizô, sēlistaz)
    let adj_i = morph.class("gem-pro", "adj.i").expect("adj.i");
    let sēl = build_adj_slot_forms(morph, adj_i, "sēliz");
    assert_full_paradigm(
        &sēl,
        &[
            (
                "Case=Nom|Gender=Masc|Number=Sing|Strength=Strong",
                &["sēliz"],
            ),
            ("Case=Nom|Gender=Fem|Number=Sing|Strength=Strong", &["sēlī"]),
            (
                "Case=Nom|Gender=Neut|Number=Sing|Strength=Strong",
                &["sēlį", "sēljatō"],
            ),
            (
                "Case=Acc|Gender=Masc|Number=Sing|Strength=Strong",
                &["sēlijanǭ"],
            ),
            (
                "Case=Acc|Gender=Fem|Number=Sing|Strength=Strong",
                &["sēlijǭ"],
            ),
            (
                "Case=Acc|Gender=Neut|Number=Sing|Strength=Strong",
                &["sēlį", "sēljatō"],
            ),
            (
                "Case=Gen|Gender=Masc|Number=Sing|Strength=Strong",
                &["sēlijas", "sēlīs"],
            ),
            (
                "Case=Gen|Gender=Fem|Number=Sing|Strength=Strong",
                &["sēlijaizōz"],
            ),
            (
                "Case=Gen|Gender=Neut|Number=Sing|Strength=Strong",
                &["sēlijas", "sēlīs"],
            ),
            (
                "Case=Dat|Gender=Masc|Number=Sing|Strength=Strong",
                &["sēlijammai"],
            ),
            (
                "Case=Dat|Gender=Fem|Number=Sing|Strength=Strong",
                &["sēlijaizōi"],
            ),
            (
                "Case=Dat|Gender=Neut|Number=Sing|Strength=Strong",
                &["sēlijammai"],
            ),
            (
                "Case=Ins|Gender=Masc|Number=Sing|Strength=Strong",
                &["sēlijanō"],
            ),
            (
                "Case=Ins|Gender=Fem|Number=Sing|Strength=Strong",
                &["sēlijaizō"],
            ),
            (
                "Case=Ins|Gender=Neut|Number=Sing|Strength=Strong",
                &["sēlijanō"],
            ),
            (
                "Case=Nom|Gender=Masc|Number=Plur|Strength=Strong",
                &["sēlijai"],
            ),
            (
                "Case=Nom|Gender=Fem|Number=Plur|Strength=Strong",
                &["sēlijôz"],
            ),
            (
                "Case=Nom|Gender=Neut|Number=Plur|Strength=Strong",
                &["sēlijō"],
            ),
            (
                "Case=Acc|Gender=Masc|Number=Plur|Strength=Strong",
                &["sēlijanz"],
            ),
            (
                "Case=Acc|Gender=Fem|Number=Plur|Strength=Strong",
                &["sēlijōz"],
            ),
            (
                "Case=Acc|Gender=Neut|Number=Plur|Strength=Strong",
                &["sēlijō"],
            ),
            (
                "Case=Gen|Gender=Masc|Number=Plur|Strength=Strong",
                &["sēlijaizǫ̂"],
            ),
            (
                "Case=Gen|Gender=Fem|Number=Plur|Strength=Strong",
                &["sēlijaizǫ̂"],
            ),
            (
                "Case=Gen|Gender=Neut|Number=Plur|Strength=Strong",
                &["sēlijaizǫ̂"],
            ),
            (
                "Case=Dat|Gender=Masc|Number=Plur|Strength=Strong",
                &["sēlijaimaz"],
            ),
            (
                "Case=Dat|Gender=Fem|Number=Plur|Strength=Strong",
                &["sēlijaimaz"],
            ),
            (
                "Case=Dat|Gender=Neut|Number=Plur|Strength=Strong",
                &["sēlijaimaz"],
            ),
            (
                "Case=Ins|Gender=Masc|Number=Plur|Strength=Strong",
                &["sēlijaimiz"],
            ),
            (
                "Case=Ins|Gender=Fem|Number=Plur|Strength=Strong",
                &["sēlijaimiz"],
            ),
            (
                "Case=Ins|Gender=Neut|Number=Plur|Strength=Strong",
                &["sēlijaimiz"],
            ),
            (
                "Case=Nom|Gender=Masc|Number=Sing|Strength=Weak",
                &["sēlijô"],
            ),
            ("Case=Nom|Gender=Fem|Number=Sing|Strength=Weak", &["sēlijǭ"]),
            (
                "Case=Nom|Gender=Neut|Number=Sing|Strength=Weak",
                &["sēlijô"],
            ),
            (
                "Case=Acc|Gender=Masc|Number=Sing|Strength=Weak",
                &["sēlijanų"],
            ),
            (
                "Case=Acc|Gender=Fem|Number=Sing|Strength=Weak",
                &["sēlijōnų"],
            ),
            (
                "Case=Acc|Gender=Neut|Number=Sing|Strength=Weak",
                &["sēlijô"],
            ),
            (
                "Case=Gen|Gender=Masc|Number=Sing|Strength=Weak",
                &["sēlīniz"],
            ),
            (
                "Case=Gen|Gender=Fem|Number=Sing|Strength=Weak",
                &["sēlijōniz"],
            ),
            (
                "Case=Gen|Gender=Neut|Number=Sing|Strength=Weak",
                &["sēlīniz"],
            ),
            (
                "Case=Dat|Gender=Masc|Number=Sing|Strength=Weak",
                &["sēlīni"],
            ),
            (
                "Case=Dat|Gender=Fem|Number=Sing|Strength=Weak",
                &["sēlijōni"],
            ),
            (
                "Case=Dat|Gender=Neut|Number=Sing|Strength=Weak",
                &["sēlīni"],
            ),
            (
                "Case=Ins|Gender=Masc|Number=Sing|Strength=Weak",
                &["sēlīnē"],
            ),
            (
                "Case=Ins|Gender=Fem|Number=Sing|Strength=Weak",
                &["sēlijōnē"],
            ),
            (
                "Case=Ins|Gender=Neut|Number=Sing|Strength=Weak",
                &["sēlīnē"],
            ),
            (
                "Case=Nom|Gender=Masc|Number=Plur|Strength=Weak",
                &["sēlijaniz"],
            ),
            (
                "Case=Nom|Gender=Fem|Number=Plur|Strength=Weak",
                &["sēlijōniz"],
            ),
            (
                "Case=Nom|Gender=Neut|Number=Plur|Strength=Weak",
                &["sēlijōnō"],
            ),
            (
                "Case=Acc|Gender=Masc|Number=Plur|Strength=Weak",
                &["sēlijanunz"],
            ),
            (
                "Case=Acc|Gender=Fem|Number=Plur|Strength=Weak",
                &["sēlijōnunz"],
            ),
            (
                "Case=Acc|Gender=Neut|Number=Plur|Strength=Weak",
                &["sēlijōnō"],
            ),
            (
                "Case=Gen|Gender=Masc|Number=Plur|Strength=Weak",
                &["sēlijanǫ̂"],
            ),
            (
                "Case=Gen|Gender=Fem|Number=Plur|Strength=Weak",
                &["sēlijōnǫ̂"],
            ),
            (
                "Case=Gen|Gender=Neut|Number=Plur|Strength=Weak",
                &["sēlijanǫ̂"],
            ),
            (
                "Case=Dat|Gender=Masc|Number=Plur|Strength=Weak",
                &["sēlijammaz"],
            ),
            (
                "Case=Dat|Gender=Fem|Number=Plur|Strength=Weak",
                &["sēlijōmaz"],
            ),
            (
                "Case=Dat|Gender=Neut|Number=Plur|Strength=Weak",
                &["sēlijammaz"],
            ),
            (
                "Case=Ins|Gender=Masc|Number=Plur|Strength=Weak",
                &["sēlijammiz"],
            ),
            (
                "Case=Ins|Gender=Fem|Number=Plur|Strength=Weak",
                &["sēlijōmiz"],
            ),
            (
                "Case=Ins|Gender=Neut|Number=Plur|Strength=Weak",
                &["sēlijammiz"],
            ),
            ("Degree=Cmp", &["sēlizô"]),
            ("Degree=Sup", &["sēlistaz"]),
        ],
        "adj.i (sēliz)",
    );

    // 5. adj.u: harduz (full 62-slot table).
    // Sources:
    // - ProtoGermanicDictionary@6879580:ProtoGermanicDictionaryTests/AdjectiveInflectionServiceTests.swift:169-247
    // - wiktionary:Reconstruction:Proto-Germanic/harduz (adds -jatō, -īs, hardizô, hardistaz)
    let adj_u = morph.class("gem-pro", "adj.u").expect("adj.u");
    let hard = build_adj_slot_forms(morph, adj_u, "harduz");
    assert_full_paradigm(
        &hard,
        &[
            (
                "Case=Nom|Gender=Masc|Number=Sing|Strength=Strong",
                &["harduz"],
            ),
            (
                "Case=Nom|Gender=Fem|Number=Sing|Strength=Strong",
                &["hardī"],
            ),
            (
                "Case=Nom|Gender=Neut|Number=Sing|Strength=Strong",
                &["hardų", "hardjatō"],
            ),
            (
                "Case=Acc|Gender=Masc|Number=Sing|Strength=Strong",
                &["hardijanǭ"],
            ),
            (
                "Case=Acc|Gender=Fem|Number=Sing|Strength=Strong",
                &["hardijǭ"],
            ),
            (
                "Case=Acc|Gender=Neut|Number=Sing|Strength=Strong",
                &["hardų", "hardjatō"],
            ),
            (
                "Case=Gen|Gender=Masc|Number=Sing|Strength=Strong",
                &["hardijas", "hardīs"],
            ),
            (
                "Case=Gen|Gender=Fem|Number=Sing|Strength=Strong",
                &["hardijaizōz"],
            ),
            (
                "Case=Gen|Gender=Neut|Number=Sing|Strength=Strong",
                &["hardijas", "hardīs"],
            ),
            (
                "Case=Dat|Gender=Masc|Number=Sing|Strength=Strong",
                &["hardijammai"],
            ),
            (
                "Case=Dat|Gender=Fem|Number=Sing|Strength=Strong",
                &["hardijaizōi"],
            ),
            (
                "Case=Dat|Gender=Neut|Number=Sing|Strength=Strong",
                &["hardijammai"],
            ),
            (
                "Case=Ins|Gender=Masc|Number=Sing|Strength=Strong",
                &["hardijanō"],
            ),
            (
                "Case=Ins|Gender=Fem|Number=Sing|Strength=Strong",
                &["hardijaizō"],
            ),
            (
                "Case=Ins|Gender=Neut|Number=Sing|Strength=Strong",
                &["hardijanō"],
            ),
            (
                "Case=Nom|Gender=Masc|Number=Plur|Strength=Strong",
                &["hardijai"],
            ),
            (
                "Case=Nom|Gender=Fem|Number=Plur|Strength=Strong",
                &["hardijôz"],
            ),
            (
                "Case=Nom|Gender=Neut|Number=Plur|Strength=Strong",
                &["hardijō"],
            ),
            (
                "Case=Acc|Gender=Masc|Number=Plur|Strength=Strong",
                &["hardijanz"],
            ),
            (
                "Case=Acc|Gender=Fem|Number=Plur|Strength=Strong",
                &["hardijōz"],
            ),
            (
                "Case=Acc|Gender=Neut|Number=Plur|Strength=Strong",
                &["hardijō"],
            ),
            (
                "Case=Gen|Gender=Masc|Number=Plur|Strength=Strong",
                &["hardijaizǫ̂"],
            ),
            (
                "Case=Gen|Gender=Fem|Number=Plur|Strength=Strong",
                &["hardijaizǫ̂"],
            ),
            (
                "Case=Gen|Gender=Neut|Number=Plur|Strength=Strong",
                &["hardijaizǫ̂"],
            ),
            (
                "Case=Dat|Gender=Masc|Number=Plur|Strength=Strong",
                &["hardijaimaz"],
            ),
            (
                "Case=Dat|Gender=Fem|Number=Plur|Strength=Strong",
                &["hardijaimaz"],
            ),
            (
                "Case=Dat|Gender=Neut|Number=Plur|Strength=Strong",
                &["hardijaimaz"],
            ),
            (
                "Case=Ins|Gender=Masc|Number=Plur|Strength=Strong",
                &["hardijaimiz"],
            ),
            (
                "Case=Ins|Gender=Fem|Number=Plur|Strength=Strong",
                &["hardijaimiz"],
            ),
            (
                "Case=Ins|Gender=Neut|Number=Plur|Strength=Strong",
                &["hardijaimiz"],
            ),
            (
                "Case=Nom|Gender=Masc|Number=Sing|Strength=Weak",
                &["hardijô"],
            ),
            (
                "Case=Nom|Gender=Fem|Number=Sing|Strength=Weak",
                &["hardijǭ"],
            ),
            (
                "Case=Nom|Gender=Neut|Number=Sing|Strength=Weak",
                &["hardijô"],
            ),
            (
                "Case=Acc|Gender=Masc|Number=Sing|Strength=Weak",
                &["hardijanų"],
            ),
            (
                "Case=Acc|Gender=Fem|Number=Sing|Strength=Weak",
                &["hardijōnų"],
            ),
            (
                "Case=Acc|Gender=Neut|Number=Sing|Strength=Weak",
                &["hardijô"],
            ),
            (
                "Case=Gen|Gender=Masc|Number=Sing|Strength=Weak",
                &["hardīniz"],
            ),
            (
                "Case=Gen|Gender=Fem|Number=Sing|Strength=Weak",
                &["hardijōniz"],
            ),
            (
                "Case=Gen|Gender=Neut|Number=Sing|Strength=Weak",
                &["hardīniz"],
            ),
            (
                "Case=Dat|Gender=Masc|Number=Sing|Strength=Weak",
                &["hardīni"],
            ),
            (
                "Case=Dat|Gender=Fem|Number=Sing|Strength=Weak",
                &["hardijōni"],
            ),
            (
                "Case=Dat|Gender=Neut|Number=Sing|Strength=Weak",
                &["hardīni"],
            ),
            (
                "Case=Ins|Gender=Masc|Number=Sing|Strength=Weak",
                &["hardīnē"],
            ),
            (
                "Case=Ins|Gender=Fem|Number=Sing|Strength=Weak",
                &["hardijōnē"],
            ),
            (
                "Case=Ins|Gender=Neut|Number=Sing|Strength=Weak",
                &["hardīnē"],
            ),
            (
                "Case=Nom|Gender=Masc|Number=Plur|Strength=Weak",
                &["hardijaniz"],
            ),
            (
                "Case=Nom|Gender=Fem|Number=Plur|Strength=Weak",
                &["hardijōniz"],
            ),
            (
                "Case=Nom|Gender=Neut|Number=Plur|Strength=Weak",
                &["hardijōnō"],
            ),
            (
                "Case=Acc|Gender=Masc|Number=Plur|Strength=Weak",
                &["hardijanunz"],
            ),
            (
                "Case=Acc|Gender=Fem|Number=Plur|Strength=Weak",
                &["hardijōnunz"],
            ),
            (
                "Case=Acc|Gender=Neut|Number=Plur|Strength=Weak",
                &["hardijōnō"],
            ),
            (
                "Case=Gen|Gender=Masc|Number=Plur|Strength=Weak",
                &["hardijanǫ̂"],
            ),
            (
                "Case=Gen|Gender=Fem|Number=Plur|Strength=Weak",
                &["hardijōnǫ̂"],
            ),
            (
                "Case=Gen|Gender=Neut|Number=Plur|Strength=Weak",
                &["hardijanǫ̂"],
            ),
            (
                "Case=Dat|Gender=Masc|Number=Plur|Strength=Weak",
                &["hardijammaz"],
            ),
            (
                "Case=Dat|Gender=Fem|Number=Plur|Strength=Weak",
                &["hardijōmaz"],
            ),
            (
                "Case=Dat|Gender=Neut|Number=Plur|Strength=Weak",
                &["hardijammaz"],
            ),
            (
                "Case=Ins|Gender=Masc|Number=Plur|Strength=Weak",
                &["hardijammiz"],
            ),
            (
                "Case=Ins|Gender=Fem|Number=Plur|Strength=Weak",
                &["hardijōmiz"],
            ),
            (
                "Case=Ins|Gender=Neut|Number=Plur|Strength=Weak",
                &["hardijammiz"],
            ),
            ("Degree=Cmp", &["hardizô"]),
            ("Degree=Sup", &["hardistaz"]),
        ],
        "adj.u (harduz)",
    );

    // 6. adj.n: alþizô (full 30-slot weak table) and flaizô.
    // Sources:
    // - wiktionary:Reconstruction:Proto-Germanic/alþizô ({{gem-decl-adj-n}})
    // - ProtoGermanicDictionary@6879580:ProtoGermanicDictionaryTests/AdjectiveInflectionServiceTests.swift:249-289 (flaizô)
    // - wiktionary:Reconstruction:Proto-Germanic/flaizô ({{gem-decl-adj-n}})
    let adj_n = morph.class("gem-pro", "adj.n").expect("adj.n");
    let alþ = build_adj_slot_forms(morph, adj_n, "alþizô");
    assert_full_paradigm(
        &alþ,
        &[
            (
                "Case=Nom|Gender=Masc|Number=Sing|Strength=Weak",
                &["alþizô"],
            ),
            ("Case=Nom|Gender=Fem|Number=Sing|Strength=Weak", &["alþizǭ"]),
            (
                "Case=Nom|Gender=Neut|Number=Sing|Strength=Weak",
                &["alþizô"],
            ),
            (
                "Case=Acc|Gender=Masc|Number=Sing|Strength=Weak",
                &["alþizanų"],
            ),
            (
                "Case=Acc|Gender=Fem|Number=Sing|Strength=Weak",
                &["alþizōnų"],
            ),
            (
                "Case=Acc|Gender=Neut|Number=Sing|Strength=Weak",
                &["alþizô"],
            ),
            (
                "Case=Gen|Gender=Masc|Number=Sing|Strength=Weak",
                &["alþiziniz"],
            ),
            (
                "Case=Gen|Gender=Fem|Number=Sing|Strength=Weak",
                &["alþizōniz"],
            ),
            (
                "Case=Gen|Gender=Neut|Number=Sing|Strength=Weak",
                &["alþiziniz"],
            ),
            (
                "Case=Dat|Gender=Masc|Number=Sing|Strength=Weak",
                &["alþizini"],
            ),
            (
                "Case=Dat|Gender=Fem|Number=Sing|Strength=Weak",
                &["alþizōni"],
            ),
            (
                "Case=Dat|Gender=Neut|Number=Sing|Strength=Weak",
                &["alþizini"],
            ),
            (
                "Case=Ins|Gender=Masc|Number=Sing|Strength=Weak",
                &["alþizinē"],
            ),
            (
                "Case=Ins|Gender=Fem|Number=Sing|Strength=Weak",
                &["alþizōnē"],
            ),
            (
                "Case=Ins|Gender=Neut|Number=Sing|Strength=Weak",
                &["alþizinē"],
            ),
            (
                "Case=Nom|Gender=Masc|Number=Plur|Strength=Weak",
                &["alþizaniz"],
            ),
            (
                "Case=Nom|Gender=Fem|Number=Plur|Strength=Weak",
                &["alþizōniz"],
            ),
            (
                "Case=Nom|Gender=Neut|Number=Plur|Strength=Weak",
                &["alþizōnō"],
            ),
            (
                "Case=Acc|Gender=Masc|Number=Plur|Strength=Weak",
                &["alþizanunz"],
            ),
            (
                "Case=Acc|Gender=Fem|Number=Plur|Strength=Weak",
                &["alþizōnunz"],
            ),
            (
                "Case=Acc|Gender=Neut|Number=Plur|Strength=Weak",
                &["alþizōnō"],
            ),
            (
                "Case=Gen|Gender=Masc|Number=Plur|Strength=Weak",
                &["alþizanǫ̂"],
            ),
            (
                "Case=Gen|Gender=Fem|Number=Plur|Strength=Weak",
                &["alþizōnǫ̂"],
            ),
            (
                "Case=Gen|Gender=Neut|Number=Plur|Strength=Weak",
                &["alþizanǫ̂"],
            ),
            (
                "Case=Dat|Gender=Masc|Number=Plur|Strength=Weak",
                &["alþizammaz"],
            ),
            (
                "Case=Dat|Gender=Fem|Number=Plur|Strength=Weak",
                &["alþizōmaz"],
            ),
            (
                "Case=Dat|Gender=Neut|Number=Plur|Strength=Weak",
                &["alþizammaz"],
            ),
            (
                "Case=Ins|Gender=Masc|Number=Plur|Strength=Weak",
                &["alþizammiz"],
            ),
            (
                "Case=Ins|Gender=Fem|Number=Plur|Strength=Weak",
                &["alþizōmiz"],
            ),
            (
                "Case=Ins|Gender=Neut|Number=Plur|Strength=Weak",
                &["alþizammiz"],
            ),
        ],
        "adj.n (alþizô)",
    );
    let flaiz = build_adj_slot_forms(morph, adj_n, "flaizô");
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

    // 7. adj.in: ufumô (full 30-slot weak table; NFC feminine į̄) and aftumô.
    // Sources:
    // - ProtoGermanicDictionary@6879580:ProtoGermanicDictionaryTests/AdjectiveInflectionServiceTests.swift:291-328
    // - wiktionary:Reconstruction:Proto-Germanic/ufumô ({{gem-decl-adj-anin}})
    // - wiktionary:Reconstruction:Proto-Germanic/aftumô ({{gem-decl-adj-anin}})
    let adj_in = morph.class("gem-pro", "adj.in").expect("adj.in");
    let ufum = build_adj_slot_forms(morph, adj_in, "ufumô");
    assert_full_paradigm(
        &ufum,
        &[
            ("Case=Nom|Gender=Masc|Number=Sing|Strength=Weak", &["ufumô"]),
            ("Case=Nom|Gender=Fem|Number=Sing|Strength=Weak", &["ufumį̄"]),
            ("Case=Nom|Gender=Neut|Number=Sing|Strength=Weak", &["ufumô"]),
            (
                "Case=Acc|Gender=Masc|Number=Sing|Strength=Weak",
                &["ufumanų"],
            ),
            (
                "Case=Acc|Gender=Fem|Number=Sing|Strength=Weak",
                &["ufumīnų"],
            ),
            ("Case=Acc|Gender=Neut|Number=Sing|Strength=Weak", &["ufumô"]),
            (
                "Case=Gen|Gender=Masc|Number=Sing|Strength=Weak",
                &["ufuminiz"],
            ),
            (
                "Case=Gen|Gender=Fem|Number=Sing|Strength=Weak",
                &["ufumīniz"],
            ),
            (
                "Case=Gen|Gender=Neut|Number=Sing|Strength=Weak",
                &["ufuminiz"],
            ),
            (
                "Case=Dat|Gender=Masc|Number=Sing|Strength=Weak",
                &["ufumini"],
            ),
            (
                "Case=Dat|Gender=Fem|Number=Sing|Strength=Weak",
                &["ufumīni"],
            ),
            (
                "Case=Dat|Gender=Neut|Number=Sing|Strength=Weak",
                &["ufumini"],
            ),
            (
                "Case=Ins|Gender=Masc|Number=Sing|Strength=Weak",
                &["ufuminē"],
            ),
            (
                "Case=Ins|Gender=Fem|Number=Sing|Strength=Weak",
                &["ufumīnē"],
            ),
            (
                "Case=Ins|Gender=Neut|Number=Sing|Strength=Weak",
                &["ufuminē"],
            ),
            (
                "Case=Nom|Gender=Masc|Number=Plur|Strength=Weak",
                &["ufumaniz"],
            ),
            (
                "Case=Nom|Gender=Fem|Number=Plur|Strength=Weak",
                &["ufumīniz"],
            ),
            (
                "Case=Nom|Gender=Neut|Number=Plur|Strength=Weak",
                &["ufumōnō"],
            ),
            (
                "Case=Acc|Gender=Masc|Number=Plur|Strength=Weak",
                &["ufumanunz"],
            ),
            (
                "Case=Acc|Gender=Fem|Number=Plur|Strength=Weak",
                &["ufumīnunz"],
            ),
            (
                "Case=Acc|Gender=Neut|Number=Plur|Strength=Weak",
                &["ufumōnō"],
            ),
            (
                "Case=Gen|Gender=Masc|Number=Plur|Strength=Weak",
                &["ufumanǫ̂"],
            ),
            (
                "Case=Gen|Gender=Fem|Number=Plur|Strength=Weak",
                &["ufumīnǫ̂"],
            ),
            (
                "Case=Gen|Gender=Neut|Number=Plur|Strength=Weak",
                &["ufumanǫ̂"],
            ),
            (
                "Case=Dat|Gender=Masc|Number=Plur|Strength=Weak",
                &["ufumammaz"],
            ),
            (
                "Case=Dat|Gender=Fem|Number=Plur|Strength=Weak",
                &["ufumīmaz"],
            ),
            (
                "Case=Dat|Gender=Neut|Number=Plur|Strength=Weak",
                &["ufumammaz"],
            ),
            (
                "Case=Ins|Gender=Masc|Number=Plur|Strength=Weak",
                &["ufumammiz"],
            ),
            (
                "Case=Ins|Gender=Fem|Number=Plur|Strength=Weak",
                &["ufumīmiz"],
            ),
            (
                "Case=Ins|Gender=Neut|Number=Plur|Strength=Weak",
                &["ufumammiz"],
            ),
        ],
        "adj.in (ufumô)",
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
