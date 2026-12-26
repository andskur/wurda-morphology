//! Integration tests for Old English paradigm generation. Expected forms are the ones that the
//! pinned English Wiktionary Old English extract lists for the same words.

use wurda_morphology::Morphology;
use wurda_morphology::analyse::AnalyseRequest;
use wurda_morphology::generate::GenerateRequest;
use wurda_morphology::tables::PrincipalParts;
use wurda_morphology::tags::Slot;

fn table(lemma: &str, class: &str, stems: Option<&PrincipalParts>) -> Vec<(String, Vec<String>)> {
    Morphology::builtin()
        .generate(&GenerateRequest {
            language: "ang",
            lemma,
            class,
            gender: None,
            stems,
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
        .collect()
}

fn check(lemma: &str, class: &str, stems: Option<&PrincipalParts>, expected: &[(&str, &[&str])]) {
    let rows = table(lemma, class, stems);
    for (slot, forms) in expected {
        let slot = Slot::parse(slot).expect("slot").to_string();
        let got = rows
            .iter()
            .find(|(s, _)| *s == slot)
            .unwrap_or_else(|| panic!("{lemma}: no {slot}"));
        assert_eq!(got.1, *forms, "{lemma} {slot}");
    }
}

const NOUN: [&str; 8] = [
    "Case=Nom|Number=Sing",
    "Case=Acc|Number=Sing",
    "Case=Gen|Number=Sing",
    "Case=Dat|Number=Sing",
    "Case=Nom|Number=Plur",
    "Case=Acc|Number=Plur",
    "Case=Gen|Number=Plur",
    "Case=Dat|Number=Plur",
];

#[test]
fn nouns_match_wiktionary() {
    // https://en.wiktionary.org/wiki/dene
    check(
        "dene",
        "noun.i.f",
        None,
        &[
            ("Case=Acc|Number=Sing", &["dene"]),
            ("Case=Nom|Number=Plur", &["dene", "dena"]),
            ("Case=Gen|Number=Plur", &["dena"]),
            ("Case=Dat|Number=Plur", &["denum"]),
        ],
    );
    let cases: [(&str, &str, [&[&str]; 8]); 9] = [
        (
            "stān",
            "noun.a.m",
            [
                &["stān"],
                &["stān"],
                &["stānes"],
                &["stāne"],
                &["stānas"],
                &["stānas"],
                &["stāna"],
                &["stānum"],
            ],
        ),
        (
            "dæġ",
            "noun.a.m",
            [
                &["dæġ"],
                &["dæġ"],
                &["dæġes"],
                &["dæġe"],
                &["dagas"],
                &["dagas"],
                &["daga"],
                &["dagum"],
            ],
        ),
        (
            "word",
            "noun.a.n",
            [
                &["word"],
                &["word"],
                &["wordes"],
                &["worde"],
                &["word"],
                &["word"],
                &["worda"],
                &["wordum"],
            ],
        ),
        (
            "rīċe",
            "noun.ja.n",
            [
                &["rīċe"],
                &["rīċe"],
                &["rīċes"],
                &["rīċe"],
                &["rīċu"],
                &["rīċu"],
                &["rīċa"],
                &["rīċum"],
            ],
        ),
        (
            "beorhtnes",
            "noun.o-nes.f",
            [
                &["beorhtnes"],
                &["beorhtnesse"],
                &["beorhtnesse"],
                &["beorhtnesse"],
                &["beorhtnessa", "beorhtnesse"],
                &["beorhtnessa", "beorhtnesse"],
                &["beorhtnessa"],
                &["beorhtnessum"],
            ],
        ),
        (
            "sunu",
            "noun.u.m",
            [
                &["sunu"],
                &["sunu"],
                &["suna"],
                &["suna"],
                &["suna"],
                &["suna"],
                &["suna"],
                &["sunum"],
            ],
        ),
        (
            "guma",
            "noun.n.m",
            [
                &["guma"],
                &["guman"],
                &["guman"],
                &["guman"],
                &["guman"],
                &["guman"],
                &["gumena"],
                &["gumum"],
            ],
        ),
        (
            "heorte",
            "noun.n.f",
            [
                &["heorte"],
                &["heortan"],
                &["heortan"],
                &["heortan"],
                &["heortan"],
                &["heortan"],
                &["heortena"],
                &["heortum"],
            ],
        ),
        (
            "būend",
            "noun.nd.m",
            [
                &["būend"],
                &["būend"],
                &["būendes"],
                &["būende"],
                &["būend", "būende", "būendas"],
                &["būend", "būende", "būendas"],
                &["būendra"],
                &["būendum"],
            ],
        ),
    ];
    for (lemma, class, forms) in cases {
        let expected: Vec<(&str, &[&str])> = NOUN.into_iter().zip(forms).collect();
        check(lemma, class, None, &expected);
    }
}

#[test]
fn wa_stems_have_a_plural() {
    // https://en.wiktionary.org/wiki/bealu and https://en.wiktionary.org/wiki/bearu
    for (lemma, class, forms) in [
        (
            "bealu",
            "noun.wa.n",
            [
                "bealu", "bealu", "bealwes", "bealwe", "bealu", "bealu", "bealwa", "bealwum",
            ],
        ),
        (
            "bearu",
            "noun.wa.m",
            [
                "bearu", "bearu", "bearwes", "bearwe", "bearwas", "bearwas", "bearwa", "bearwum",
            ],
        ),
    ] {
        for (slot, form) in NOUN.iter().zip(forms) {
            check(lemma, class, None, &[(slot, &[form])]);
        }
    }
}

#[test]
fn adjectives_match_wiktionary() {
    check(
        "gōd",
        "adj.a",
        None,
        &[
            ("Case=Nom|Gender=Fem|Number=Sing|Strength=Strong", &["gōd"]),
            (
                "Case=Acc|Gender=Masc|Number=Sing|Strength=Strong",
                &["gōdne"],
            ),
            (
                "Case=Ins|Gender=Masc|Number=Sing|Strength=Strong",
                &["gōde"],
            ),
            (
                "Case=Gen|Gender=Fem|Number=Plur|Strength=Weak",
                &["gōdra", "gōdena"],
            ),
        ],
    );
    check(
        "glæd",
        "adj.a-u",
        None,
        &[
            (
                "Case=Nom|Gender=Fem|Number=Sing|Strength=Strong",
                &["gladu", "glado"],
            ),
            (
                "Case=Acc|Gender=Masc|Number=Sing|Strength=Strong",
                &["glædne"],
            ),
            (
                "Case=Gen|Gender=Masc|Number=Sing|Strength=Strong",
                &["glades"],
            ),
        ],
    );
    check(
        "mōdiġ",
        "adj.ig",
        None,
        &[
            (
                "Case=Gen|Gender=Masc|Number=Sing|Strength=Strong",
                &["mōdiġes", "mōdġes"],
            ),
            (
                "Case=Gen|Gender=Masc|Number=Plur|Strength=Weak",
                &["mōdiġra", "mōdiġena", "mōdġena"],
            ),
        ],
    );
}

#[test]
fn verbs_match_wiktionary() {
    check(
        "lufian",
        "verb.wk.2",
        None,
        &[
            ("Case=Dat|VerbForm=Inf", &["lufienne"]),
            (
                "Mood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["lufiġe"],
            ),
            (
                "Mood=Ind|Number=Plur|Tense=Pres|VerbForm=Fin|Voice=Act",
                &["lufiaþ"],
            ),
            (
                "Mood=Sub|Number=Plur|Tense=Past|VerbForm=Fin|Voice=Act",
                &["lufoden"],
            ),
            ("Tense=Past|VerbForm=Part", &["lufod"]),
        ],
    );
    let past = "Mood=Ind|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act";
    check("dēman", "verb.wk.1", None, &[(past, &["dēmde"])]);
    check("cyssan", "verb.wk.1", None, &[(past, &["cyste"])]);
    check("līxan", "verb.wk.1", None, &[(past, &["līxte"])]);
    check("hǣtan", "verb.wk.1", None, &[(past, &["hǣtte"])]);
    check("sendan", "verb.wk.1", None, &[(past, &["sende"])]);
    check("nerian", "verb.wk.1.r", None, &[(past, &["nerede"])]);
    let singan = PrincipalParts {
        present: "sing".to_owned(),
        past_sing: "sang".to_owned(),
        past_plur: "sung".to_owned(),
        past_participle: "sung".to_owned(),
    };
    check(
        "singan",
        "verb.st.3",
        Some(&singan),
        &[
            (past, &["sang"]),
            (
                "Mood=Ind|Number=Plur|Tense=Past|VerbForm=Fin|Voice=Act",
                &["sungon"],
            ),
            ("Tense=Past|VerbForm=Part", &["sungen"]),
        ],
    );
}

#[test]
fn inflected_forms_lead_back_to_the_word() {
    for (form, lemma, class) in [
        ("stānas", "stān", "noun.a.m"),
        ("dagas", "dæġ", "noun.a.m"),
        ("lufode", "lufian", "verb.wk.2"),
        ("gumena", "guma", "noun.n.m"),
    ] {
        let hits = Morphology::builtin()
            .analyse(&AnalyseRequest {
                language: "ang",
                form,
                max: 20,
            })
            .expect("analyse");
        assert!(
            hits.iter().any(|h| h.lemma == lemma && h.class == class),
            "{form}: {hits:?}"
        );
    }
}

#[test]
fn adjective_endings_simplify_stem_consonants() {
    const GEN: &str = "Case=Gen|Gender=Fem|Number=Sing|Strength=Strong";
    const ACC: &str = "Case=Acc|Gender=Masc|Number=Sing|Strength=Strong";
    check(
        "eall",
        "adj.a",
        None,
        &[(GEN, &["ealre"]), (ACC, &["ealne"])],
    );
    check("ġewiss", "adj.a", None, &[(GEN, &["ġewisre"])]);
    check("þynne", "adj.ja", None, &[(GEN, &["þynre"])]);
    check("wælġīfre", "adj.ja", None, &[(GEN, &["wælġīfre"])]);
    check("clǣnlīċ", "adj.a", None, &[(GEN, &["clǣnlīcre"])]);
}
