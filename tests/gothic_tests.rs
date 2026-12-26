//! Tests for the Gothic tables in `data/got/`. The expected forms are those of English Wiktionary.

use wurda_morphology::Morphology;
use wurda_morphology::generate::GenerateRequest;
use wurda_morphology::tables::{Paradigm, PrincipalParts};
use wurda_morphology::tags::{Gender, Slot};

fn table(
    lemma: &str,
    class: &str,
    gender: Option<Gender>,
    stems: Option<[&str; 4]>,
) -> Result<Paradigm, String> {
    let stems = stems.map(
        |[present, past_sing, past_plur, past_participle]| PrincipalParts {
            present: present.to_owned(),
            past_sing: past_sing.to_owned(),
            past_plur: past_plur.to_owned(),
            past_participle: past_participle.to_owned(),
        },
    );
    Morphology::builtin()
        .generate(&GenerateRequest {
            language: "got",
            lemma,
            class,
            gender,
            stems: stems.as_ref(),
            overrides: &[],
        })
        .map_err(|e| e.to_string())
}

fn forms(paradigm: &Paradigm, slot: &str) -> Vec<String> {
    let slot = Slot::parse(slot).expect("slot");
    paradigm
        .rows
        .iter()
        .find(|r| r.slot == slot)
        .unwrap_or_else(|| panic!("no slot {slot}"))
        .forms
        .iter()
        .map(|f| f.text.clone())
        .collect()
}

fn noun(lemma: &str, class: &str, gender: Gender) -> Vec<String> {
    let table = table(lemma, class, Some(gender), None).expect(lemma);
    let mut out = Vec::new();
    for number in ["Sing", "Plur"] {
        for case in ["Nom", "Acc", "Gen", "Dat"] {
            out.extend(forms(&table, &format!("Case={case}|Number={number}")));
        }
    }
    out
}

#[test]
fn nouns() {
    assert_eq!(
        noun("wulfs", "noun.a.m", Gender::Masc),
        [
            "wulfs", "wulf", "wulfis", "wulfa", "wulfōs", "wulfans", "wulfē", "wulfam"
        ]
    );
    // The stem ends in b, which is f at the end of the word and before s.
    assert_eq!(
        noun("hlaifs", "noun.a-b.m", Gender::Masc),
        [
            "hlaifs", "hlaif", "hlaibis", "hlaiba", "hlaibōs", "hlaibans", "hlaibē", "hlaibam"
        ]
    );
    assert_eq!(
        noun("haubiþ", "noun.a-d.n", Gender::Neut),
        [
            "haubiþ", "haubiþ", "haubidis", "haubida", "haubida", "haubida", "haubidē", "haubidam"
        ]
    );
    // No -s after r with a short vowel.
    assert_eq!(
        noun("wair", "noun.a-0.m", Gender::Masc)[..3],
        ["wair", "wair", "wairis"]
    );
    // Short stems have -ji-, long stems -ei-.
    assert_eq!(noun("harjis", "noun.ja.m", Gender::Masc)[2], "harjis");
    assert_eq!(
        noun("hairdeis", "noun.ja-ei.m", Gender::Masc)[2],
        "hairdeis"
    );
    assert_eq!(
        noun("sunus", "noun.u.m", Gender::Masc),
        [
            "sunus", "sunu", "sunaus", "sunau", "sunjus", "sununs", "suniwē", "sunum"
        ]
    );
}

#[test]
fn a_class_refuses_a_word_with_another_ending() {
    let err = table("wulfs", "noun.ja.m", Some(Gender::Masc), None).unwrap_err();
    assert!(err.contains("lemma_class_mismatch"), "{err}");
}

#[test]
fn adjectives_have_a_short_and_a_long_neuter() {
    let blinds = table("blinds", "adj.a", None, None).unwrap();
    assert_eq!(
        forms(&blinds, "Case=Nom|Gender=Neut|Number=Sing|Strength=Strong"),
        ["blind", "blindata"]
    );
    assert_eq!(
        forms(&blinds, "Case=Dat|Gender=Masc|Number=Sing|Strength=Strong"),
        ["blindamma"]
    );
    assert_eq!(
        forms(&blinds, "Case=Nom|Gender=Fem|Number=Sing|Strength=Weak"),
        ["blindō"]
    );
}

const PRES3: &str = "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Act";
const PASS3: &str = "Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin|Voice=Pass";
const PAST1: &str = "Mood=Ind|Number=Sing|Person=1|Tense=Past|VerbForm=Fin|Voice=Act";
const PAST2: &str = "Mood=Ind|Number=Sing|Person=2|Tense=Past|VerbForm=Fin|Voice=Act";
const PAST_DUAL: &str = "Mood=Ind|Number=Dual|Person=1|Tense=Past|VerbForm=Fin|Voice=Act";
const IMP2: &str = "Mood=Imp|Number=Sing|Person=2|Tense=Pres|VerbForm=Fin|Voice=Act";

#[test]
fn strong_verbs_apply_the_sound_rules_at_the_end_of_the_stem() {
    let qithan = table(
        "qiþan",
        "verb.st.5",
        None,
        Some(["qiþ", "qaþ", "qēþ", "qiþ"]),
    )
    .unwrap();
    assert_eq!(forms(&qithan, PRES3), ["qiþiþ"]);
    assert_eq!(forms(&qithan, PASS3), ["qiþada"]);
    assert_eq!(forms(&qithan, PAST2), ["qast"]);
    assert_eq!(forms(&qithan, PAST_DUAL), ["qēþu"]);

    let giban = table(
        "giban",
        "verb.st.5",
        None,
        Some(["gib", "gab", "gēb", "gib"]),
    )
    .unwrap();
    assert_eq!(forms(&giban, PAST1), ["gaf"]);
    assert_eq!(forms(&giban, PAST2), ["gaft"]);
    assert_eq!(forms(&giban, IMP2), ["gif"]);
    // b stays after a consonant: ƕairban, ƕarb.
    let hwairban = table(
        "ƕairban",
        "verb.st.3",
        None,
        Some(["ƕairb", "ƕarb", "ƕaurb", "ƕaurb"]),
    )
    .unwrap();
    assert_eq!(forms(&hwairban, PAST1), ["ƕarb"]);
}

#[test]
fn weak_verbs() {
    let get = |lemma: &str, class: &str, slot: &str| {
        forms(&table(lemma, class, None, None).expect(lemma), slot)
    };
    assert_eq!(get("nasjan", "verb.wk1-short", PRES3), ["nasjiþ"]);
    assert_eq!(get("sōkjan", "verb.wk1-long", PRES3), ["sōkeiþ"]);
    assert_eq!(get("salbōn", "verb.wk2", PAST1), ["salbōda"]);
    assert_eq!(get("habān", "verb.wk3", PRES3), ["habaiþ"]);
    assert_eq!(get("fullnan", "verb.wk4", PAST1), ["fullnōda"]);
}

#[test]
fn every_strong_verb_table_has_dual_passive_and_two_participles() {
    let morph = Morphology::builtin();
    for class in morph.classes("got").expect("got") {
        if class.id.starts_with("verb.st") {
            assert_eq!(class.slots.len(), 52, "{}", class.id);
        }
    }
}
