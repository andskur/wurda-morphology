//! Integration tests for Old Frisian paradigm generation. Every table in
//! `tests/wiktionary/ofs-tables.jsonl` comes from the pinned English Wiktionary extract.

#![cfg(feature = "authoring")]

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use wurda_morphology::Morphology;
use wurda_morphology::analyse::AnalyseRequest;
use wurda_morphology::generate::GenerateRequest;
use wurda_morphology::tables::PrincipalParts;
use wurda_morphology::tags::Slot;

const TABLES: &str = include_str!("wiktionary/ofs-tables.jsonl");

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|a| {
            a.iter()
                .map(|x| x.as_str().expect("string").to_owned())
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn every_regular_wiktionary_table_is_generated_exactly() {
    let morph = Morphology::builtin();
    let mut classes = BTreeSet::new();
    let mut tables = 0;
    for line in TABLES.lines() {
        let t: Value = serde_json::from_str(line).expect("json");
        let lemma = t["lemma"].as_str().expect("lemma");
        let class = t["class"].as_str().expect("class");
        let stems = strings(&t["stems"]);
        let parts = (stems.len() == 4).then(|| PrincipalParts {
            present: stems[0].clone(),
            past_sing: stems[1].clone(),
            past_plur: stems[2].clone(),
            past_participle: stems[3].clone(),
        });
        let got: BTreeMap<String, Vec<String>> = morph
            .generate(&GenerateRequest {
                language: "ofs",
                lemma,
                class,
                gender: None,
                stems: parts.as_ref(),
                overrides: &[],
            })
            .unwrap_or_else(|e| panic!("{lemma} {class}: {e}"))
            .rows
            .into_iter()
            .map(|r| {
                (
                    r.slot.to_string(),
                    r.forms.into_iter().map(|f| f.text).collect(),
                )
            })
            .collect();
        let want: BTreeMap<String, Vec<String>> = t["forms"]
            .as_object()
            .expect("forms")
            .iter()
            .map(|(slot, forms)| {
                let slot = Slot::parse(slot).expect("slot").to_string();
                let mut forms = strings(forms);
                if slot == "Tense=Past|VerbForm=Part" {
                    // Wiktionary lists the participle with e- first; the tables leave it out.
                    assert_eq!(forms[0], format!("e{}", forms[1]), "{lemma}");
                    forms.remove(0);
                }
                (slot, forms)
            })
            .collect();
        assert_eq!(got, want, "{lemma} {class}");
        classes.insert(class.to_owned());
        tables += 1;
    }
    assert_eq!(tables, 149);
    // Every Old Frisian class is checked against at least one word.
    let all: BTreeSet<String> = morph
        .classes("ofs")
        .expect("ofs classes")
        .iter()
        .map(|c| c.id.clone())
        .collect();
    assert_eq!(classes, all);
}

#[test]
fn analyses_an_inflected_form() {
    let found = Morphology::builtin()
        .analyse(&AnalyseRequest {
            language: "ofs",
            form: "hundum",
            max: 20,
        })
        .expect("analyse");
    assert!(
        found
            .iter()
            .any(|a| a.lemma == "hund" && a.class == "noun.a.m"),
        "{found:?}"
    );
}
