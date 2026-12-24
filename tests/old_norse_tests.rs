//! Integration tests for Old Norse paradigm generation, attached articles, `-sk` forms,
//! etymological `runic_text` (`ʀ`), and morphological analysis round-trips.

use wurda_morphology::Morphology;
use wurda_morphology::analyse::AnalyseRequest;
use wurda_morphology::generate::GenerateRequest;
use wurda_morphology::tables::{Form, Origin, Override, PrincipalParts, Row};
use wurda_morphology::tags::{Gender, Slot};

fn slot_forms(paradigm: &wurda_morphology::tables::Paradigm, slot: &str) -> Vec<String> {
    let target = Slot::parse(slot).unwrap_or_else(|e| panic!("bad slot {slot}: {e}"));
    paradigm
        .rows
        .iter()
        .find(|r| r.slot == target)
        .unwrap_or_else(|| panic!("missing slot {slot} in {}", paradigm.lemma))
        .forms
        .iter()
        .map(|f| f.text.clone())
        .collect()
}

fn slot_runic(paradigm: &wurda_morphology::tables::Paradigm, slot: &str) -> Vec<Option<String>> {
    let target = Slot::parse(slot).unwrap_or_else(|e| panic!("bad slot {slot}: {e}"));
    paradigm
        .rows
        .iter()
        .find(|r| r.slot == target)
        .unwrap_or_else(|| panic!("missing slot {slot} in {}", paradigm.lemma))
        .forms
        .iter()
        .map(|f| f.runic_text.clone())
        .collect()
}

#[test]
fn old_norse_nouns_attached_articles_and_runic_r() {
    let morph = Morphology::builtin();

    // ulfr: masculine a-stem with etymological -ʀ in Nom Sg/Pl (display stays r)
    let ulfr = morph
        .generate(&GenerateRequest {
            language: "non",
            lemma: "ulfr",
            class: "noun.a.m",
            gender: Some(Gender::Masc),
            stems: None,
            overrides: &[],
        })
        .expect("ulfr");
    assert_eq!(ulfr.rows.len(), 16);
    assert_eq!(
        slot_forms(&ulfr, "Case=Nom|Definite=Ind|Number=Sing"),
        vec!["ulfr"]
    );
    assert_eq!(
        slot_runic(&ulfr, "Case=Nom|Definite=Ind|Number=Sing"),
        vec![Some("ulfʀ".to_string())]
    );
    assert_eq!(
        slot_forms(&ulfr, "Case=Nom|Definite=Def|Number=Sing"),
        vec!["ulfrinn"]
    );
    assert_eq!(
        slot_runic(&ulfr, "Case=Nom|Definite=Def|Number=Sing"),
        vec![Some("ulfʀinn".to_string())]
    );
    assert_eq!(
        slot_forms(&ulfr, "Case=Acc|Definite=Ind|Number=Sing"),
        vec!["ulf"]
    );
    assert_eq!(
        slot_runic(&ulfr, "Case=Acc|Definite=Ind|Number=Sing"),
        vec![None]
    );
    assert_eq!(
        slot_forms(&ulfr, "Case=Nom|Definite=Ind|Number=Plur"),
        vec!["ulfar"]
    );
    assert_eq!(
        slot_runic(&ulfr, "Case=Nom|Definite=Ind|Number=Plur"),
        vec![Some("ulfaʀ".to_string())]
    );
    assert_eq!(
        slot_forms(&ulfr, "Case=Nom|Definite=Def|Number=Plur"),
        vec!["ulfarnir"]
    );
    assert_eq!(
        slot_runic(&ulfr, "Case=Nom|Definite=Def|Number=Plur"),
        vec![Some("ulfaʀniʀ".to_string())]
    );

    // sverð: neuter a-stem with attached article sverðit
    let sverd = morph
        .generate(&GenerateRequest {
            language: "non",
            lemma: "sverð",
            class: "noun.a.n",
            gender: Some(Gender::Neut),
            stems: None,
            overrides: &[],
        })
        .expect("sverð");
    assert_eq!(
        slot_forms(&sverd, "Case=Nom|Definite=Ind|Number=Sing"),
        vec!["sverð"]
    );
    assert_eq!(
        slot_forms(&sverd, "Case=Nom|Definite=Def|Number=Sing"),
        vec!["sverðit"]
    );
    assert_eq!(
        slot_forms(&sverd, "Case=Nom|Definite=Def|Number=Plur"),
        vec!["sverðin"]
    );

    // armr: u-umlaut in Dat Pl (ǫrmum / ǫrmunum)
    let armr = morph
        .generate(&GenerateRequest {
            language: "non",
            lemma: "armr",
            class: "noun.a.m",
            gender: Some(Gender::Masc),
            stems: None,
            overrides: &[],
        })
        .expect("armr");
    assert_eq!(
        slot_forms(&armr, "Case=Dat|Definite=Ind|Number=Plur"),
        vec!["ǫrmum"]
    );
    assert_eq!(
        slot_forms(&armr, "Case=Dat|Definite=Def|Number=Plur"),
        vec!["ǫrmunum"]
    );

    // land: ghost-u umlaut in Nom/Acc Pl (lǫnd / lǫndin) and Dat Pl (lǫndum)
    let land = morph
        .generate(&GenerateRequest {
            language: "non",
            lemma: "land",
            class: "noun.a.n",
            gender: Some(Gender::Neut),
            stems: None,
            overrides: &[],
        })
        .expect("land");
    assert_eq!(
        slot_forms(&land, "Case=Nom|Definite=Ind|Number=Plur"),
        vec!["lǫnd"]
    );
    assert_eq!(
        slot_forms(&land, "Case=Nom|Definite=Def|Number=Plur"),
        vec!["lǫndin"]
    );
    assert_eq!(
        slot_forms(&land, "Case=Dat|Definite=Ind|Number=Plur"),
        vec!["lǫndum"]
    );

    // konungr: etymological konungʀ
    let konungr = morph
        .generate(&GenerateRequest {
            language: "non",
            lemma: "konungr",
            class: "noun.a.m",
            gender: Some(Gender::Masc),
            stems: None,
            overrides: &[],
        })
        .expect("konungr");
    assert_eq!(
        slot_forms(&konungr, "Case=Nom|Definite=Ind|Number=Sing"),
        vec!["konungr"]
    );
    assert_eq!(
        slot_runic(&konungr, "Case=Nom|Definite=Ind|Number=Sing"),
        vec![Some("konungʀ".to_string())]
    );

    // saga: feminine on-stem with u-umlaut in oblique sg (sǫgu)
    let saga = morph
        .generate(&GenerateRequest {
            language: "non",
            lemma: "saga",
            class: "noun.on.f",
            gender: Some(Gender::Fem),
            stems: None,
            overrides: &[],
        })
        .expect("saga");
    assert_eq!(
        slot_forms(&saga, "Case=Nom|Definite=Ind|Number=Sing"),
        vec!["saga"]
    );
    assert_eq!(
        slot_forms(&saga, "Case=Acc|Definite=Ind|Number=Sing"),
        vec!["sǫgu"]
    );
    assert_eq!(
        slot_forms(&saga, "Case=Acc|Definite=Def|Number=Sing"),
        vec!["sǫguna"]
    );
    assert_eq!(
        slot_forms(&saga, "Case=Gen|Definite=Ind|Number=Plur"),
        vec!["sagna"]
    );

    // steinn, íss: assimilated -nn / -ss masculine a-stems
    let steinn = morph
        .generate(&GenerateRequest {
            language: "non",
            lemma: "steinn",
            class: "noun.a-nn.m",
            gender: Some(Gender::Masc),
            stems: None,
            overrides: &[],
        })
        .expect("steinn");
    assert_eq!(
        slot_forms(&steinn, "Case=Nom|Definite=Ind|Number=Sing"),
        vec!["steinn"]
    );
    assert_eq!(
        slot_forms(&steinn, "Case=Acc|Definite=Ind|Number=Sing"),
        vec!["stein"]
    );
    assert_eq!(
        slot_forms(&steinn, "Case=Nom|Definite=Ind|Number=Plur"),
        vec!["steinar"]
    );

    let iss = morph
        .generate(&GenerateRequest {
            language: "non",
            lemma: "íss",
            class: "noun.a-ss.m",
            gender: Some(Gender::Masc),
            stems: None,
            overrides: &[],
        })
        .expect("íss");
    assert_eq!(
        slot_forms(&iss, "Case=Nom|Definite=Ind|Number=Sing"),
        vec!["íss"]
    );
    assert_eq!(
        slot_forms(&iss, "Case=Acc|Definite=Ind|Number=Sing"),
        vec!["ís"]
    );
    assert_eq!(
        slot_forms(&iss, "Case=Dat|Definite=Ind|Number=Sing"),
        vec!["ísi"]
    );

    // lykill: disyllabic -ill syncope in Dat Sg / Pl while preserving Acc Def Sg lykilinn
    let lykill = morph
        .generate(&GenerateRequest {
            language: "non",
            lemma: "lykill",
            class: "noun.a-ll.m",
            gender: Some(Gender::Masc),
            stems: None,
            overrides: &[],
        })
        .expect("lykill");
    assert_eq!(
        slot_forms(&lykill, "Case=Acc|Definite=Def|Number=Sing"),
        vec!["lykilinn"]
    );
    assert_eq!(
        slot_forms(&lykill, "Case=Dat|Definite=Ind|Number=Sing"),
        vec!["lykli"]
    );
    assert_eq!(
        slot_forms(&lykill, "Case=Nom|Definite=Ind|Number=Plur"),
        vec!["lyklar"]
    );

    // maðr: full_override irregular consonant stem
    let madr = morph
        .generate(&GenerateRequest {
            language: "non",
            lemma: "maðr",
            class: "noun.c1.m",
            gender: Some(Gender::Masc),
            stems: None,
            overrides: &[Override::Full {
                rows: vec![
                    Row {
                        slot: Slot::parse("Case=Nom|Definite=Ind|Number=Sing").unwrap(),
                        forms: vec![Form {
                            text: "maðr".to_string(),
                            runic_text: Some("maðʀ".to_string()),
                            origin: Origin::Override,
                            rules: vec![],
                        }],
                    },
                    Row {
                        slot: Slot::parse("Case=Nom|Definite=Ind|Number=Plur").unwrap(),
                        forms: vec![Form {
                            text: "menn".to_string(),
                            runic_text: None,
                            origin: Origin::Override,
                            rules: vec![],
                        }],
                    },
                ],
            }],
        })
        .expect("maðr");
    assert_eq!(
        slot_forms(&madr, "Case=Nom|Definite=Ind|Number=Sing"),
        vec!["maðr"]
    );
    assert_eq!(
        slot_runic(&madr, "Case=Nom|Definite=Ind|Number=Sing"),
        vec![Some("maðʀ".to_string())]
    );
    assert_eq!(
        slot_forms(&madr, "Case=Nom|Definite=Ind|Number=Plur"),
        vec!["menn"]
    );
}

#[test]
fn old_norse_verbs_active_and_mediopassive_sk() {
    let morph = Morphology::builtin();

    // kalla: weak class 2 with u-umlaut and -sk mediopassive forms
    let kalla = morph
        .generate(&GenerateRequest {
            language: "non",
            lemma: "kalla",
            class: "verb.wk.2",
            gender: None,
            stems: None,
            overrides: &[],
        })
        .expect("kalla");
    assert_eq!(kalla.rows.len(), 60);
    assert_eq!(
        slot_forms(
            &kalla,
            "Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act"
        ),
        vec!["kǫllum"]
    );
    assert_eq!(
        slot_forms(
            &kalla,
            "Mood=Ind|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act"
        ),
        vec!["kǫlluðum"]
    );
    assert_eq!(
        slot_forms(&kalla, "VerbForm=Inf|Voice=Mid"),
        vec!["kallask"]
    );
    assert_eq!(
        slot_forms(&kalla, "Tense=Past|VerbForm=Part|Voice=Mid"),
        vec!["kallazk"]
    );
    assert_eq!(
        slot_forms(
            &kalla,
            "Mood=Ind|Number=Plur|Person=2|Tense=Past|VerbForm=Fin|Voice=Mid"
        ),
        vec!["kǫlluðuzk"]
    );

    // bera: strong class 4 with principal parts and -sk forms (bersk, barzk, bǫ́rumk)
    let bera = morph
        .generate(&GenerateRequest {
            language: "non",
            lemma: "bera",
            class: "verb.st",
            gender: None,
            stems: Some(&PrincipalParts {
                present: "ber".to_string(),
                past_sing: "bar".to_string(),
                past_plur: "bǫ́r".to_string(),
                past_participle: "bor".to_string(),
            }),
            overrides: &[],
        })
        .expect("bera");
    assert_eq!(
        slot_forms(
            &bera,
            "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act"
        ),
        vec!["ber"]
    );
    assert_eq!(
        slot_forms(
            &bera,
            "Mood=Ind|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act"
        ),
        vec!["bar"]
    );
    assert_eq!(
        slot_forms(
            &bera,
            "Mood=Ind|Number=Plur|Person=3|Tense=Past|VerbForm=Fin|Voice=Act"
        ),
        vec!["bǫ́ru"]
    );
    assert_eq!(
        slot_forms(&bera, "Tense=Past|VerbForm=Part"),
        vec!["borinn"]
    );
    assert_eq!(slot_forms(&bera, "VerbForm=Inf|Voice=Mid"), vec!["berask"]);
    assert_eq!(
        slot_forms(
            &bera,
            "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Mid"
        ),
        vec!["bersk"]
    );
    assert_eq!(
        slot_forms(
            &bera,
            "Mood=Ind|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Mid"
        ),
        vec!["bǫ́rumk"]
    );
    assert_eq!(
        slot_forms(
            &bera,
            "Mood=Ind|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Mid"
        ),
        vec!["barzk"]
    );

    // dœma: weak class 1 long (dœm / dœmi imperative, dœmzk past part mid)
    let doema = morph
        .generate(&GenerateRequest {
            language: "non",
            lemma: "dœma",
            class: "verb.wk.1.long",
            gender: None,
            stems: Some(&PrincipalParts {
                present: "dœm".to_string(),
                past_sing: "dœmd".to_string(),
                past_plur: "dœmd".to_string(),
                past_participle: "dœmd".to_string(),
            }),
            overrides: &[],
        })
        .expect("dœma");
    assert_eq!(
        slot_forms(
            &doema,
            "Mood=Imp|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act"
        ),
        vec!["dœm", "dœmi"]
    );
    assert_eq!(
        slot_forms(&doema, "Tense=Past|VerbForm=Part"),
        vec!["dœmdr"]
    );
    assert_eq!(
        slot_forms(&doema, "Tense=Past|VerbForm=Part|Voice=Mid"),
        vec!["dœmzk"]
    );

    // telja: weak class 1 short (taldr, talzk, tǫldum)
    let telja = morph
        .generate(&GenerateRequest {
            language: "non",
            lemma: "telja",
            class: "verb.wk.1.short",
            gender: None,
            stems: Some(&PrincipalParts {
                present: "tel".to_string(),
                past_sing: "tald".to_string(),
                past_plur: "tald".to_string(),
                past_participle: "tald".to_string(),
            }),
            overrides: &[],
        })
        .expect("telja");
    assert_eq!(
        slot_forms(&telja, "Tense=Past|VerbForm=Part"),
        vec!["taldr"]
    );
    assert_eq!(
        slot_forms(&telja, "Tense=Past|VerbForm=Part|Voice=Mid"),
        vec!["talzk"]
    );
    assert_eq!(
        slot_forms(
            &telja,
            "Mood=Ind|Number=Plur|Person=1|Tense=Past|VerbForm=Fin|Voice=Act"
        ),
        vec!["tǫldum"]
    );
}

#[test]
fn old_norse_adjectives_and_analyser_roundtrip() {
    let morph = Morphology::builtin();

    let godr = morph
        .generate(&GenerateRequest {
            language: "non",
            lemma: "góðr",
            class: "adj.a",
            gender: None,
            stems: None,
            overrides: &[],
        })
        .expect("góðr");
    assert_eq!(
        slot_forms(&godr, "Case=Nom|Gender=Masc|Number=Sing|Strength=Strong"),
        vec!["góðr"]
    );
    assert_eq!(
        slot_runic(&godr, "Case=Nom|Gender=Masc|Number=Sing|Strength=Strong"),
        vec![Some("góðʀ".to_string())]
    );
    assert_eq!(
        slot_forms(&godr, "Case=Nom|Gender=Masc|Number=Sing|Strength=Weak"),
        vec!["góði"]
    );
    assert_eq!(slot_forms(&godr, "Degree=Cmp"), vec!["góðari"]);

    let analyses = morph
        .analyse(&AnalyseRequest {
            language: "non",
            form: "sverðit",
            max: 20,
        })
        .expect("analyse sverðit");
    assert!(
        analyses
            .iter()
            .any(|a| a.lemma == "sverð" && a.class == "noun.a.n"),
        "expected sverð noun.a.n in {analyses:?}"
    );
}
