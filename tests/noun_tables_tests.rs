use std::collections::BTreeMap;

use wurda_morphology::tablepack::encode_table_pack;
use wurda_morphology::{
    ClassInfo, LanguageTable, Morphology, PartOfSpeech, RuleAction, RuleMode, StemRule,
    TablePackPayload,
};

fn expected_noun_slots() -> Vec<&'static str> {
    vec![
        "Case=Nom|Number=Sing",
        "Case=Nom|Number=Plur",
        "Case=Voc|Number=Sing",
        "Case=Voc|Number=Plur",
        "Case=Acc|Number=Sing",
        "Case=Acc|Number=Plur",
        "Case=Gen|Number=Sing",
        "Case=Gen|Number=Plur",
        "Case=Dat|Number=Sing",
        "Case=Dat|Number=Plur",
        "Case=Ins|Number=Sing",
        "Case=Ins|Number=Plur",
    ]
}

fn strip_stem<'a>(lemma: &'a str, stem: &StemRule) -> &'a str {
    match stem {
        StemRule::Strip { strip } => lemma
            .strip_suffix(strip.as_str())
            .expect("lemma must match stem.strip"),
        StemRule::StripAny { strip_any } => strip_any
            .iter()
            .find_map(|s| lemma.strip_suffix(s.as_str()))
            .expect("lemma must match one of stem.strip_any"),
        other => panic!("unexpected noun stem rule {other:?}"),
    }
}

/// Temporary SF-370 stand-in helper simulating stem extraction, slot ending concatenation,
/// and the declared junction rules (`gem.sievers-ij`, `gem.vocalize-ji`, `gem.raise-e`).
/// Note: in SF-370, `gem.raise-e` is applied as a replacement on endings that trigger raising
/// (such as `-is`, `-iwiz`, `-iniz`, `-izō`, `-riz`) so the table output can be checked before
/// the full `Morphology::generate()` engine lands. All cases below must be re-run through
/// `Morphology::generate()` in SF-374.
fn build_slot_forms(
    morph: &Morphology,
    class: &ClassInfo,
    lemma: &str,
) -> Vec<(&'static str, Vec<String>)> {
    let rules = morph.rules("gem-pro").expect("gem-pro rules");
    let c_class: &[&str] = &[
        "b", "d", "f", "g", "h", "k", "l", "m", "n", "p", "r", "s", "t", "w", "þ", "z",
    ];
    let stem = strip_stem(lemma, &class.stem);
    let slot_names = expected_noun_slots();
    assert_eq!(class.slots.len(), slot_names.len());

    class
        .slots
        .iter()
        .zip(slot_names)
        .map(|(cs, expected_slot)| {
            assert_eq!(cs.slot.to_string(), expected_slot);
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
                        "gem.raise-e" => {
                            let RuleAction::Replace { replace } = &rule.action;
                            if let Some(pos) = joined.rfind('e') {
                                let tail = &joined[pos + 'e'.len_utf8()..];
                                let after_consonants: String = tail
                                    .chars()
                                    .filter(|c| *c != '+')
                                    .skip_while(|ch| {
                                        let mut buf = [0u8; 4];
                                        let s: &str = ch.encode_utf8(&mut buf);
                                        c_class.contains(&s)
                                    })
                                    .collect();
                                if after_consonants
                                    .chars()
                                    .next()
                                    .is_some_and(|c| matches!(c, 'i' | 'ī' | 'j'))
                                {
                                    joined.replace_range(pos..pos + 1, replace);
                                }
                            }
                        }
                        other => panic!("unexpected rule {other}"),
                    }
                }
                forms.push(joined.replace('+', ""));
            }
            (expected_slot, forms)
        })
        .collect()
}

#[test]
fn rules_toml_definitions_match_expected_junction_specs() {
    let morph = Morphology::builtin();
    let rules = morph.rules("gem-pro").expect("gem-pro rules");
    assert_eq!(rules.len(), 20);

    let raise_e = &rules[0];
    assert_eq!(raise_e.id, "gem.raise-e");
    assert_eq!(raise_e.match_pattern, "e");
    assert_eq!(raise_e.left_context, "");
    assert_eq!(raise_e.right_context, "@C* [iīj]");
    assert_eq!(
        raise_e.action,
        RuleAction::Replace {
            replace: "i".to_string()
        }
    );
    assert_eq!(raise_e.mode, RuleMode::Variant);
    assert_eq!(raise_e.examples, vec!["swirdis", "birizi", "biridi"]);

    let sievers = &rules[1];
    assert_eq!(sievers.id, "gem.sievers-ij");
    assert_eq!(sievers.match_pattern, "ij+i");
    assert_eq!(sievers.left_context, "");
    assert_eq!(sievers.right_context, "");
    assert_eq!(
        sievers.action,
        RuleAction::Replace {
            replace: "ī".to_string()
        }
    );
    assert_eq!(sievers.mode, RuleMode::Replace);
    assert_eq!(sievers.examples, vec!["abnīs", "hirdī", "hirdīs"]);

    let vocalize = &rules[2];
    assert_eq!(vocalize.id, "gem.vocalize-ji");
    assert_eq!(vocalize.match_pattern, "j+i");
    assert_eq!(vocalize.left_context, "@C");
    assert_eq!(vocalize.right_context, "");
    assert_eq!(
        vocalize.action,
        RuleAction::Replace {
            replace: "i".to_string()
        }
    );
    assert_eq!(vocalize.mode, RuleMode::Replace);
    assert_eq!(vocalize.examples, vec!["hari", "haris", "kunis"]);
}

#[test]
fn all_twenty_one_noun_classes_load_from_builtin_and_runtime_pack() {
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
    let bytes = encode_table_pack("2026.12.5", &payload).expect("encode");
    let runtime = Morphology::from_table_pack(&bytes).expect("decode");

    let noun_classes: Vec<&ClassInfo> = runtime
        .classes("gem-pro")
        .expect("classes")
        .iter()
        .filter(|c| c.pos == PartOfSpeech::Noun)
        .collect();
    assert_eq!(noun_classes.len(), 21);
    for class in noun_classes {
        assert_eq!(
            class.slots.len(),
            12,
            "class {} must define all 12 noun slots",
            class.id
        );
        assert!(!class.source.is_empty());
    }

    assert!(
        runtime.accepted("gem-pro").expect("accepted").is_empty(),
        "accepted.toml must remain empty until signed by a human reviewer"
    );
}

#[test]
fn noun_classes_match_reference_paradigms() {
    let morph = Morphology::builtin();

    // To be re-run through Morphology::generate() in SF-374.
    let cases: &[(&str, &str, &[&[&str]])] = &[
        // Source: wiktionary:Reconstruction:Proto-Germanic/dagaz; NounInflectionServiceTest.swift:14-32 (without -ōs/-is variants).
        (
            "noun.a.m",
            "dagaz",
            &[
                &["dagaz"],
                &["dagōz", "dagōs"],
                &["dag"],
                &["dagōz", "dagōs"],
                &["dagą"],
                &["daganz"],
                &["dagas", "dagis"],
                &["dagǫ̂"],
                &["dagai"],
                &["dagamaz"],
                &["dagō"],
                &["dagamiz"],
            ],
        ),
        // Source: wiktionary:Reconstruction:Proto-Germanic/baką; NounInflectionServiceTest.swift:34-52 (without -is variant).
        (
            "noun.a.n",
            "baką",
            &[
                &["baką"],
                &["bakō"],
                &["baką"],
                &["bakō"],
                &["baką"],
                &["bakō"],
                &["bakas", "bakis"],
                &["bakǫ̂"],
                &["bakai"],
                &["bakamaz"],
                &["bakō"],
                &["bakamiz"],
            ],
        ),
        // Source: wiktionary:Reconstruction:Proto-Germanic/swerdą; docs/spec.md lines 124-137.
        (
            "noun.a.n",
            "swerdą",
            &[
                &["swerdą"],
                &["swerdō"],
                &["swerdą"],
                &["swerdō"],
                &["swerdą"],
                &["swerdō"],
                &["swerdas", "swirdis"],
                &["swerdǫ̂"],
                &["swerdai"],
                &["swerdamaz"],
                &["swerdō"],
                &["swerdamiz"],
            ],
        ),
        // Source: wiktionary:Reconstruction:Proto-Germanic/harjaz; NounInflectionServiceTest.swift:55-73 (without -ōs/-is variants).
        (
            "noun.ja.m",
            "harjaz",
            &[
                &["harjaz"],
                &["harjōz", "harjōs"],
                &["hari"],
                &["harjōz", "harjōs"],
                &["harją"],
                &["harjanz"],
                &["harjas", "haris"],
                &["harjǫ̂"],
                &["harjai"],
                &["harjamaz"],
                &["harjō"],
                &["harjamiz"],
            ],
        ),
        // Source: wiktionary:Reconstruction:Proto-Germanic/hirdijaz.
        (
            "noun.ja.m",
            "hirdijaz",
            &[
                &["hirdijaz"],
                &["hirdijōz", "hirdijōs"],
                &["hirdī"],
                &["hirdijōz", "hirdijōs"],
                &["hirdiją"],
                &["hirdijanz"],
                &["hirdijas", "hirdīs"],
                &["hirdijǫ̂"],
                &["hirdijai"],
                &["hirdijamaz"],
                &["hirdijō"],
                &["hirdijamiz"],
            ],
        ),
        // Source: wiktionary:Reconstruction:Proto-Germanic/abniją; NounInflectionServiceTest.swift:76-94 (without -īs variant).
        (
            "noun.ja.n",
            "abniją",
            &[
                &["abniją"],
                &["abnijō"],
                &["abniją"],
                &["abnijō"],
                &["abniją"],
                &["abnijō"],
                &["abnijas", "abnīs"],
                &["abnijǫ̂"],
                &["abnijai"],
                &["abnijamaz"],
                &["abnijō"],
                &["abnijamiz"],
            ],
        ),
        // Source: wiktionary:Reconstruction:Proto-Germanic/frijō; NounInflectionServiceTest.swift:98-116.
        (
            "noun.o.f",
            "frijō",
            &[
                &["frijō"],
                &["frijôz"],
                &["frijō"],
                &["frijôz"],
                &["frijǭ"],
                &["frijōz"],
                &["frijōz"],
                &["frijǫ̂"],
                &["frijōi"],
                &["frijōmaz"],
                &["frijō"],
                &["frijōmiz"],
            ],
        ),
        // Source: wiktionary:Reconstruction:Proto-Germanic/sibjō.
        // Note: Wiktionary tags *sibjō as ō-stem; noun.jo.f has 0 members in the 2026-10-01
        // extract and is retained as a spec row sharing ō-stem endings (see docs/decisions.md).
        (
            "noun.jo.f",
            "sibjō",
            &[
                &["sibjō"],
                &["sibjôz"],
                &["sibjō"],
                &["sibjôz"],
                &["sibjǭ"],
                &["sibjōz"],
                &["sibjōz"],
                &["sibjǫ̂"],
                &["sibjōi"],
                &["sibjōmaz"],
                &["sibjō"],
                &["sibjōmiz"],
            ],
        ),
        // Source: wiktionary:Reconstruction:Proto-Germanic/unþī; NounInflectionServiceTest.swift:119-137.
        (
            "noun.i-jo.f",
            "unþī",
            &[
                &["unþī"],
                &["unþijôz"],
                &["unþī"],
                &["unþijôz"],
                &["unþijǭ"],
                &["unþijōz"],
                &["unþijōz"],
                &["unþijǫ̂"],
                &["unþijōi"],
                &["unþijōmaz"],
                &["unþijō"],
                &["unþijōmiz"],
            ],
        ),
        // Source: wiktionary:Reconstruction:Proto-Germanic/algiz; NounInflectionServiceTest.swift:139-161.
        (
            "noun.i.m",
            "algiz",
            &[
                &["algiz"],
                &["algīz"],
                &["algi"],
                &["algīz"],
                &["algį"],
                &["alginz"],
                &["algīz"],
                &["algijǫ̂"],
                &["algī"],
                &["algimaz"],
                &["algī"],
                &["algimiz"],
            ],
        ),
        // Source: wiktionary:Reconstruction:Proto-Germanic/furdiz; NounInflectionServiceTest.swift:163-185.
        (
            "noun.i.f",
            "furdiz",
            &[
                &["furdiz"],
                &["furdīz"],
                &["furdi"],
                &["furdīz"],
                &["furdį"],
                &["furdinz"],
                &["furdīz"],
                &["furdijǫ̂"],
                &["furdī"],
                &["furdimaz"],
                &["furdī"],
                &["furdimiz"],
            ],
        ),
        // Source: wiktionary:Reconstruction:Proto-Germanic/frōkni; NounInflectionServiceTest.swift:187-209.
        (
            "noun.i.n",
            "frōkni",
            &[
                &["frōkni"],
                &["frōknī"],
                &["frōkni"],
                &["frōknī"],
                &["frōkni"],
                &["frōknī"],
                &["frōknīz"],
                &["frōknijǫ̂"],
                &["frōknī"],
                &["frōknimaz"],
                &["frōknī"],
                &["frōknimiz"],
            ],
        ),
        // Source: wiktionary:Reconstruction:Proto-Germanic/ansuz; NounInflectionServiceTest.swift:211-233.
        (
            "noun.u.m",
            "ansuz",
            &[
                &["ansuz"],
                &["ansiwiz"],
                &["ansu"],
                &["ansiwiz"],
                &["ansų"],
                &["ansunz"],
                &["ansauz"],
                &["ansiwǫ̂"],
                &["ansiwi"],
                &["ansumaz"],
                &["ansū"],
                &["ansumiz"],
            ],
        ),
        // Source: wiktionary:Reconstruction:Proto-Germanic/weruz (wiriwiz/wiriwǫ̂/wiriwi via gem.raise-e; NounInflectionServiceTest.swift:235-257 lacks e-raising).
        (
            "noun.u.f",
            "weruz",
            &[
                &["weruz"],
                &["wiriwiz"],
                &["weru"],
                &["wiriwiz"],
                &["werų"],
                &["werunz"],
                &["werauz"],
                &["wiriwǫ̂"],
                &["wiriwi"],
                &["werumaz"],
                &["werū"],
                &["werumiz"],
            ],
        ),
        // Source: wiktionary:Reconstruction:Proto-Germanic/speru.
        (
            "noun.u.n",
            "speru",
            &[
                &["speru"],
                &["sperū"],
                &["speru"],
                &["sperū"],
                &["speru"],
                &["sperū"],
                &["sperauz"],
                &["spiriwǫ̂"],
                &["spiriwi"],
                &["sperumaz"],
                &["sperū"],
                &["sperumiz"],
            ],
        ),
        // Source: wiktionary:Reconstruction:Proto-Germanic/attô; NounInflectionServiceTest.swift:283-305.
        (
            "noun.an.m",
            "attô",
            &[
                &["attô"],
                &["attaniz"],
                &["attô"],
                &["attaniz"],
                &["attanų"],
                &["attanunz"],
                &["attiniz"],
                &["attanǫ̂"],
                &["attini"],
                &["attammaz"],
                &["attinē"],
                &["attammiz"],
            ],
        ),
        // Source: wiktionary:Reconstruction:Proto-Germanic/hertô.
        (
            "noun.an.n",
            "hertô",
            &[
                &["hertô"],
                &["hertōnō"],
                &["hertô"],
                &["hertōnō"],
                &["hertô"],
                &["hertōnō"],
                &["hirtiniz"],
                &["hertanǫ̂"],
                &["hirtini"],
                &["hertammaz"],
                &["hirtinē"],
                &["hertammiz"],
            ],
        ),
        // Source: wiktionary:Reconstruction:Proto-Germanic/kakǭ; NounInflectionServiceTest.swift:331-352.
        (
            "noun.on.f",
            "kakǭ",
            &[
                &["kakǭ"],
                &["kakōniz"],
                &["kakǭ"],
                &["kakōniz"],
                &["kakōnų"],
                &["kakōnunz"],
                &["kakōniz"],
                &["kakōnǫ̂"],
                &["kakōni"],
                &["kakōmaz"],
                &["kakōnē"],
                &["kakōmiz"],
            ],
        ),
        // Source: wiktionary:Reconstruction:Proto-Germanic/gramį̄; NounInflectionServiceTest.swift:354-375.
        (
            "noun.in.f",
            "gramį̄",
            &[
                &["gramį̄"],
                &["gramīniz"],
                &["gramį̄"],
                &["gramīniz"],
                &["gramīnų"],
                &["gramīnunz"],
                &["gramīniz"],
                &["gramīnǫ̂"],
                &["gramīni"],
                &["gramīmaz"],
                &["gramīnē"],
                &["gramīmiz"],
            ],
        ),
        // Source: wiktionary:Reconstruction:Proto-Germanic/fadēr; NounInflectionServiceTest.swift:377-398 (old app Voc Sing has fadēr).
        (
            "noun.r",
            "fadēr",
            &[
                &["fadēr"],
                &["fadriz"],
                &["fader"],
                &["fadriz"],
                &["faderų"],
                &["fadrunz"],
                &["fadurz"],
                &["fadrǫ̂"],
                &["fadri"],
                &["fadrumaz"],
                &["fadrē"],
                &["fadrumiz"],
            ],
        ),
        // Source: wiktionary:Reconstruction:Proto-Germanic/swestēr.
        (
            "noun.r",
            "swestēr",
            &[
                &["swestēr"],
                &["swistriz"],
                &["swester"],
                &["swistriz"],
                &["swesterų"],
                &["swestrunz"],
                &["swesturz"],
                &["swestrǫ̂"],
                &["swistri"],
                &["swestrumaz"],
                &["swestrē"],
                &["swestrumiz"],
            ],
        ),
        // Source: wiktionary:Reconstruction:Proto-Germanic/segaz.
        (
            "noun.z.n",
            "segaz",
            &[
                &["segaz"],
                &["sigizō"],
                &["segaz"],
                &["sigizō"],
                &["segaz"],
                &["sigizō"],
                &["sigiziz"],
                &["sigizǫ̂"],
                &["sigizi"],
                &["sigizumaz"],
                &["sigizē"],
                &["sigizumiz"],
            ],
        ),
        // Source: wiktionary:Reconstruction:Proto-Germanic/burgz.
        (
            "noun.root",
            "burgz",
            &[
                &["burgz"],
                &["burgiz"],
                &["burg"],
                &["burgiz"],
                &["burgų"],
                &["burgunz"],
                &["burgiz"],
                &["burgǫ̂"],
                &["burgi"],
                &["burgumaz"],
                &["burgē"],
                &["burgumiz"],
            ],
        ),
        // Source: wiktionary:Reconstruction:Proto-Germanic/fijandz.
        (
            "noun.root",
            "fijandz",
            &[
                &["fijandz"],
                &["fijandiz"],
                &["fijand"],
                &["fijandiz"],
                &["fijandų"],
                &["fijandunz"],
                &["fijandiz"],
                &["fijandǫ̂"],
                &["fijandi"],
                &["fijandumaz"],
                &["fijandē"],
                &["fijandumiz"],
            ],
        ),
        // Source: wiktionary:Reconstruction:Proto-Germanic/rīks; NounInflectionServiceTest.swift:424-452.
        (
            "noun.root.s",
            "rīks",
            &[
                &["rīks"],
                &["rīkiz"],
                &["rīk"],
                &["rīkiz"],
                &["rīkų"],
                &["rīkunz"],
                &["rīkiz"],
                &["rīkǫ̂"],
                &["rīki"],
                &["rīkumaz"],
                &["rīkē"],
                &["rīkumiz"],
            ],
        ),
    ];

    for &(class_id, lemma, expected_rows) in cases {
        let class = morph.class("gem-pro", class_id).expect("class exists");
        let generated = build_slot_forms(morph, class, lemma);
        assert_eq!(generated.len(), expected_rows.len());
        for ((slot, forms), expected_forms) in generated.iter().zip(expected_rows.iter()) {
            let expected_vec: Vec<String> = expected_forms.iter().map(|s| s.to_string()).collect();
            assert_eq!(
                forms, &expected_vec,
                "mismatch for {lemma} ({class_id}) at {slot}"
            );
        }
    }
}
