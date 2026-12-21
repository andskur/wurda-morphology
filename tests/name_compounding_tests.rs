#[cfg(feature = "authoring")]
use std::collections::{BTreeMap, BTreeSet};
#[cfg(feature = "authoring")]
use unicode_normalization::UnicodeNormalization;
#[cfg(feature = "authoring")]
use wurda_morphology::{Feature, ReferenceForm, Slot, Value};
use wurda_morphology::{
    FirstElement, Gender, MorphError, Morphology, NameRequest, PartOfSpeech, PartOrigin,
    SecondElement,
};

#[cfg(feature = "authoring")]
fn nfc_lower(raw: &str) -> String {
    raw.trim()
        .trim_start_matches('*')
        .nfc()
        .collect::<String>()
        .to_lowercase()
}

#[cfg(feature = "authoring")]
fn strip_inline_tags(raw: &str) -> String {
    let mut out = String::new();
    let mut depth = 0usize;
    for ch in raw.chars() {
        match ch {
            '<' => depth += 1,
            '>' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(ch),
            _ => {}
        }
    }
    out.trim().to_string()
}

#[cfg(feature = "authoring")]
fn first_element_info(raw_e1: &str) -> (PartOfSpeech, Option<&'static str>, Option<&'static str>) {
    // Derived from the first element's own lexicon entry (never from the compound name).
    // `attested_stem` is set ONLY for rule counter-examples, unentered *uhtô, or classes
    // outside the first-part rule table (so every regular element exercises the rule table).
    match raw_e1 {
        // Rule-covered regular elements (attested_stem = None -> derived by names.toml rules):
        "albiz" => (PartOfSpeech::Noun, Some("noun.i.m"), None),
        "amalą" => (PartOfSpeech::Noun, Some("noun.a.n"), None),
        "ansuz" => (PartOfSpeech::Noun, Some("noun.u.m"), None),
        "arnuz" => (PartOfSpeech::Noun, Some("noun.u.m"), None),
        "aþalaz" => (PartOfSpeech::Adj, Some("adj.a"), None),
        "audaz" => (PartOfSpeech::Noun, Some("noun.a.m"), None),
        "badwō" => (PartOfSpeech::Noun, Some("noun.o.f"), None),
        "berhtaz" => (PartOfSpeech::Adj, Some("adj.a"), None),
        "ermunaz" => (PartOfSpeech::Noun, Some("noun.a.m"), None),
        "friþuz" => (PartOfSpeech::Noun, Some("noun.u.m"), None),
        "fulką" => (PartOfSpeech::Noun, Some("noun.a.n"), None),
        "gaizaz" => (PartOfSpeech::Noun, Some("noun.a.m"), None),
        "gunþiz" => (PartOfSpeech::Noun, Some("noun.i.f"), None),
        "haimaz" => (PartOfSpeech::Noun, Some("noun.a.m"), None),
        "harjaz" => (PartOfSpeech::Noun, Some("noun.ja.m"), None),
        "haþuz" => (PartOfSpeech::Noun, Some("noun.u.m"), None),
        "hildiz" => (PartOfSpeech::Noun, Some("noun.i.f"), None),
        "hlūdaz" => (PartOfSpeech::Adj, Some("adj.a"), None),
        "hrōþiz" => (PartOfSpeech::Noun, Some("noun.i.m"), None),
        "mahtiz" => (PartOfSpeech::Noun, Some("noun.i.f"), None),
        "rēdaz" => (PartOfSpeech::Noun, Some("noun.a.m"), None),
        "sahsą" => (PartOfSpeech::Noun, Some("noun.a.n"), None),
        "stainaz" => (PartOfSpeech::Noun, Some("noun.a.m"), None),
        "swēbaz" => (PartOfSpeech::Noun, Some("noun.a.m"), None),
        "þeudō" => (PartOfSpeech::Noun, Some("noun.o.f"), None),
        "uzdaz" => (PartOfSpeech::Noun, Some("noun.a.m"), None),
        "waldą" => (PartOfSpeech::Noun, Some("noun.a.n"), None),
        "waluz" => (PartOfSpeech::Noun, Some("noun.u.m"), None),
        "wiljô" => (PartOfSpeech::Noun, Some("noun.an.m"), None),
        "wulfaz" => (PartOfSpeech::Noun, Some("noun.a.m"), None),
        // Attested counter-examples, ja-stem variant, alias *sigiz->*segaz, and non-rule classes:
        "agjō" => (PartOfSpeech::Noun, Some("noun.o.f"), Some("agi")),
        "allaz" => (PartOfSpeech::Noun, Some("adj.a"), Some("ala")),
        "anô" => (PartOfSpeech::Noun, Some("noun.an.m"), Some("anu")),
        "brunjǭ" => (PartOfSpeech::Noun, Some("noun.on.f"), Some("brunjō")),
        "duganą" => (PartOfSpeech::Verb, None, Some("dau")),
        "helpaną" => (PartOfSpeech::Verb, None, Some("helpa")),
        "ingwô" => (PartOfSpeech::Noun, Some("noun.an.m"), Some("ingwô")),
        "kunją" => (PartOfSpeech::Noun, Some("noun.ja.n"), Some("kuni")),
        "mann-" => (PartOfSpeech::Noun, None, Some("mann")),
        "segaz" | "sigiz" => (PartOfSpeech::Noun, Some("noun.z.n"), Some("sigi")),
        "þurisaz" => (PartOfSpeech::Noun, Some("noun.a.m"), Some("þursa")),
        "uhtô" => (PartOfSpeech::Noun, None, Some("uhta")),
        other => panic!("unlisted first element in test fixture: {other}"),
    }
}

#[cfg(feature = "authoring")]
fn second_element_info(raw_e2: &str) -> (&'static str, &'static str, Gender) {
    // Derived from the second element's curated name-ending table (never from the name record).
    match raw_e2 {
        "bergō" => ("bergō", "noun.o.f", Gender::Fem),
        "berhtaz" => ("berhtaz", "noun.a.m", Gender::Masc),
        "brandaz" => ("brandaz", "noun.a.m", Gender::Masc),
        "friþuz" => ("friþuz", "noun.u.m", Gender::Masc),
        "gaizaz" => ("gaizaz", "noun.a.m", Gender::Masc),
        "gardaz" => ("gardaz", "noun.a.m", Gender::Masc),
        "gastiz" => ("gastiz", "noun.i.m", Gender::Masc),
        "harduz" => ("harduz", "noun.u.m", Gender::Masc),
        "harjaz" => ("harjaz", "noun.ja.m", Gender::Masc),
        "helmaz" => ("helmaz", "noun.a.m", Gender::Masc),
        "hildiz" => ("hildiz", "noun.i.f", Gender::Fem),
        "laibō" => ("laibaz", "noun.a.m", Gender::Masc),
        "mēraz" => ("mēraz", "noun.a.m", Gender::Masc),
        "mērijaz" => ("mērijaz", "noun.ja.m", Gender::Masc),
        "mōdaz" => ("mōdaz", "noun.a.m", Gender::Masc),
        "mundō" => ("munduz", "noun.u.m", Gender::Masc),
        "rīks" => ("rīks", "noun.root.s", Gender::Masc),
        "þewaz" => ("þewaz", "noun.a.m", Gender::Masc),
        "waldaz" | "waldą" => ("waldaz", "noun.a.m", Gender::Masc),
        "warduz" => ("warduz", "noun.u.m", Gender::Masc),
        "warjaz" => ("warjaz", "noun.ja.m", Gender::Masc),
        "winiz" => ("winiz", "noun.i.m", Gender::Masc),
        "wulfaz" => ("wulfaz", "noun.a.m", Gender::Masc),
        other => panic!("unlisted second element in test fixture: {other}"),
    }
}

#[cfg(feature = "authoring")]
fn parse_wiktionary_forms(rec: &serde_json::Value) -> Vec<ReferenceForm> {
    let mut by_slot: BTreeMap<Slot, Vec<String>> = BTreeMap::new();
    let Some(forms) = rec["forms"].as_array() else {
        return Vec::new();
    };
    for f in forms {
        let Some(tags_arr) = f["tags"].as_array() else {
            continue;
        };
        let tags: BTreeSet<&str> = tags_arr.iter().filter_map(|v| v.as_str()).collect();
        if tags.contains("table-tags")
            || tags.contains("inflection-template")
            || tags.contains("class")
            || tags.contains("canonical")
        {
            continue;
        }
        let num_val = if tags.contains("singular") {
            Value::Sing
        } else if tags.contains("plural") {
            Value::Plur
        } else {
            continue;
        };
        let case_val = if tags.contains("nominative") {
            Value::Nom
        } else if tags.contains("vocative") {
            Value::Voc
        } else if tags.contains("accusative") {
            Value::Acc
        } else if tags.contains("genitive") {
            Value::Gen
        } else if tags.contains("dative") {
            Value::Dat
        } else if tags.contains("instrumental") {
            Value::Ins
        } else {
            continue;
        };
        let raw_form = f["form"].as_str().unwrap_or("").trim();
        if raw_form.is_empty()
            || raw_form == "-"
            || raw_form == "—"
            || raw_form == "–"
            || raw_form == "?"
        {
            continue;
        }
        let slot = Slot {
            features: vec![(Feature::Case, case_val), (Feature::Number, num_val)],
        };
        let text = nfc_lower(raw_form);
        let entry = by_slot.entry(slot).or_default();
        if !entry.contains(&text) {
            entry.push(text);
        }
    }
    by_slot
        .into_iter()
        .map(|(slot, forms)| ReferenceForm { slot, forms })
        .collect()
}

#[cfg(feature = "authoring")]
#[derive(serde::Deserialize)]
struct AcceptedNameDiffFile {
    accepted: Vec<AcceptedNameDiff>,
}

#[cfg(feature = "authoring")]
#[derive(serde::Deserialize)]
struct AcceptedNameDiff {
    name: String,
    slot: String,
    kind: String,
    wurda_forms: Vec<String>,
    wiktionary_forms: Vec<String>,
    #[allow(dead_code)]
    reason: String,
}

#[cfg(feature = "authoring")]
#[test]
fn rebuilds_all_72_wiktionary_given_names() {
    let morph = Morphology::builtin();
    let raw = include_str!("wiktionary/gem-pro-names.jsonl");
    let accepted_raw = include_str!("wiktionary/accepted-name-differences.toml");
    let accepted_file: AcceptedNameDiffFile =
        toml::from_str(accepted_raw).expect("parse accepted-name-differences.toml");
    let accepted_set: BTreeMap<(String, String), &AcceptedNameDiff> = accepted_file
        .accepted
        .iter()
        .map(|a| ((nfc_lower(&a.name), a.slot.clone()), a))
        .collect();

    let mut total = 0usize;
    let mut exact_table_matches = 0usize;
    let mut nominative_only_matches = 0usize;
    let mut accepted_hits = 0usize;
    let mut unexpected: Vec<String> = Vec::new();
    let mut seen_accepted: BTreeSet<(String, String)> = BTreeSet::new();

    for line in raw.lines().filter(|l| !l.trim().is_empty()) {
        let rec: serde_json::Value = serde_json::from_str(line).expect("parse JSONL line");
        let name_lemma = nfc_lower(rec["word"].as_str().expect("word"));
        let etym = rec["etymology_templates"]
            .as_array()
            .expect("etymology_templates")
            .iter()
            .find(|t| matches!(t["name"].as_str(), Some("compound" | "com" | "af")))
            .expect("compound/com/af template");
        let raw_e1 = nfc_lower(&strip_inline_tags(etym["args"]["2"].as_str().expect("e1")));
        let raw_e2 = nfc_lower(&strip_inline_tags(etym["args"]["3"].as_str().expect("e2")));

        let (e1_pos, e1_class, e1_attested_stem) = first_element_info(&raw_e1);
        let (end_lemma, end_class, end_gender) = second_element_info(&raw_e2);

        let res = morph
            .compound_name(&NameRequest {
                language: "gem-pro",
                first: FirstElement {
                    lemma: &raw_e1,
                    pos: e1_pos,
                    class: e1_class,
                    attested_stem: e1_attested_stem,
                },
                second: SecondElement {
                    lemma: end_lemma,
                    class: end_class,
                    gender: end_gender,
                    attested_female_lemma: None,
                    attested_female_class: None,
                },
                female: false,
            })
            .unwrap_or_else(|e| panic!("compound_name failed for {name_lemma}: {e}"));

        assert_eq!(res.nominative, name_lemma, "nominative mismatch");
        assert_eq!(res.class, end_class, "class mismatch for {name_lemma}");
        assert_eq!(res.gender, end_gender, "gender mismatch for {name_lemma}");
        assert_eq!(res.second_origin, PartOrigin::Attested);
        if e1_attested_stem.is_some() {
            assert_eq!(res.first_origin, PartOrigin::Attested);
            assert!(
                res.warnings.is_empty(),
                "unexpected warnings on attested {name_lemma}"
            );
        } else {
            assert!(
                matches!(res.first_origin, PartOrigin::Rule { .. }),
                "expected rule-derived first element for {name_lemma}"
            );
        }

        let wik_forms = parse_wiktionary_forms(&rec);
        if wik_forms.is_empty() {
            nominative_only_matches += 1;
            total += 1;
            continue;
        }
        let diffs = morph.compare(&res.paradigm, &wik_forms);
        // Compare every slot (singular and plural) present in Wiktionary's table.
        let wik_slots: BTreeSet<String> = wik_forms.iter().map(|rf| rf.slot.to_string()).collect();
        let relevant_diffs: Vec<_> = diffs
            .into_iter()
            .filter(|d| wik_slots.contains(&d.slot.to_string()))
            .collect();

        if relevant_diffs.is_empty() {
            exact_table_matches += 1;
        } else {
            for d in relevant_diffs {
                let slot_str = d.slot.to_string();
                let key = (name_lemma.clone(), slot_str.clone());
                if let Some(acc) = accepted_set.get(&key)
                    && acc.kind == d.kind.as_str()
                    && acc.wurda_forms == d.wurda_forms
                    && acc.wiktionary_forms == d.wiktionary_forms
                {
                    seen_accepted.insert(key);
                    accepted_hits += 1;
                } else {
                    unexpected.push(format!(
                        "{name_lemma} [{end_class}] {slot_str} {:?}: wurda={:?} wikt={:?}",
                        d.kind, d.wurda_forms, d.wiktionary_forms
                    ));
                }
            }
        }
        total += 1;
    }

    assert_eq!(total, 72, "expected 72 Wiktionary given-name entries");
    assert_eq!(
        exact_table_matches, 68,
        "expected 68 tabled names to match exactly"
    );
    assert_eq!(
        nominative_only_matches, 4,
        "expected 4 untabled names checked by nominative only"
    );
    assert!(
        unexpected.is_empty(),
        "unexpected Wiktionary table differences ({exact_table_matches} tabled exact, {nominative_only_matches} nominative-only, {accepted_hits} accepted):\n{}",
        unexpected.join("\n")
    );
    let unused: Vec<_> = accepted_set
        .keys()
        .filter(|k| !seen_accepted.contains(*k))
        .collect();
    assert!(unused.is_empty(), "unused accepted entries: {unused:?}");
}

#[test]
fn rebuilds_hlewagastiz_as_masculine_i_stem() {
    let morph = Morphology::builtin();
    let res = morph
        .compound_name(&NameRequest {
            language: "gem-pro",
            first: FirstElement {
                lemma: "hlewaz",
                pos: PartOfSpeech::Noun,
                class: Some("noun.z.n"),
                attested_stem: Some("hlewa"),
            },
            second: SecondElement {
                lemma: "gastiz",
                class: "noun.i.m",
                gender: Gender::Masc,
                attested_female_lemma: None,
                attested_female_class: None,
            },
            female: false,
        })
        .expect("compound hlewagastiz");

    assert_eq!(res.nominative, "hlewagastiz");
    assert_eq!(res.class, "noun.i.m");
    assert_eq!(res.gender, Gender::Masc);
    assert_eq!(res.first_origin, PartOrigin::Attested);
    assert_eq!(res.second_origin, PartOrigin::Attested);
    assert!(res.warnings.is_empty());

    let gen_sg = res
        .paradigm
        .rows
        .iter()
        .find(|r| r.slot.to_string() == "Case=Gen|Number=Sing")
        .expect("gen sg");
    assert_eq!(gen_sg.forms[0].text, "hlewagastīz");
}

#[test]
fn first_element_rule_rows_and_warnings() {
    let morph = Morphology::builtin();
    let gastiz = SecondElement {
        lemma: "gastiz",
        class: "noun.i.m",
        gender: Gender::Masc,
        attested_female_lemma: None,
        attested_female_class: None,
    };

    // a-stem noun -> stem + a
    let r_a = morph
        .compound_name(&NameRequest {
            language: "gem-pro",
            first: FirstElement {
                lemma: "dagaz",
                pos: PartOfSpeech::Noun,
                class: Some("noun.a.m"),
                attested_stem: None,
            },
            second: gastiz.clone(),
            female: false,
        })
        .expect("a-stem");
    assert_eq!(r_a.nominative, "dagagastiz");
    assert_eq!(
        r_a.first_origin,
        PartOrigin::Rule {
            rule_id: "gem.name.first.a".to_string(),
            weak_evidence: false,
        }
    );
    assert!(r_a.warnings[0].message.contains("16 of 18"));
    assert!(r_a.warnings[0].message.contains("þursa-"));

    // i-stem -> stem + i
    let r_i = morph
        .compound_name(&NameRequest {
            language: "gem-pro",
            first: FirstElement {
                lemma: "saliz",
                pos: PartOfSpeech::Noun,
                class: Some("noun.i.m"),
                attested_stem: None,
            },
            second: gastiz.clone(),
            female: false,
        })
        .expect("i-stem");
    assert_eq!(r_i.nominative, "saligastiz");
    assert!(r_i.warnings[0].message.contains("5 of 5"));

    // u-stem -> stem + u
    let r_u = morph
        .compound_name(&NameRequest {
            language: "gem-pro",
            first: FirstElement {
                lemma: "widuz",
                pos: PartOfSpeech::Noun,
                class: Some("noun.u.m"),
                attested_stem: None,
            },
            second: gastiz.clone(),
            female: false,
        })
        .expect("u-stem");
    assert_eq!(r_u.nominative, "widugastiz");
    assert!(r_u.warnings[0].message.contains("5 of 5"));

    // ja-stem -> stem + a with variant stripping j + i
    let r_ja = morph
        .compound_name(&NameRequest {
            language: "gem-pro",
            first: FirstElement {
                lemma: "harjaz",
                pos: PartOfSpeech::Noun,
                class: Some("noun.ja.m"),
                attested_stem: None,
            },
            second: gastiz.clone(),
            female: false,
        })
        .expect("ja-stem");
    assert_eq!(r_ja.nominative, "harjagastiz");
    assert_eq!(r_ja.first_stem_variants, vec!["hari".to_string()]);
    assert!(r_ja.warnings[0].message.contains("variant: hari-"));

    // o-stem -> stem + ō
    let r_o = morph
        .compound_name(&NameRequest {
            language: "gem-pro",
            first: FirstElement {
                lemma: "gebō",
                pos: PartOfSpeech::Noun,
                class: Some("noun.o.f"),
                attested_stem: None,
            },
            second: gastiz.clone(),
            female: false,
        })
        .expect("o-stem");
    assert_eq!(r_o.nominative, "gebōgastiz");

    // an-stem -> stem + a marked weak evidence
    let r_n = morph
        .compound_name(&NameRequest {
            language: "gem-pro",
            first: FirstElement {
                lemma: "hanô",
                pos: PartOfSpeech::Noun,
                class: Some("noun.an.m"),
                attested_stem: None,
            },
            second: gastiz,
            female: false,
        })
        .expect("an-stem");
    assert_eq!(r_n.nominative, "hanagastiz");
    assert_eq!(
        r_n.first_origin,
        PartOrigin::Rule {
            rule_id: "gem.name.first.n".to_string(),
            weak_evidence: true,
        }
    );
    assert!(r_n.warnings[0].message.contains("weak evidence"));
}

#[test]
fn refuses_unsupported_first_elements() {
    let morph = Morphology::builtin();
    let gastiz = SecondElement {
        lemma: "gastiz",
        class: "noun.i.m",
        gender: Gender::Masc,
        attested_female_lemma: None,
        attested_female_class: None,
    };

    for (lemma, pos, class) in [
        ("beraną", PartOfSpeech::Verb, Some("verb.st.4")),
        ("ek", PartOfSpeech::Pron, Some("pron.full")),
        ("brōþēr", PartOfSpeech::Noun, Some("noun.r")),
        ("swerdą", PartOfSpeech::Noun, None),
        ("lambaz", PartOfSpeech::Noun, Some("noun.z.n")),
        ("hauhį̄", PartOfSpeech::Noun, Some("noun.in.f")),
        ("bōks", PartOfSpeech::Noun, Some("noun.root.s")),
    ] {
        let err = morph
            .compound_name(&NameRequest {
                language: "gem-pro",
                first: FirstElement {
                    lemma,
                    pos,
                    class,
                    attested_stem: None,
                },
                second: gastiz.clone(),
                female: false,
            })
            .expect_err("should refuse");
        assert!(
            matches!(err, MorphError::UnsupportedNameElement { ref part, .. } if part == "first"),
            "unexpected error for {lemma}: {err}"
        );
    }
}

#[test]
fn female_rule_rows_already_feminine_and_refusals() {
    let morph = Morphology::builtin();
    let ansu = FirstElement {
        lemma: "ansuz",
        pos: PartOfSpeech::Noun,
        class: Some("noun.u.m"),
        attested_stem: Some("ansu"),
    };

    // -az -> -ō (noun.o.f)
    let r_a = morph
        .compound_name(&NameRequest {
            language: "gem-pro",
            first: ansu.clone(),
            second: SecondElement {
                lemma: "wulfaz",
                class: "noun.a.m",
                gender: Gender::Masc,
                attested_female_lemma: None,
                attested_female_class: None,
            },
            female: true,
        })
        .expect("-wulfō");
    assert_eq!(r_a.nominative, "ansuwulfō");
    assert_eq!(r_a.class, "noun.o.f");
    assert_eq!(r_a.gender, Gender::Fem);
    assert!(matches!(r_a.second_origin, PartOrigin::Rule { .. }));

    // -jaz -> -jō (noun.jo.f)
    let r_ja = morph
        .compound_name(&NameRequest {
            language: "gem-pro",
            first: ansu.clone(),
            second: SecondElement {
                lemma: "harjaz",
                class: "noun.ja.m",
                gender: Gender::Masc,
                attested_female_lemma: None,
                attested_female_class: None,
            },
            female: true,
        })
        .expect("-harjō");
    assert_eq!(r_ja.nominative, "ansuharjō");
    assert_eq!(r_ja.class, "noun.jo.f");
    assert_eq!(r_ja.gender, Gender::Fem);

    // -ô -> -ǭ (noun.on.f)
    let r_an = morph
        .compound_name(&NameRequest {
            language: "gem-pro",
            first: ansu.clone(),
            second: SecondElement {
                lemma: "hanô",
                class: "noun.an.m",
                gender: Gender::Masc,
                attested_female_lemma: None,
                attested_female_class: None,
            },
            female: true,
        })
        .expect("-hanǭ");
    assert_eq!(r_an.nominative, "ansuhanǭ");
    assert_eq!(r_an.class, "noun.on.f");
    assert_eq!(r_an.gender, Gender::Fem);

    // -iz -> -iz (noun.i.f)
    let r_i = morph
        .compound_name(&NameRequest {
            language: "gem-pro",
            first: ansu.clone(),
            second: SecondElement {
                lemma: "gastiz",
                class: "noun.i.m",
                gender: Gender::Masc,
                attested_female_lemma: None,
                attested_female_class: None,
            },
            female: true,
        })
        .expect("-gastiz f");
    assert_eq!(r_i.nominative, "ansugastiz");
    assert_eq!(r_i.class, "noun.i.f");
    assert_eq!(r_i.gender, Gender::Fem);

    // -uz -> -uz (noun.u.f), plus Rosseland gap warning for -munduz
    let r_u = morph
        .compound_name(&NameRequest {
            language: "gem-pro",
            first: ansu.clone(),
            second: SecondElement {
                lemma: "munduz",
                class: "noun.u.m",
                gender: Gender::Masc,
                attested_female_lemma: None,
                attested_female_class: None,
            },
            female: true,
        })
        .expect("-munduz f");
    assert_eq!(r_u.nominative, "ansumunduz");
    assert_eq!(r_u.class, "noun.u.f");
    assert_eq!(r_u.gender, Gender::Fem);
    assert!(
        r_u.warnings
            .iter()
            .any(|w| w.message.contains("Rosseland") && w.message.contains("agilamundon")),
        "missing Rosseland warning: {:?}",
        r_u.warnings
    );

    // Already feminine endings keep attested status with no warning
    for (lemma, class) in [("hildiz", "noun.i.f"), ("bergō", "noun.o.f")] {
        let r = morph
            .compound_name(&NameRequest {
                language: "gem-pro",
                first: ansu.clone(),
                second: SecondElement {
                    lemma,
                    class,
                    gender: Gender::Fem,
                    attested_female_lemma: None,
                    attested_female_class: None,
                },
                female: true,
            })
            .expect("already fem");
        assert_eq!(r.second_origin, PartOrigin::Attested);
        assert!(r.warnings.is_empty());
    }

    // -rīks --female is refused
    let err = morph
        .compound_name(&NameRequest {
            language: "gem-pro",
            first: ansu.clone(),
            second: SecondElement {
                lemma: "rīks",
                class: "noun.root.s",
                gender: Gender::Masc,
                attested_female_lemma: None,
                attested_female_class: None,
            },
            female: true,
        })
        .expect_err("rīks female should refuse");
    assert!(matches!(err, MorphError::UnsupportedNameElement { part, .. } if part == "second"));

    // SecondElement rejects verb classes and gender mismatches
    let err = morph
        .compound_name(&NameRequest {
            language: "gem-pro",
            first: ansu.clone(),
            second: SecondElement {
                lemma: "beraną",
                class: "verb.st.4",
                gender: Gender::Masc,
                attested_female_lemma: None,
                attested_female_class: None,
            },
            female: false,
        })
        .expect_err("verb second element refused");
    assert!(matches!(err, MorphError::UnsupportedNameElement { part, .. } if part == "second"));

    let err = morph
        .compound_name(&NameRequest {
            language: "gem-pro",
            first: ansu.clone(),
            second: SecondElement {
                lemma: "waldaz",
                class: "noun.a.m",
                gender: Gender::Neut,
                attested_female_lemma: None,
                attested_female_class: None,
            },
            female: true,
        })
        .expect_err("gender mismatch refused");
    assert!(matches!(err, MorphError::UnsupportedNameElement { part, .. } if part == "second"));

    // Half-pair attested female override is refused
    let err = morph
        .compound_name(&NameRequest {
            language: "gem-pro",
            first: ansu.clone(),
            second: SecondElement {
                lemma: "wulfaz",
                class: "noun.a.m",
                gender: Gender::Masc,
                attested_female_lemma: Some("wulfō"),
                attested_female_class: None,
            },
            female: true,
        })
        .expect_err("half-pair female override refused");
    assert!(matches!(err, MorphError::UnsupportedNameElement { part, .. } if part == "second"));

    // Full attested female override emits a warning and enforces feminine class
    let r_att_f = morph
        .compound_name(&NameRequest {
            language: "gem-pro",
            first: ansu.clone(),
            second: SecondElement {
                lemma: "wulfaz",
                class: "noun.a.m",
                gender: Gender::Masc,
                attested_female_lemma: Some("wulfō"),
                attested_female_class: Some("noun.o.f"),
            },
            female: true,
        })
        .expect("attested female override");
    assert_eq!(r_att_f.warnings.len(), 1);
    assert_eq!(r_att_f.warnings[0].rule_id, "attested_female");

    let err = morph
        .compound_name(&NameRequest {
            language: "gem-pro",
            first: ansu,
            second: SecondElement {
                lemma: "wulfaz",
                class: "noun.a.m",
                gender: Gender::Masc,
                attested_female_lemma: Some("wulfaz"),
                attested_female_class: Some("noun.a.m"),
            },
            female: true,
        })
        .expect_err("non-feminine attested female class refused");
    assert!(matches!(err, MorphError::UnsupportedNameElement { part, .. } if part == "second"));
}

#[test]
fn names_toml_validates_against_schema() {
    #[cfg(feature = "authoring")]
    wurda_morphology::authoring::validate_names_toml(
        "gem-pro/names.toml",
        include_str!("../data/gem-pro/names.toml"),
    )
    .expect("names.toml matches names.schema.json");
}

#[cfg(feature = "authoring")]
#[test]
fn compiler_rejects_unknown_fields_and_classes_in_names_toml() {
    use wurda_morphology::authoring::compiler::{LanguageSources, compile_sources};
    let bad_field = include_str!("../data/gem-pro/names.toml")
        .replace("variant_append = \"i\"", "varient_append = \"i\"");
    let data_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    let tags = std::fs::read_to_string(data_dir.join("tags.toml")).expect("tags");
    let rules = std::fs::read_to_string(data_dir.join("gem-pro/rules.toml")).expect("rules");
    let accepted = std::fs::read_to_string(data_dir.join("gem-pro/accepted.toml")).expect("acc");
    let nouns = std::fs::read_to_string(data_dir.join("gem-pro/nouns.toml")).expect("nouns");
    let tables = [("gem-pro/nouns.toml", nouns.as_str())];
    assert!(
        compile_sources(
            "test",
            "tags.toml",
            &tags,
            &[LanguageSources {
                language: "gem-pro",
                rules_file: ("gem-pro/rules.toml", &rules),
                accepted_file: ("gem-pro/accepted.toml", &accepted),
                names_file: Some(("gem-pro/names.toml", &bad_field)),
                tables: &tables,
            }],
        )
        .is_err()
    );

    let bad_class = include_str!("../data/gem-pro/names.toml").replace(
        "target_class = \"noun.o.f\"",
        "target_class = \"noun.bogus\"",
    );
    assert!(
        compile_sources(
            "test",
            "tags.toml",
            &tags,
            &[LanguageSources {
                language: "gem-pro",
                rules_file: ("gem-pro/rules.toml", &rules),
                accepted_file: ("gem-pro/accepted.toml", &accepted),
                names_file: Some(("gem-pro/names.toml", &bad_class)),
                tables: &tables,
            }],
        )
        .is_err()
    );
}
