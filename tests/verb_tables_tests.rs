use wurda_morphology::tablepack::encode_table_pack;
use wurda_morphology::{
    ClassInfo, LanguageTable, Morphology, PartOfSpeech, RuleAction, RuleMode, StemRule,
    TablePackPayload,
};

fn strip_stem<'a>(lemma: &'a str, stem: &StemRule) -> &'a str {
    match stem {
        StemRule::Strip { strip } => lemma
            .strip_suffix(strip.as_str())
            .expect("lemma must match stem.strip"),
        other => panic!("unexpected weak verb stem rule {other:?}"),
    }
}

fn select_principal_part<'a>(stems: &'a [&'a str], slot: &str) -> &'a str {
    match stems.len() {
        1 => stems[0],
        4 => {
            if slot == "VerbForm=Inf" || slot.contains("Tense=Pres") {
                stems[0]
            } else if slot == "Tense=Past|VerbForm=Part" {
                stems[3]
            } else if slot.contains("Mood=Ind")
                && slot.contains("Number=Sing")
                && slot.contains("Tense=Past")
            {
                stems[1]
            } else {
                stems[2]
            }
        }
        3 => {
            if slot == "VerbForm=Inf"
                || slot == "Tense=Pres|VerbForm=Part"
                || (slot.contains("Mood=Sub") && slot.contains("Tense=Pres"))
                || (slot.contains("Mood=Ind")
                    && slot.contains("Tense=Pres")
                    && !slot.contains("Number=Sing"))
            {
                stems[0]
            } else if slot.contains("Mood=Ind")
                && slot.contains("Number=Sing")
                && slot.contains("Tense=Pres")
            {
                stems[1]
            } else {
                stems[2]
            }
        }
        other => panic!("unexpected principal part count {other}"),
    }
}

/// Temporary SF-372 stand-in helper simulating principal-part selection, stem extraction,
/// ending concatenation, and declared verb junction rules (`gem.raise-e-verb`, `gem.raise-eu`,
/// `gem.sievers-ij`, `gem.vocalize-ji`, `gem.wk1-*`, and `gem.past2s-*`).
/// Limitations of this temporary stand-in: it hardcodes rule matching by rule ID (`rfind` for
/// `gem.raise-e-verb`/`gem.raise-eu` and first-match `find` with hardcoded `@C`/`""`/`#`/`d`/`[sþ]`
/// context checks, panicking on any other context). Every rule applied here must be `RuleMode::Replace`.
/// All reference paradigms below must be re-run through `Morphology::generate()` in SF-374.
fn build_verb_slot_forms(
    morph: &Morphology,
    class: &ClassInfo,
    lemma: &str,
    principal_parts: &[&str],
) -> Vec<(String, Vec<String>)> {
    let rules = morph.rules("gem-pro").expect("gem-pro rules");
    let rule_classes = morph.rule_classes("gem-pro").expect("gem-pro rule_classes");
    let c_class = rule_classes.get("C").expect("@C rule class");

    let owned_stems: Vec<&str> = match &class.stem {
        StemRule::Strip { .. } => {
            assert!(principal_parts.is_empty());
            vec![strip_stem(lemma, &class.stem)]
        }
        StemRule::PrincipalParts { count } => {
            assert_eq!(principal_parts.len(), usize::from(*count));
            principal_parts.to_vec()
        }
        other => panic!("cannot build slots for {other:?}"),
    };

    class
        .slots
        .iter()
        .map(|cs| {
            let slot_str = cs.slot.to_string();
            let stem = select_principal_part(&owned_stems, &slot_str);
            assert!(!cs.endings.is_empty());
            let mut forms = Vec::new();
            for ending in &cs.endings {
                let mut joined = format!("{stem}+{}", ending.text);
                for rule_id in &class.rules {
                    let rule = rules
                        .iter()
                        .find(|r| r.id == *rule_id)
                        .expect("declared rule must exist");
                    assert_eq!(
                        rule.mode,
                        RuleMode::Replace,
                        "stand-in helper only executes RuleMode::Replace rules cleanly ({})",
                        rule.id
                    );
                    let RuleAction::Replace { replace } = &rule.action;
                    match rule.id.as_str() {
                        "gem.raise-e-verb" | "gem.raise-eu" => {
                            if let Some(pos) = joined.rfind(&rule.match_pattern) {
                                let tail = &joined[pos + rule.match_pattern.len()..];
                                let after_consonants: String = tail
                                    .chars()
                                    .filter(|c| *c != '+')
                                    .skip_while(|ch| {
                                        let mut buf = [0u8; 4];
                                        let s: &str = ch.encode_utf8(&mut buf);
                                        c_class.iter().any(|c| c == s)
                                    })
                                    .collect();
                                if after_consonants
                                    .chars()
                                    .next()
                                    .is_some_and(|c| matches!(c, 'i' | 'ī' | 'j'))
                                {
                                    joined.replace_range(
                                        pos..pos + rule.match_pattern.len(),
                                        replace,
                                    );
                                }
                            }
                        }
                        _ => {
                            if let Some(pos) = joined.find(&rule.match_pattern) {
                                let lc_ok = if rule.left_context == "@C" {
                                    joined[..pos].chars().next_back().is_some_and(|ch| {
                                        let mut buf = [0u8; 4];
                                        let s: &str = ch.encode_utf8(&mut buf);
                                        c_class.iter().any(|c| c == s)
                                    })
                                } else {
                                    true
                                };
                                let after = &joined[pos + rule.match_pattern.len()..];
                                let rc_ok = match rule.right_context.as_str() {
                                    "" => true,
                                    "#" => after.is_empty(),
                                    "d" => after.starts_with('d'),
                                    "[sþ]" => {
                                        after.chars().next().is_some_and(|c| c == 's' || c == 'þ')
                                    }
                                    other => panic!("unexpected right_context {other}"),
                                };
                                if lc_ok && rc_ok {
                                    joined.replace_range(
                                        pos..pos + rule.match_pattern.len(),
                                        replace,
                                    );
                                }
                            }
                        }
                    }
                }
                forms.push(joined.replace('+', ""));
            }
            (slot_str, forms)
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
fn all_seventeen_verb_classes_load_from_builtin_and_runtime_pack() {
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

    let verb_classes: Vec<&ClassInfo> = runtime
        .classes("gem-pro")
        .expect("classes")
        .iter()
        .filter(|c| c.pos == PartOfSpeech::Verb)
        .collect();
    assert_eq!(verb_classes.len(), 17);

    let full_slots: Vec<String> = runtime
        .tags()
        .slot_order
        .get(&PartOfSpeech::Verb)
        .expect("VERB slot_order")
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(full_slots.len(), 51);

    for class in &verb_classes {
        let actual: Vec<String> = class.slots.iter().map(|s| s.slot.to_string()).collect();
        match class.id.as_str() {
            "verb.st.1" | "verb.st.2" | "verb.st.3" | "verb.st.4" | "verb.st.5" | "verb.st.6"
            | "verb.st.7" | "verb.st-j.5" | "verb.st-j.6" | "verb.st-j.7" | "verb.wk.1"
            | "verb.wk.2" => {
                assert_eq!(actual, full_slots, "slot mismatch in {}", class.id);
            }
            "verb.wk.3" => assert_eq!(actual.len(), 37),
            "verb.wk.3-j" => assert_eq!(actual.len(), 40),
            "verb.wk.4" => assert_eq!(actual.len(), 39),
            "verb.pp" => assert_eq!(actual.len(), 35),
            "verb.irreg" => {
                assert_eq!(class.stem, StemRule::FullOverride);
                assert!(actual.is_empty());
            }
            other => panic!("unexpected verb class {other}"),
        }
        assert!(!class.source.is_empty());
    }

    let st7 = runtime.class("gem-pro", "verb.st.7").expect("verb.st.7");
    assert_eq!(st7.subclasses, vec!["7a", "7b", "7c", "7d", "7e"]);

    assert!(
        runtime.accepted("gem-pro").expect("accepted").is_empty(),
        "accepted.toml must remain empty until signed by a human reviewer"
    );

    let rules = runtime.rules("gem-pro").expect("rules");
    assert_eq!(rules.len(), 20);
    let raise_e_verb = rules
        .iter()
        .find(|r| r.id == "gem.raise-e-verb")
        .expect("gem.raise-e-verb");
    assert_eq!(raise_e_verb.match_pattern, "e");
    assert_eq!(raise_e_verb.right_context, "@C* [iīj]");
    assert_eq!(raise_e_verb.mode, RuleMode::Replace);
    assert_eq!(raise_e_verb.examples, vec!["birizi", "biridi", "birid"]);
    let raise_eu = rules
        .iter()
        .find(|r| r.id == "gem.raise-eu")
        .expect("gem.raise-eu");
    assert_eq!(raise_eu.match_pattern, "eu");
    assert_eq!(raise_eu.right_context, "@C* [iīj]");
    assert_eq!(raise_eu.mode, RuleMode::Replace);
    assert_eq!(raise_eu.examples, vec!["biudizi", "biudidi", "biudid"]);
    for id in [
        "gem.wk1-long-i-cons",
        "gem.wk1-long-i-end",
        "gem.wk1-short-i-past",
        "gem.past2s-labiovelar-gw",
        "gem.past2s-labiovelar-kw",
        "gem.past2s-labiovelar-hw",
        "gem.past2s-cluster-sk",
        "gem.past2s-cluster-st",
        "gem.past2s-dental-d",
        "gem.past2s-dental-t",
        "gem.past2s-dental-th",
        "gem.past2s-velar-g",
        "gem.past2s-velar-k",
        "gem.past2s-labial-b",
        "gem.past2s-labial-p",
    ] {
        let r = rules
            .iter()
            .find(|r| r.id == id)
            .unwrap_or_else(|| panic!("missing rule {id}"));
        assert_eq!(r.mode, RuleMode::Replace);
        assert!(!r.examples.is_empty());
    }
}

#[test]
fn verb_classes_match_reference_paradigms() {
    let morph = Morphology::builtin();

    // To be re-run through Morphology::generate() in SF-374.

    // Class verb.st.1: bītaną
    // Source: wiktionary:Reconstruction:Proto-Germanic/bītaną
    let cls_bitana = morph.class("gem-pro", "verb.st.1").expect("verb.st.1");
    let forms_bitana =
        build_verb_slot_forms(morph, cls_bitana, "bītaną", &["bīt", "bait", "bit", "bit"]);
    assert_full_paradigm(
        &forms_bitana,
        &[
            ("VerbForm=Inf", &["bītaną"]),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bītō"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bītizi"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bītidi"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bītōz"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bītadiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bītamaz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bītid"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bītandi"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bītaų"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bītaiz"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bītai"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bītaiw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bītaidiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bītaim"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bītaid"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bītain"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bīt"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bītadau"],
            ),
            (
                "Mood=Imp|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bītadiz"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bītid"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bītandau"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bait"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["baist"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bait"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bitū"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bitudiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bitum"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bitud"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bitun"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bitį̄"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bitīz"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bitī"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bitīw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bitīdiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bitīm"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bitīd"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bitīn"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["bītai"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["bītazai"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["bītadai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["bītandai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["bītandai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["bītandai"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["bītaizau"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["bītaidau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["bītaindau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["bītaindau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["bītaindau"],
            ),
            ("Tense=Pres|VerbForm=Part", &["bītandz"]),
            ("Tense=Past|VerbForm=Part", &["bitanaz"]),
        ],
        "verb.st.1 (bītaną)",
    );

    // Class verb.st.2: beudaną
    // Source: wiktionary:Reconstruction:Proto-Germanic/beudaną
    let cls_beudana = morph.class("gem-pro", "verb.st.2").expect("verb.st.2");
    let forms_beudana = build_verb_slot_forms(
        morph,
        cls_beudana,
        "beudaną",
        &["beud", "baud", "bud", "bud"],
    );
    assert_full_paradigm(
        &forms_beudana,
        &[
            ("VerbForm=Inf", &["beudaną"]),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["beudō"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["biudizi"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["biudidi"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["beudōz"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["beudadiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["beudamaz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["biudid"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["beudandi"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["beudaų"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["beudaiz"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["beudai"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["beudaiw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["beudaidiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["beudaim"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["beudaid"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["beudain"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["beud"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["beudadau"],
            ),
            (
                "Mood=Imp|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["beudadiz"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["biudid"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["beudandau"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["baud"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["baust"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["baud"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["budū"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bududiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["budum"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["budud"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["budun"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["budį̄"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["budīz"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["budī"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["budīw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["budīdiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["budīm"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["budīd"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["budīn"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["beudai"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["beudazai"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["beudadai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["beudandai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["beudandai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["beudandai"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["beudaizau"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["beudaidau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["beudaindau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["beudaindau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["beudaindau"],
            ),
            ("Tense=Pres|VerbForm=Part", &["beudandz"]),
            ("Tense=Past|VerbForm=Part", &["budanaz"]),
        ],
        "verb.st.2 (beudaną)",
    );

    // Class verb.st.3: belganą
    // Source: wiktionary:Reconstruction:Proto-Germanic/belganą
    let cls_belgana = morph.class("gem-pro", "verb.st.3").expect("verb.st.3");
    let forms_belgana = build_verb_slot_forms(
        morph,
        cls_belgana,
        "belganą",
        &["belg", "balg", "bulg", "bulg"],
    );
    assert_full_paradigm(
        &forms_belgana,
        &[
            ("VerbForm=Inf", &["belganą"]),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["belgō"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bilgizi"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bilgidi"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["belgōz"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["belgadiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["belgamaz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bilgid"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["belgandi"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["belgaų"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["belgaiz"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["belgai"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["belgaiw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["belgaidiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["belgaim"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["belgaid"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["belgain"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["belg"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["belgadau"],
            ),
            (
                "Mood=Imp|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["belgadiz"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bilgid"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["belgandau"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["balg"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["balht"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["balg"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bulgū"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bulgudiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bulgum"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bulgud"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bulgun"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bulgį̄"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bulgīz"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bulgī"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bulgīw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bulgīdiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bulgīm"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bulgīd"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bulgīn"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["belgai"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["belgazai"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["belgadai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["belgandai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["belgandai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["belgandai"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["belgaizau"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["belgaidau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["belgaindau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["belgaindau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["belgaindau"],
            ),
            ("Tense=Pres|VerbForm=Part", &["belgandz"]),
            ("Tense=Past|VerbForm=Part", &["bulganaz"]),
        ],
        "verb.st.3 (belganą)",
    );

    // Class verb.st.4: beraną
    // Source: wiktionary:Reconstruction:Proto-Germanic/beraną
    let cls_berana = morph.class("gem-pro", "verb.st.4").expect("verb.st.4");
    let forms_berana =
        build_verb_slot_forms(morph, cls_berana, "beraną", &["ber", "bar", "bēr", "bur"]);
    assert_full_paradigm(
        &forms_berana,
        &[
            ("VerbForm=Inf", &["beraną"]),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["berō"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["birizi"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["biridi"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["berōz"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["beradiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["beramaz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["birid"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["berandi"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["beraų"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["beraiz"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["berai"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["beraiw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["beraidiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["beraim"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["beraid"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["berain"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["ber"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["beradau"],
            ),
            (
                "Mood=Imp|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["beradiz"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["birid"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["berandau"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bar"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bart"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bar"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bērū"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bērudiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bērum"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bērud"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bērun"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bērį̄"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bērīz"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bērī"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bērīw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bērīdiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bērīm"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bērīd"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bērīn"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["berai"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["berazai"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["beradai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["berandai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["berandai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["berandai"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["beraizau"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["beraidau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["beraindau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["beraindau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["beraindau"],
            ),
            ("Tense=Pres|VerbForm=Part", &["berandz"]),
            ("Tense=Past|VerbForm=Part", &["buranaz"]),
        ],
        "verb.st.4 (beraną)",
    );

    // Class verb.st.5: gebaną
    // Source: wiktionary:Reconstruction:Proto-Germanic/gebaną
    let cls_gebana = morph.class("gem-pro", "verb.st.5").expect("verb.st.5");
    let forms_gebana =
        build_verb_slot_forms(morph, cls_gebana, "gebaną", &["geb", "gab", "gēb", "geb"]);
    assert_full_paradigm(
        &forms_gebana,
        &[
            ("VerbForm=Inf", &["gebaną"]),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gebō"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gibizi"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gibidi"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gebōz"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gebadiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gebamaz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gibid"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gebandi"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gebaų"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gebaiz"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gebai"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gebaiw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gebaidiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gebaim"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gebaid"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gebain"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["geb"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gebadau"],
            ),
            (
                "Mood=Imp|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gebadiz"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gibid"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gebandau"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gab"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gaft"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gab"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gēbū"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gēbudiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gēbum"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gēbud"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gēbun"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gēbį̄"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gēbīz"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gēbī"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gēbīw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gēbīdiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gēbīm"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gēbīd"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gēbīn"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["gebai"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["gebazai"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["gebadai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["gebandai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["gebandai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["gebandai"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["gebaizau"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["gebaidau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["gebaindau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["gebaindau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["gebaindau"],
            ),
            ("Tense=Pres|VerbForm=Part", &["gebandz"]),
            ("Tense=Past|VerbForm=Part", &["gebanaz"]),
        ],
        "verb.st.5 (gebaną)",
    );

    // Class verb.st.6: slahaną
    // Source: wiktionary:Reconstruction:Proto-Germanic/slahaną
    let cls_slahana = morph.class("gem-pro", "verb.st.6").expect("verb.st.6");
    let forms_slahana = build_verb_slot_forms(
        morph,
        cls_slahana,
        "slahaną",
        &["slah", "slōh", "slōg", "slag"],
    );
    assert_full_paradigm(
        &forms_slahana,
        &[
            ("VerbForm=Inf", &["slahaną"]),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["slahō"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["slahizi"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["slahidi"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["slahōz"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["slahadiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["slahamaz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["slahid"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["slahandi"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["slahaų"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["slahaiz"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["slahai"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["slahaiw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["slahaidiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["slahaim"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["slahaid"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["slahain"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["slah"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["slahadau"],
            ),
            (
                "Mood=Imp|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["slahadiz"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["slahid"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["slahandau"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["slōh"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["slōht"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["slōh"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["slōgū"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["slōgudiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["slōgum"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["slōgud"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["slōgun"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["slōgį̄"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["slōgīz"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["slōgī"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["slōgīw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["slōgīdiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["slōgīm"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["slōgīd"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["slōgīn"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["slahai"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["slahazai"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["slahadai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["slahandai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["slahandai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["slahandai"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["slahaizau"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["slahaidau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["slahaindau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["slahaindau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["slahaindau"],
            ),
            ("Tense=Pres|VerbForm=Part", &["slahandz"]),
            ("Tense=Past|VerbForm=Part", &["slaganaz"]),
        ],
        "verb.st.6 (slahaną)",
    );

    // Class verb.st.7: haitaną
    // Source: wiktionary:Reconstruction:Proto-Germanic/haitaną (subclass 7a)
    let cls_haitana = morph.class("gem-pro", "verb.st.7").expect("verb.st.7");
    let forms_haitana = build_verb_slot_forms(
        morph,
        cls_haitana,
        "haitaną",
        &["hait", "hehait", "hehait", "hait"],
    );
    assert_full_paradigm(
        &forms_haitana,
        &[
            ("VerbForm=Inf", &["haitaną"]),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["haitō"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["haitizi"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["haitidi"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["haitōz"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["haitadiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["haitamaz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["haitid"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["haitandi"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["haitaų"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["haitaiz"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["haitai"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["haitaiw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["haitaidiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["haitaim"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["haitaid"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["haitain"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["hait"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["haitadau"],
            ),
            (
                "Mood=Imp|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["haitadiz"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["haitid"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["haitandau"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hehait"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hehaist"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hehait"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hehaitū"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hehaitudiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hehaitum"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hehaitud"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hehaitun"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hehaitį̄"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hehaitīz"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hehaitī"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hehaitīw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hehaitīdiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hehaitīm"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hehaitīd"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hehaitīn"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["haitai"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["haitazai"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["haitadai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["haitandai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["haitandai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["haitandai"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["haitaizau"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["haitaidau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["haitaindau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["haitaindau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["haitaindau"],
            ),
            ("Tense=Pres|VerbForm=Part", &["haitandz"]),
            ("Tense=Past|VerbForm=Part", &["haitanaz"]),
        ],
        "verb.st.7 (haitaną)",
    );

    // Class verb.st-j.5: bidjaną
    // Source: wiktionary:Reconstruction:Proto-Germanic/bidjaną
    let cls_bidjana = morph.class("gem-pro", "verb.st-j.5").expect("verb.st-j.5");
    let forms_bidjana = build_verb_slot_forms(
        morph,
        cls_bidjana,
        "bidjaną",
        &["bidj", "bad", "bēd", "bed"],
    );
    assert_full_paradigm(
        &forms_bidjana,
        &[
            ("VerbForm=Inf", &["bidjaną"]),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bidjō"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bidisi"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bidiþi"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bidjōs"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bidjaþiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bidjamaz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bidiþ"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bidjanþi"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bidjaų"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bidjais"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bidjai"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bidjaiw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bidjaiþiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bidjaim"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bidjaiþ"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bidjain"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bidi"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bidjaþau"],
            ),
            (
                "Mood=Imp|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bidjaþiz"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bidiþ"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["bidjanþau"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bad"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bast"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bad"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bēdū"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bēdudiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bēdum"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bēdud"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bēdun"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bēdį̄"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bēdīz"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bēdī"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bēdīw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bēdīdiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bēdīm"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bēdīd"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["bēdīn"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["bidjai"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["bidjasai"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["bidjaþai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["bidjanþai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["bidjanþai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["bidjanþai"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["bidjaisau"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["bidjaiþau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["bidjainþau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["bidjainþau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["bidjainþau"],
            ),
            ("Tense=Pres|VerbForm=Part", &["bidjandz"]),
            ("Tense=Past|VerbForm=Part", &["bedanaz"]),
        ],
        "verb.st-j.5 (bidjaną)",
    );

    // Class verb.st-j.6: gaskapjaną
    // Source: wiktionary:Reconstruction:Proto-Germanic/gaskapjaną
    let cls_gaskapjana = morph.class("gem-pro", "verb.st-j.6").expect("verb.st-j.6");
    let forms_gaskapjana = build_verb_slot_forms(
        morph,
        cls_gaskapjana,
        "gaskapjaną",
        &["gaskapj", "gaskōp", "gaskōp", "gaskap"],
    );
    assert_full_paradigm(
        &forms_gaskapjana,
        &[
            ("VerbForm=Inf", &["gaskapjaną"]),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gaskapjō"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gaskapisi"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gaskapiþi"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gaskapjōs"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gaskapjaþiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gaskapjamaz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gaskapiþ"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gaskapjanþi"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gaskapjaų"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gaskapjais"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gaskapjai"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gaskapjaiw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gaskapjaiþiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gaskapjaim"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gaskapjaiþ"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gaskapjain"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gaskapi"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gaskapjaþau"],
            ),
            (
                "Mood=Imp|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gaskapjaþiz"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gaskapiþ"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["gaskapjanþau"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gaskōp"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gaskōft"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gaskōp"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gaskōpū"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gaskōpudiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gaskōpum"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gaskōpud"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gaskōpun"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gaskōpį̄"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gaskōpīz"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gaskōpī"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gaskōpīw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gaskōpīdiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gaskōpīm"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gaskōpīd"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["gaskōpīn"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["gaskapjai"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["gaskapjasai"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["gaskapjaþai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["gaskapjanþai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["gaskapjanþai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["gaskapjanþai"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["gaskapjaisau"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["gaskapjaiþau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["gaskapjainþau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["gaskapjainþau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["gaskapjainþau"],
            ),
            ("Tense=Pres|VerbForm=Part", &["gaskapjandz"]),
            ("Tense=Past|VerbForm=Part", &["gaskapanaz"]),
        ],
        "verb.st-j.6 (gaskapjaną)",
    );

    // Class verb.st-j.7: arjaną
    // Source: wiktionary:Reconstruction:Proto-Germanic/arjaną
    let cls_arjana = morph.class("gem-pro", "verb.st-j.7").expect("verb.st-j.7");
    let forms_arjana =
        build_verb_slot_forms(morph, cls_arjana, "arjaną", &["arj", "ear", "ear", "ar"]);
    assert_full_paradigm(
        &forms_arjana,
        &[
            ("VerbForm=Inf", &["arjaną"]),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["arjō"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["arisi"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["ariþi"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["arjōs"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["arjaþiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["arjamaz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["ariþ"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["arjanþi"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["arjaų"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["arjais"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["arjai"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["arjaiw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["arjaiþiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["arjaim"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["arjaiþ"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["arjain"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["ari"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["arjaþau"],
            ),
            (
                "Mood=Imp|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["arjaþiz"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["ariþ"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["arjanþau"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["ear"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["eart"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["ear"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["earū"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["earudiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["earum"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["earud"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["earun"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["earį̄"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["earīz"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["earī"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["earīw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["earīdiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["earīm"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["earīd"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["earīn"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["arjai"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["arjasai"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["arjaþai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["arjanþai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["arjanþai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["arjanþai"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["arjaisau"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["arjaiþau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["arjainþau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["arjainþau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["arjainþau"],
            ),
            ("Tense=Pres|VerbForm=Part", &["arjandz"]),
            ("Tense=Past|VerbForm=Part", &["aranaz"]),
        ],
        "verb.st-j.7 (arjaną)",
    );

    // Class verb.wk.1: abnijaną
    // Source: wiktionary:Reconstruction:Proto-Germanic/abnijaną (heavy -ijaną)
    let cls_abnijana = morph.class("gem-pro", "verb.wk.1").expect("verb.wk.1");
    let forms_abnijana = build_verb_slot_forms(morph, cls_abnijana, "abnijaną", &[]);
    assert_full_paradigm(
        &forms_abnijana,
        &[
            ("VerbForm=Inf", &["abnijaną"]),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["abnijō"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["abnīsi"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["abnīþi"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["abnijōs"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["abnijaþiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["abnijamaz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["abnīþ"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["abnijanþi"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["abnijaų"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["abnijais"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["abnijai"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["abnijaiw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["abnijaiþiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["abnijaim"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["abnijaiþ"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["abnijain"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["abnī"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["abnijaþau"],
            ),
            (
                "Mood=Imp|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["abnijaþiz"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["abnīþ"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["abnijanþau"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["abnidǭ"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["abnidēz"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["abnidē"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["abnidēdū"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["abnidēdudiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["abnidēdum"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["abnidēdud"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["abnidēdun"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["abnidēdį̄"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["abnidēdīz"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["abnidēdī"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["abnidēdīw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["abnidēdīdiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["abnidēdīm"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["abnidēdīd"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["abnidēdīn"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["abnijai"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["abnijasai"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["abnijaþai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["abnijanþai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["abnijanþai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["abnijanþai"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["abnijaisau"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["abnijaiþau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["abnijainþau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["abnijainþau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["abnijainþau"],
            ),
            ("Tense=Pres|VerbForm=Part", &["abnijandz"]),
            ("Tense=Past|VerbForm=Part", &["abnidaz"]),
        ],
        "verb.wk.1 (abnijaną)",
    );

    // Class verb.wk.2: salbōną
    // Source: wiktionary:Reconstruction:Proto-Germanic/salbōną
    let cls_salbona = morph.class("gem-pro", "verb.wk.2").expect("verb.wk.2");
    let forms_salbona = build_verb_slot_forms(morph, cls_salbona, "salbōną", &[]);
    assert_full_paradigm(
        &forms_salbona,
        &[
            ("VerbForm=Inf", &["salbōną"]),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["salbō"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["salbōsi"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["salbōþi"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["salbōs"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["salbōþiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["salbōmaz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["salbōþ"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["salbōnþi"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["salbǭ"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["salbōs"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["salbō"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["salbōw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["salbōþiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["salbōm"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["salbōþ"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["salbōn"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["salbō"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["salbōþau"],
            ),
            (
                "Mood=Imp|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["salbōþiz"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["salbōþ"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["salbōnþau"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["salbōdǭ"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["salbōdēz"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["salbōdē"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["salbōdēdū"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["salbōdēdudiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["salbōdēdum"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["salbōdēdud"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["salbōdēdun"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["salbōdēdį̄"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["salbōdēdīz"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["salbōdēdī"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["salbōdēdīw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["salbōdēdīdiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["salbōdēdīm"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["salbōdēdīd"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["salbōdēdīn"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["salbōi"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["salbōsai"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["salbōþai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["salbōnþai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["salbōnþai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["salbōnþai"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["salbōsau"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["salbōþau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["salbōnþau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["salbōnþau"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["salbōnþau"],
            ),
            ("Tense=Pres|VerbForm=Part", &["salbōndz"]),
            ("Tense=Past|VerbForm=Part", &["salbōdaz"]),
        ],
        "verb.wk.2 (salbōną)",
    );

    // Class verb.wk.3: aināną
    // Source: wiktionary:Reconstruction:Proto-Germanic/aināną
    let cls_ainana = morph.class("gem-pro", "verb.wk.3").expect("verb.wk.3");
    let forms_ainana = build_verb_slot_forms(morph, cls_ainana, "aināną", &[]);
    assert_full_paradigm(
        &forms_ainana,
        &[
            ("VerbForm=Inf", &["aināną"]),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["ainō"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["ainaisi"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["ainaiþi"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["ainōs"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["aināþiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["aināmaz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["ainaiþ"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["ainānþi"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["ainai"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["aināþau"],
            ),
            (
                "Mood=Imp|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["aināþiz"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["ainaiþ"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["ainānþau"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["ainadǭ"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["ainadēz"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["ainadē"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["ainadēdū"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["ainadēdudiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["ainadēdum"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["ainadēdud"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["ainadēdun"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["ainadēdį̄"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["ainadēdīz"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["ainadēdī"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["ainadēdīw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["ainadēdīdiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["ainadēdīm"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["ainadēdīd"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["ainadēdīn"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["aināsai"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["aināþai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["ainānþai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["ainānþai"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass",
                &["ainānþai"],
            ),
            ("Tense=Pres|VerbForm=Part", &["aināndz"]),
            ("Tense=Past|VerbForm=Part", &["ainadaz"]),
        ],
        "verb.wk.3 (aināną)",
    );

    // Class verb.wk.3-j: hugjaną
    // Source: wiktionary:Reconstruction:Proto-Germanic/hugjaną
    let cls_hugjana = morph.class("gem-pro", "verb.wk.3-j").expect("verb.wk.3-j");
    let forms_hugjana = build_verb_slot_forms(morph, cls_hugjana, "hugjaną", &[]);
    assert_full_paradigm(
        &forms_hugjana,
        &[
            ("VerbForm=Inf", &["hugjaną"]),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["hugjō"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["hugaisi"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["hugaiþi"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["hugjōs"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["hugjaþiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["hugjamaz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["hugaiþ"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["hugjanþi"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["hugjaų"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["hugjais"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["hugjai"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["hugjaiw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["hugjaiþiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["hugjaim"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["hugjaiþ"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["hugjain"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["hugai"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["hugjaþau"],
            ),
            (
                "Mood=Imp|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["hugjaþiz"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["hugaiþ"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["hugjanþau"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hugdǭ"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hugdēz"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hugdē"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hugdēdū"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hugdēdudiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hugdēdum"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hugdēdud"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hugdēdun"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hugdēdį̄"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hugdēdīz"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hugdēdī"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hugdēdīw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hugdēdīdiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hugdēdīm"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hugdēdīd"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["hugdēdīn"],
            ),
            ("Tense=Pres|VerbForm=Part", &["hugjandz"]),
            ("Tense=Past|VerbForm=Part", &["hugdaz"]),
        ],
        "verb.wk.3-j (hugjaną)",
    );

    // Class verb.wk.4: fullnaną
    // Source: wiktionary:Reconstruction:Proto-Germanic/fullnaną
    let cls_fullnana = morph.class("gem-pro", "verb.wk.4").expect("verb.wk.4");
    let forms_fullnana = build_verb_slot_forms(morph, cls_fullnana, "fullnaną", &[]);
    assert_full_paradigm(
        &forms_fullnana,
        &[
            ("VerbForm=Inf", &["fullnaną"]),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["fullnō"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["fullnōsi"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["fullnōþi"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["fullnōs"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["fullnaþiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["fullnamaz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["fullnaþ"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["fullnanþi"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["fullnaų"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["fullnais"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["fullnai"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["fullnaiw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["fullnaiþiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["fullnaim"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["fullnaiþ"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["fullnain"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["fullnō"],
            ),
            (
                "Mood=Imp|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["fullnōþau"],
            ),
            (
                "Mood=Imp|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["fullnaþiz"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["fullnaþ"],
            ),
            (
                "Mood=Imp|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["fullnanþau"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["fullnōdǭ"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["fullnōdēz"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["fullnōdē"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["fullnōdēdū"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["fullnōdēdudiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["fullnōdēdum"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["fullnōdēdud"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["fullnōdēdun"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["fullnōdēdį̄"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["fullnōdēdīz"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["fullnōdēdī"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["fullnōdēdīw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["fullnōdēdīdiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["fullnōdēdīm"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["fullnōdēdīd"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["fullnōdēdīn"],
            ),
            ("Tense=Pres|VerbForm=Part", &["fullnandz"]),
        ],
        "verb.wk.4 (fullnaną)",
    );

    // Class verb.pp: witaną
    // Source: wiktionary:Reconstruction:Proto-Germanic/witaną
    let cls_witana = morph.class("gem-pro", "verb.pp").expect("verb.pp");
    let forms_witana = build_verb_slot_forms(morph, cls_witana, "witaną", &["wit", "wait", "wiss"]);
    assert_full_paradigm(
        &forms_witana,
        &[
            ("VerbForm=Inf", &["witaną"]),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["wait"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["waist"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["wait"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["witū"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["witudiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["witum"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["witud"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["witun"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["witį̄"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["witīz"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["witī"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["witīw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["witīdiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["witīm"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["witīd"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["witīn"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["wissǭ"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["wissēz"],
            ),
            (
                "Mood=Ind|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["wissē"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["wissēdū"],
            ),
            (
                "Mood=Ind|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["wissēdudiz"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["wissēdum"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["wissēdud"],
            ),
            (
                "Mood=Ind|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["wissēdun"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["wissēdį̄"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["wissēdīz"],
            ),
            (
                "Mood=Sub|Number=Sing|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["wissēdī"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["wissēdīw"],
            ),
            (
                "Mood=Sub|Number=Dual|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["wissēdīdiz"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act",
                &["wissēdīm"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Act",
                &["wissēdīd"],
            ),
            (
                "Mood=Sub|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act",
                &["wissēdīn"],
            ),
            ("Tense=Pres|VerbForm=Part", &["witandz"]),
            ("Tense=Past|VerbForm=Part", &["wissaz"]),
        ],
        "verb.pp (witaną)",
    );

    // Additional coverage across strong 7b..7e subclasses, heavy st-j.6/7, light wk.1, and pp.
    // Sources: wiktionary:Reconstruction:Proto-Germanic/{aukaną,haldaną,lētaną,blōtaną,wahsijaną,wōpijaną,lagjaną,maganą,kunnaną}
    let st7 = morph.class("gem-pro", "verb.st.7").expect("verb.st.7");
    for (lemma, pps, expected_2s, expected_3p_past, expected_pp) in [
        (
            "aukaną",
            ["auk", "eauk", "eauk", "auk"],
            "eauht",
            "eaukun",
            "aukanaz",
        ),
        (
            "haldaną",
            ["hald", "hehald", "hehald", "hald"],
            "hehalst",
            "hehaldun",
            "haldanaz",
        ),
        (
            "lētaną",
            ["lēt", "lelōt", "lelt", "lēt"],
            "lelōst",
            "leltun",
            "lētanaz",
        ),
        (
            "blōtaną",
            ["blōt", "beblōt", "beblōt", "blōt"],
            "beblōst",
            "beblōtun",
            "blōtanaz",
        ),
    ] {
        let f = build_verb_slot_forms(morph, st7, lemma, &pps);
        assert_eq!(
            find_slot(
                &f,
                "Mood=Ind|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act"
            ),
            &[expected_2s]
        );
        assert_eq!(
            find_slot(
                &f,
                "Mood=Ind|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act"
            ),
            &[expected_3p_past]
        );
        assert_eq!(find_slot(&f, "Tense=Past|VerbForm=Part"), &[expected_pp]);
    }

    let stj6 = morph.class("gem-pro", "verb.st-j.6").expect("verb.st-j.6");
    let wahs = build_verb_slot_forms(
        morph,
        stj6,
        "wahsijaną",
        &["wahsij", "wōhs", "wōhs", "wahs"],
    );
    assert_eq!(
        find_slot(
            &wahs,
            "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act"
        ),
        &["wahsijō"]
    );
    assert_eq!(
        find_slot(
            &wahs,
            "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act"
        ),
        &["wahsīsi"]
    );
    assert_eq!(
        find_slot(
            &wahs,
            "Mood=Ind|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act"
        ),
        &["wōhst"]
    );

    let stj7 = morph.class("gem-pro", "verb.st-j.7").expect("verb.st-j.7");
    let wōp = build_verb_slot_forms(morph, stj7, "wōpijaną", &["wōpij", "wewōp", "wewōp", "wōp"]);
    assert_eq!(
        find_slot(
            &wōp,
            "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act"
        ),
        &["wōpijō"]
    );
    assert_eq!(
        find_slot(
            &wōp,
            "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act"
        ),
        &["wōpīsi"]
    );
    assert_eq!(
        find_slot(
            &wōp,
            "Mood=Ind|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act"
        ),
        &["wewōft"]
    );

    let wk1 = morph.class("gem-pro", "verb.wk.1").expect("verb.wk.1");
    let lag = build_verb_slot_forms(morph, wk1, "lagjaną", &[]);
    assert_eq!(
        find_slot(
            &lag,
            "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act"
        ),
        &["lagjō"]
    );
    assert_eq!(
        find_slot(
            &lag,
            "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act"
        ),
        &["lagisi"]
    );
    assert_eq!(
        find_slot(
            &lag,
            "Mood=Imp|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act"
        ),
        &["lagi"]
    );
    assert_eq!(
        find_slot(
            &lag,
            "Mood=Ind|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act"
        ),
        &["lagidǭ"]
    );
    assert_eq!(find_slot(&lag, "Tense=Past|VerbForm=Part"), &["lagidaz"]);

    let pp = morph.class("gem-pro", "verb.pp").expect("verb.pp");
    let mag = build_verb_slot_forms(morph, pp, "maganą", &["mag", "mag", "maht"]);
    assert_eq!(
        find_slot(
            &mag,
            "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act"
        ),
        &["maht"]
    );
    assert_eq!(
        find_slot(
            &mag,
            "Mood=Ind|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act"
        ),
        &["mahtǭ"]
    );
    assert_eq!(find_slot(&mag, "Tense=Past|VerbForm=Part"), &["mahtaz"]);
    let kunn = build_verb_slot_forms(morph, pp, "kunnaną", &["kunn", "kann", "kunþ"]);
    assert_eq!(
        find_slot(
            &kunn,
            "Mood=Ind|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act"
        ),
        &["kannt"]
    );
    assert_eq!(find_slot(&kunn, "Tense=Past|VerbForm=Part"), &["kunþaz"]);
}
