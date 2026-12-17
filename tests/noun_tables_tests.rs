use std::collections::BTreeMap;

use wurda_morphology::tablepack::encode_table_pack;
use wurda_morphology::{
    ClassInfo, LanguageTable, Morphology, PartOfSpeech, StemRule, TablePackPayload,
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

/// Test-only helper applying table endings plus the declared junction rules for SF-370 reference checks.
/// Full runtime `Morphology::generate()` arrives in SF-374.
fn build_slot_forms(class: &ClassInfo, lemma: &str) -> Vec<(&'static str, Vec<String>)> {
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
                let mut form = format!("{stem}{}", ending.text);
                for rule_id in &class.rules {
                    match rule_id.as_str() {
                        "gem.sievers-ij" => {
                            if let Some(pos) = form.find("iji") {
                                form.replace_range(pos..pos + 3, "ī");
                            }
                        }
                        "gem.vocalize-ji" => {
                            if let Some(pos) = form.find("ji") {
                                let prev = form[..pos].chars().next_back();
                                if prev.is_some_and(|c| !matches!(c, 'i' | 'ī')) {
                                    form.replace_range(pos..pos + 2, "i");
                                }
                            }
                        }
                        "gem.raise-e" => {
                            if let Some(pos) = form.rfind('e') {
                                let tail = &form[pos + 'e'.len_utf8()..];
                                let next_syl_has_i = tail
                                    .chars()
                                    .take_while(|c| {
                                        !matches!(
                                            c,
                                            'a' | 'e'
                                                | 'o'
                                                | 'u'
                                                | 'ā'
                                                | 'ē'
                                                | 'ō'
                                                | 'ū'
                                                | 'ą'
                                                | 'ę'
                                                | 'ǫ'
                                                | 'ų'
                                                | 'ô'
                                                | 'ê'
                                                | 'ǭ'
                                        )
                                    })
                                    .any(|c| matches!(c, 'i' | 'ī' | 'j'));
                                if next_syl_has_i {
                                    let mut raised = form.clone();
                                    raised.replace_range(pos..pos + 1, "i");
                                    form = raised;
                                }
                            }
                        }
                        other => panic!("unexpected rule {other}"),
                    }
                }
                forms.push(form);
            }
            (expected_slot, forms)
        })
        .collect()
}

#[test]
fn all_twenty_noun_classes_load_from_builtin_and_runtime_pack() {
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
    let bytes = encode_table_pack("2026.12.2", &payload).expect("encode");
    let runtime = Morphology::from_table_pack(&bytes).expect("decode");

    let noun_classes: Vec<&ClassInfo> = runtime
        .classes("gem-pro")
        .expect("classes")
        .iter()
        .filter(|c| c.pos == PartOfSpeech::Noun)
        .collect();
    assert_eq!(noun_classes.len(), 20);
    for class in noun_classes {
        assert_eq!(
            class.slots.len(),
            12,
            "class {} must define all 12 noun slots",
            class.id
        );
        assert!(!class.source.is_empty());
    }
}

#[test]
fn noun_classes_match_reference_paradigms() {
    let morph = Morphology::builtin();

    let cases: &[(&str, &str, &[&[&str]])] = &[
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
        (
            "noun.r",
            "fadēr",
            &[
                &["fadēr"],
                &["fadriz"],
                &["fader", "fadēr"],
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
        (
            "noun.r",
            "swestēr",
            &[
                &["swestēr"],
                &["swistriz"],
                &["swester", "swestēr"],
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
        (
            "noun.root",
            "rīks",
            &[
                &["rīks", "rīkz"],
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
        (
            "noun.root",
            "burgz",
            &[
                &["burgs", "burgz"],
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
    ];

    for &(class_id, lemma, expected_rows) in cases {
        let class = morph.class("gem-pro", class_id).expect("class exists");
        let generated = build_slot_forms(class, lemma);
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
