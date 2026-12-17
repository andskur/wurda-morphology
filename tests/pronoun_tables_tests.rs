use wurda_morphology::tablepack::encode_table_pack;
use wurda_morphology::{
    Form, LanguageTable, Morphology, Origin, Override, Paradigm, PartOfSpeech, Row, Slot, StemRule,
    TablePackPayload,
};

fn make_pronoun_override(morph: &Morphology, slots_and_forms: &[(&str, &[&str])]) -> Override {
    let valid_order: Vec<String> = morph
        .tags()
        .slot_order
        .get(&PartOfSpeech::Pron)
        .expect("PRON slot_order")
        .iter()
        .map(ToString::to_string)
        .collect();

    let mut last_idx: Option<usize> = None;
    let rows = slots_and_forms
        .iter()
        .map(|(slot_str, form_strs)| {
            let idx = valid_order
                .iter()
                .position(|s| s == slot_str)
                .unwrap_or_else(|| panic!("slot '{slot_str}' missing from slot_order.PRON"));
            if let Some(prev) = last_idx {
                assert!(
                    idx > prev,
                    "slot '{slot_str}' ({idx}) must appear after previous slot ({prev})"
                );
            }
            last_idx = Some(idx);

            let slot =
                Slot::parse(slot_str).unwrap_or_else(|e| panic!("invalid slot '{slot_str}': {e}"));
            let forms = form_strs
                .iter()
                .map(|text| Form {
                    text: (*text).to_string(),
                    origin: Origin::Override,
                    rules: Vec::new(),
                })
                .collect();
            Row { slot, forms }
        })
        .collect();

    Override::Full { rows }
}

fn assert_override_roundtrip(morph: &Morphology, lemma: &str, slots_and_forms: &[(&str, &[&str])]) {
    let ov = make_pronoun_override(morph, slots_and_forms);
    let encoded = postcard::to_allocvec(&ov).expect("serialize Override::Full");
    let decoded: Override = postcard::from_bytes(&encoded).expect("deserialize Override::Full");
    assert_eq!(decoded, ov, "roundtrip mismatch for {lemma}");

    let Override::Full { rows } = decoded else {
        panic!("expected Override::Full for {lemma}");
    };
    let paradigm = Paradigm {
        lemma: lemma.to_string(),
        class: "pron.full".to_string(),
        table_version: morph.table_pack_version().to_string(),
        rows,
    };
    let p_bytes = postcard::to_allocvec(&paradigm).expect("serialize Paradigm");
    let p_decoded: Paradigm = postcard::from_bytes(&p_bytes).expect("deserialize Paradigm");
    assert_eq!(p_decoded.rows.len(), slots_and_forms.len());

    for (row, (expected_slot, expected_forms)) in p_decoded.rows.iter().zip(slots_and_forms.iter())
    {
        assert_eq!(
            row.slot.to_string(),
            *expected_slot,
            "slot mismatch for {lemma}"
        );
        let actual_texts: Vec<&str> = row.forms.iter().map(|f| f.text.as_str()).collect();
        assert_eq!(
            actual_texts.as_slice(),
            *expected_forms,
            "forms mismatch for {lemma} at {expected_slot}"
        );
    }
}

#[test]
fn pron_full_and_fifty_slot_order_load_from_builtin_and_runtime_pack() {
    let morph = Morphology::builtin();
    assert_eq!(morph.table_pack_version(), "2026.12.5");

    let pron_full = morph.class("gem-pro", "pron.full").expect("pron.full");
    assert_eq!(pron_full.pos, PartOfSpeech::Pron);
    assert_eq!(pron_full.gender, None);
    assert_eq!(pron_full.lemma_ending, None);
    assert_eq!(pron_full.stem, StemRule::FullOverride);

    let pron_slots: Vec<String> = morph
        .tags()
        .slot_order
        .get(&PartOfSpeech::Pron)
        .expect("PRON slot_order")
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(pron_slots.len(), 50);

    // 15 Case|Number slots for ungendered personal pronouns (Sing, Dual, Plur)
    assert_eq!(pron_slots[0], "Case=Nom|Number=Sing");
    assert_eq!(pron_slots[14], "Case=Ins|Number=Plur");
    // 5 transnumeral Case slots for reflexive *se-
    assert_eq!(
        &pron_slots[15..20],
        &["Case=Nom", "Case=Acc", "Case=Gen", "Case=Dat", "Case=Ins",]
    );
    // 30 Case|Gender|Number slots for gendered pronouns and irregular determiners
    assert_eq!(pron_slots[20], "Case=Nom|Gender=Masc|Number=Sing");
    assert_eq!(pron_slots[49], "Case=Ins|Gender=Neut|Number=Plur");

    assert!(
        morph.accepted("gem-pro").expect("accepted").is_empty(),
        "accepted.toml must remain empty until human sign-off"
    );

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
    let bytes = encode_table_pack("2026.12.5", &payload).expect("encode");
    let runtime = Morphology::from_table_pack(&bytes).expect("decode");
    let runtime_pron = runtime
        .class("gem-pro", "pron.full")
        .expect("runtime pron.full");
    assert_eq!(runtime_pron.stem, StemRule::FullOverride);
    assert_eq!(
        runtime
            .tags()
            .slot_order
            .get(&PartOfSpeech::Pron)
            .expect("runtime PRON slot_order")
            .len(),
        50
    );
}

#[test]
fn personal_and_reflexive_pronouns_match_swift_and_wiktionary() {
    let morph = Morphology::builtin();

    // Source: ProtoGermanicDictionary@6879580:ProtoGermanicDictionary/Services/Inflections/PronounInflectionData.swift:18-40
    // Cross-checked against wiktionary:Reconstruction:Proto-Germanic/ek (gem-pron):
    // Wiktionary also lists unstressed variants (*ik, *mik, *wit, *wiz) and lacks a genitive cell
    // (possessive *mīnaz, *unkeraz, *unseraz are standalone adj.a determiners).
    assert_override_roundtrip(
        morph,
        "ek",
        &[
            ("Case=Nom|Number=Sing", &["ek", "ik"]),
            ("Case=Acc|Number=Sing", &["mek", "mik"]),
            ("Case=Gen|Number=Sing", &[]),
            ("Case=Dat|Number=Sing", &["miz"]),
            ("Case=Ins|Number=Sing", &["miz"]),
            ("Case=Nom|Number=Dual", &["wet", "wit"]),
            ("Case=Acc|Number=Dual", &["unk"]),
            ("Case=Gen|Number=Dual", &[]),
            ("Case=Dat|Number=Dual", &["unkiz"]),
            ("Case=Ins|Number=Dual", &["unkiz"]),
            ("Case=Nom|Number=Plur", &["wīz", "wiz"]),
            ("Case=Acc|Number=Plur", &["uns"]),
            ("Case=Gen|Number=Plur", &[]),
            ("Case=Dat|Number=Plur", &["unsiz"]),
            ("Case=Ins|Number=Plur", &["unsiz"]),
        ],
    );

    // Source: PronounInflectionData.swift:18-40 and wiktionary:Reconstruction:Proto-Germanic/þū (gem-pron).
    // Wiktionary adds unstressed *þik and dual *jit / plural *jīz variants.
    assert_override_roundtrip(
        morph,
        "þū",
        &[
            ("Case=Nom|Number=Sing", &["þū"]),
            ("Case=Acc|Number=Sing", &["þek", "þik"]),
            ("Case=Gen|Number=Sing", &[]),
            ("Case=Dat|Number=Sing", &["þiz"]),
            ("Case=Ins|Number=Sing", &["þiz"]),
            ("Case=Nom|Number=Dual", &["jut", "jit"]),
            ("Case=Acc|Number=Dual", &["inkw"]),
            ("Case=Gen|Number=Dual", &[]),
            ("Case=Dat|Number=Dual", &["inkwiz"]),
            ("Case=Ins|Number=Dual", &["inkwiz"]),
            ("Case=Nom|Number=Plur", &["jūz", "jīz"]),
            ("Case=Acc|Number=Plur", &["izwiz"]),
            ("Case=Gen|Number=Plur", &[]),
            ("Case=Dat|Number=Plur", &["izwiz"]),
            ("Case=Ins|Number=Plur", &["izwiz"]),
        ],
    );

    // Source: wiktionary:Reconstruction:Proto-Germanic/se- (transnumeral reflexive, gem-pron) and
    // PronounInflectionData.swift:20-38 (which repeats se/sek/siz across numbers).
    // Nominative *se- is unattested (empty defective slot pending SF-426 review vs Swift "se").
    assert_override_roundtrip(
        morph,
        "se-",
        &[
            ("Case=Nom", &[]),
            ("Case=Acc", &["sek", "sik"]),
            ("Case=Gen", &[]),
            ("Case=Dat", &["siz"]),
            ("Case=Ins", &["siz"]),
        ],
    );

    // Verify possessive determiners cited under PronounInflectionData.swift .possessive resolve as adj.a.
    let adj_a = morph.class("gem-pro", "adj.a").expect("adj.a");
    for poss in [
        "mīnaz", "þīnaz", "sīnaz", "unkeraz", "inkweraz", "unseraz", "izweraz",
    ] {
        let stem = match &adj_a.stem {
            StemRule::Strip { strip } => poss.strip_suffix(strip.as_str()),
            _ => None,
        };
        assert!(
            stem.is_some(),
            "possessive determiner {poss} must match adj.a stem strip"
        );
    }
}

#[test]
fn gendered_pronouns_and_determiners_match_swift_and_wiktionary() {
    let morph = Morphology::builtin();

    // Note: These Override::Full tables represent curated lexicon forms (SF-380) and must be
    // exercised through Morphology::generate() once the runtime generator lands in SF-374.

    // Source: PronounInflectionData.swift:109-124 and wiktionary:Reconstruction:Proto-Germanic/iz (0 diffs).
    assert_override_roundtrip(
        morph,
        "iz",
        &[
            ("Case=Nom|Gender=Masc|Number=Sing", &["iz"]),
            ("Case=Nom|Gender=Fem|Number=Sing", &["sī"]),
            ("Case=Nom|Gender=Neut|Number=Sing", &["it"]),
            ("Case=Acc|Gender=Masc|Number=Sing", &["inǭ"]),
            ("Case=Acc|Gender=Fem|Number=Sing", &["ijǭ"]),
            ("Case=Acc|Gender=Neut|Number=Sing", &["it"]),
            ("Case=Gen|Gender=Masc|Number=Sing", &["es"]),
            ("Case=Gen|Gender=Fem|Number=Sing", &["ezōz"]),
            ("Case=Gen|Gender=Neut|Number=Sing", &["es"]),
            ("Case=Dat|Gender=Masc|Number=Sing", &["immai"]),
            ("Case=Dat|Gender=Fem|Number=Sing", &["ezōi"]),
            ("Case=Dat|Gender=Neut|Number=Sing", &["immai"]),
            ("Case=Ins|Gender=Masc|Number=Sing", &["inō"]),
            ("Case=Ins|Gender=Fem|Number=Sing", &["ezō"]),
            ("Case=Ins|Gender=Neut|Number=Sing", &["inō"]),
            ("Case=Nom|Gender=Masc|Number=Plur", &["īz"]),
            ("Case=Nom|Gender=Fem|Number=Plur", &["ijôz"]),
            ("Case=Nom|Gender=Neut|Number=Plur", &["ijō"]),
            ("Case=Acc|Gender=Masc|Number=Plur", &["inz"]),
            ("Case=Acc|Gender=Fem|Number=Plur", &["ijōz"]),
            ("Case=Acc|Gender=Neut|Number=Plur", &["ijō"]),
            ("Case=Gen|Gender=Masc|Number=Plur", &["ezǫ̂"]),
            ("Case=Gen|Gender=Fem|Number=Plur", &["ezǫ̂"]),
            ("Case=Gen|Gender=Neut|Number=Plur", &["ezǫ̂"]),
            ("Case=Dat|Gender=Masc|Number=Plur", &["imaz"]),
            ("Case=Dat|Gender=Fem|Number=Plur", &["imaz"]),
            ("Case=Dat|Gender=Neut|Number=Plur", &["imaz"]),
            ("Case=Ins|Gender=Masc|Number=Plur", &["imiz"]),
            ("Case=Ins|Gender=Fem|Number=Plur", &["imiz"]),
            ("Case=Ins|Gender=Neut|Number=Plur", &["imiz"]),
        ],
    );

    // Source: ProtoGermanicDictionary@6879580:ProtoGermanicDictionary/Services/Inflections/IrregularDeterminers.swift:13-23
    // and wiktionary:Reconstruction:Proto-Germanic/bai (plural-only, 0 diffs).
    assert_override_roundtrip(
        morph,
        "bai",
        &[
            ("Case=Nom|Gender=Masc|Number=Plur", &["bai"]),
            ("Case=Nom|Gender=Fem|Number=Plur", &["bōz"]),
            ("Case=Nom|Gender=Neut|Number=Plur", &["bō"]),
            ("Case=Acc|Gender=Masc|Number=Plur", &["banz"]),
            ("Case=Acc|Gender=Fem|Number=Plur", &["bōz"]),
            ("Case=Acc|Gender=Neut|Number=Plur", &["bō"]),
            ("Case=Gen|Gender=Masc|Number=Plur", &["bajjǫ̂"]),
            ("Case=Gen|Gender=Fem|Number=Plur", &["bajjǫ̂"]),
            ("Case=Gen|Gender=Neut|Number=Plur", &["bajjǫ̂"]),
            ("Case=Dat|Gender=Masc|Number=Plur", &["baimaz"]),
            ("Case=Dat|Gender=Fem|Number=Plur", &["baimaz"]),
            ("Case=Dat|Gender=Neut|Number=Plur", &["baimaz"]),
            ("Case=Ins|Gender=Masc|Number=Plur", &["baimiz"]),
            ("Case=Ins|Gender=Fem|Number=Plur", &["baimiz"]),
            ("Case=Ins|Gender=Neut|Number=Plur", &["baimiz"]),
        ],
    );

    // Source: IrregularDeterminers.swift:24-41 and wiktionary:Reconstruction:Proto-Germanic/sa
    // (Wiktionary adds variant þatō in Neut Nom/Acc Sing).
    assert_override_roundtrip(
        morph,
        "sa",
        &[
            ("Case=Nom|Gender=Masc|Number=Sing", &["sa"]),
            ("Case=Nom|Gender=Fem|Number=Sing", &["sō"]),
            ("Case=Nom|Gender=Neut|Number=Sing", &["þat", "þatō"]),
            ("Case=Acc|Gender=Masc|Number=Sing", &["þanǭ"]),
            ("Case=Acc|Gender=Fem|Number=Sing", &["þǭ"]),
            ("Case=Acc|Gender=Neut|Number=Sing", &["þat", "þatō"]),
            ("Case=Gen|Gender=Masc|Number=Sing", &["þas"]),
            ("Case=Gen|Gender=Fem|Number=Sing", &["þaizōz"]),
            ("Case=Gen|Gender=Neut|Number=Sing", &["þas"]),
            ("Case=Dat|Gender=Masc|Number=Sing", &["þammai"]),
            ("Case=Dat|Gender=Fem|Number=Sing", &["þaizōi"]),
            ("Case=Dat|Gender=Neut|Number=Sing", &["þammai"]),
            ("Case=Ins|Gender=Masc|Number=Sing", &["þanō"]),
            ("Case=Ins|Gender=Fem|Number=Sing", &["þaizō"]),
            ("Case=Ins|Gender=Neut|Number=Sing", &["þanō"]),
            ("Case=Nom|Gender=Masc|Number=Plur", &["þai"]),
            ("Case=Nom|Gender=Fem|Number=Plur", &["þôz"]),
            ("Case=Nom|Gender=Neut|Number=Plur", &["þō"]),
            ("Case=Acc|Gender=Masc|Number=Plur", &["þanz"]),
            ("Case=Acc|Gender=Fem|Number=Plur", &["þōz"]),
            ("Case=Acc|Gender=Neut|Number=Plur", &["þō"]),
            ("Case=Gen|Gender=Masc|Number=Plur", &["þaizǫ̂"]),
            ("Case=Gen|Gender=Fem|Number=Plur", &["þaizǫ̂"]),
            ("Case=Gen|Gender=Neut|Number=Plur", &["þaizǫ̂"]),
            ("Case=Dat|Gender=Masc|Number=Plur", &["þaimaz"]),
            ("Case=Dat|Gender=Fem|Number=Plur", &["þaimaz"]),
            ("Case=Dat|Gender=Neut|Number=Plur", &["þaimaz"]),
            ("Case=Ins|Gender=Masc|Number=Plur", &["þaimiz"]),
            ("Case=Ins|Gender=Fem|Number=Plur", &["þaimiz"]),
            ("Case=Ins|Gender=Neut|Number=Plur", &["þaimiz"]),
        ],
    );

    // Source: IrregularDeterminers.swift:42-59 and wiktionary:Reconstruction:Proto-Germanic/hiz
    // (Wiktionary marks Fem Nom Sing uncertain as hijō?).
    assert_override_roundtrip(
        morph,
        "hiz",
        &[
            ("Case=Nom|Gender=Masc|Number=Sing", &["hiz"]),
            ("Case=Nom|Gender=Fem|Number=Sing", &["hijō"]),
            ("Case=Nom|Gender=Neut|Number=Sing", &["hit"]),
            ("Case=Acc|Gender=Masc|Number=Sing", &["hinǭ"]),
            ("Case=Acc|Gender=Fem|Number=Sing", &["hijǭ"]),
            ("Case=Acc|Gender=Neut|Number=Sing", &["hit"]),
            ("Case=Gen|Gender=Masc|Number=Sing", &["hes"]),
            ("Case=Gen|Gender=Fem|Number=Sing", &["hezōz"]),
            ("Case=Gen|Gender=Neut|Number=Sing", &["hes"]),
            ("Case=Dat|Gender=Masc|Number=Sing", &["himmai"]),
            ("Case=Dat|Gender=Fem|Number=Sing", &["hezōi"]),
            ("Case=Dat|Gender=Neut|Number=Sing", &["himmai"]),
            ("Case=Ins|Gender=Masc|Number=Sing", &["hinō"]),
            ("Case=Ins|Gender=Fem|Number=Sing", &["hezō"]),
            ("Case=Ins|Gender=Neut|Number=Sing", &["hinō"]),
            ("Case=Nom|Gender=Masc|Number=Plur", &["hīz"]),
            ("Case=Nom|Gender=Fem|Number=Plur", &["hijōz"]),
            ("Case=Nom|Gender=Neut|Number=Plur", &["hijō"]),
            ("Case=Acc|Gender=Masc|Number=Plur", &["hinz"]),
            ("Case=Acc|Gender=Fem|Number=Plur", &["hijōz"]),
            ("Case=Acc|Gender=Neut|Number=Plur", &["hijō"]),
            ("Case=Gen|Gender=Masc|Number=Plur", &["hezǫ̂"]),
            ("Case=Gen|Gender=Fem|Number=Plur", &["hezǫ̂"]),
            ("Case=Gen|Gender=Neut|Number=Plur", &["hezǫ̂"]),
            ("Case=Dat|Gender=Masc|Number=Plur", &["himaz"]),
            ("Case=Dat|Gender=Fem|Number=Plur", &["himaz"]),
            ("Case=Dat|Gender=Neut|Number=Plur", &["himaz"]),
            ("Case=Ins|Gender=Masc|Number=Plur", &["himiz"]),
            ("Case=Ins|Gender=Fem|Number=Plur", &["himiz"]),
            ("Case=Ins|Gender=Neut|Number=Plur", &["himiz"]),
        ],
    );

    // Source: PronounInflectionData.swift:52-59 and wiktionary:Reconstruction:Proto-Germanic/hwaz
    // (Sing-only interrogative; Wiktionary lists hwē/hwī/hwō in Ins Masc/Neut Sing).
    assert_override_roundtrip(
        morph,
        "hwaz",
        &[
            ("Case=Nom|Gender=Masc|Number=Sing", &["hwaz"]),
            ("Case=Nom|Gender=Fem|Number=Sing", &["hwō"]),
            ("Case=Nom|Gender=Neut|Number=Sing", &["hwat"]),
            ("Case=Acc|Gender=Masc|Number=Sing", &["hwanǭ"]),
            ("Case=Acc|Gender=Fem|Number=Sing", &["hwǭ"]),
            ("Case=Acc|Gender=Neut|Number=Sing", &["hwat"]),
            ("Case=Gen|Gender=Masc|Number=Sing", &["hwes"]),
            ("Case=Gen|Gender=Fem|Number=Sing", &["hwezōz"]),
            ("Case=Gen|Gender=Neut|Number=Sing", &["hwes"]),
            ("Case=Dat|Gender=Masc|Number=Sing", &["hwammai"]),
            ("Case=Dat|Gender=Fem|Number=Sing", &["hwezōi"]),
            ("Case=Dat|Gender=Neut|Number=Sing", &["hwammai"]),
            ("Case=Ins|Gender=Masc|Number=Sing", &["hwē", "hwī", "hwō"]),
            ("Case=Ins|Gender=Fem|Number=Sing", &["hwezō"]),
            ("Case=Ins|Gender=Neut|Number=Sing", &["hwē", "hwī", "hwō"]),
        ],
    );

    // Source: wiktionary:Reconstruction:Proto-Germanic/hwazuh (Sing-only distributive).
    // Note: Swift PronounInflectionData.swift:46 has a copy-paste typo "hwōhw" for Acc Fem Sing
    // instead of Wiktionary hwǭhw, and splits Ins Masc/Neut Sing ("hwēhw"/"hwōhw").
    assert_override_roundtrip(
        morph,
        "hwazuh",
        &[
            ("Case=Nom|Gender=Masc|Number=Sing", &["hwazuh"]),
            ("Case=Nom|Gender=Fem|Number=Sing", &["hwōhw"]),
            ("Case=Nom|Gender=Neut|Number=Sing", &["hwatuh"]),
            ("Case=Acc|Gender=Masc|Number=Sing", &["hwanǭhw"]),
            ("Case=Acc|Gender=Fem|Number=Sing", &["hwǭhw"]),
            ("Case=Acc|Gender=Neut|Number=Sing", &["hwatuh"]),
            ("Case=Gen|Gender=Masc|Number=Sing", &["hwesuh"]),
            ("Case=Gen|Gender=Fem|Number=Sing", &["hwezōzuh"]),
            ("Case=Gen|Gender=Neut|Number=Sing", &["hwesuh"]),
            ("Case=Dat|Gender=Masc|Number=Sing", &["hwammaihw"]),
            ("Case=Dat|Gender=Fem|Number=Sing", &["hwezōihw"]),
            ("Case=Dat|Gender=Neut|Number=Sing", &["hwammaihw"]),
            (
                "Case=Ins|Gender=Masc|Number=Sing",
                &["hwēhw", "hwīhw", "hwōhw"],
            ),
            ("Case=Ins|Gender=Fem|Number=Sing", &["hwezōhw"]),
            (
                "Case=Ins|Gender=Neut|Number=Sing",
                &["hwēhw", "hwīhw", "hwōhw"],
            ),
        ],
    );

    // Source: wiktionary:Reconstruction:Proto-Germanic/saī.
    // Note: Swift PronounInflectionData.swift:87 has copy-paste typos "þanzuh" / "þôzī"
    // in Acc Masc/Fem Plur instead of Wiktionary þanzī / þōzī.
    assert_override_roundtrip(
        morph,
        "saī",
        &[
            ("Case=Nom|Gender=Masc|Number=Sing", &["saī"]),
            ("Case=Nom|Gender=Fem|Number=Sing", &["sōī"]),
            ("Case=Nom|Gender=Neut|Number=Sing", &["þatī"]),
            ("Case=Acc|Gender=Masc|Number=Sing", &["þanǭī"]),
            ("Case=Acc|Gender=Fem|Number=Sing", &["þǭī"]),
            ("Case=Acc|Gender=Neut|Number=Sing", &["þatī"]),
            ("Case=Gen|Gender=Masc|Number=Sing", &["þasī"]),
            ("Case=Gen|Gender=Fem|Number=Sing", &["þaizōzī"]),
            ("Case=Gen|Gender=Neut|Number=Sing", &["þasī"]),
            ("Case=Dat|Gender=Masc|Number=Sing", &["þammaiī"]),
            ("Case=Dat|Gender=Fem|Number=Sing", &["þaizōiī"]),
            ("Case=Dat|Gender=Neut|Number=Sing", &["þammaiī"]),
            ("Case=Ins|Gender=Masc|Number=Sing", &["þanōī"]),
            ("Case=Ins|Gender=Fem|Number=Sing", &["þaizōī"]),
            ("Case=Ins|Gender=Neut|Number=Sing", &["þanōī"]),
            ("Case=Nom|Gender=Masc|Number=Plur", &["þaiī"]),
            ("Case=Nom|Gender=Fem|Number=Plur", &["þôzī"]),
            ("Case=Nom|Gender=Neut|Number=Plur", &["þōī"]),
            ("Case=Acc|Gender=Masc|Number=Plur", &["þanzī"]),
            ("Case=Acc|Gender=Fem|Number=Plur", &["þōzī"]),
            ("Case=Acc|Gender=Neut|Number=Plur", &["þōī"]),
            ("Case=Gen|Gender=Masc|Number=Plur", &["þaizǫ̂ī"]),
            ("Case=Gen|Gender=Fem|Number=Plur", &["þaizǫ̂ī"]),
            ("Case=Gen|Gender=Neut|Number=Plur", &["þaizǫ̂ī"]),
            ("Case=Dat|Gender=Masc|Number=Plur", &["þaimazī"]),
            ("Case=Dat|Gender=Fem|Number=Plur", &["þaimazī"]),
            ("Case=Dat|Gender=Neut|Number=Plur", &["þaimazī"]),
            ("Case=Ins|Gender=Masc|Number=Plur", &["þaimizī"]),
            ("Case=Ins|Gender=Fem|Number=Plur", &["þaimizī"]),
            ("Case=Ins|Gender=Neut|Number=Plur", &["þaimizī"]),
        ],
    );

    // Source: PronounInflectionData.swift:61-76 (absent from the pinned Wiktionary extract).
    assert_override_roundtrip(
        morph,
        "sahw",
        &[
            ("Case=Nom|Gender=Masc|Number=Sing", &["sahw"]),
            ("Case=Nom|Gender=Fem|Number=Sing", &["sōhw"]),
            ("Case=Nom|Gender=Neut|Number=Sing", &["þatuh"]),
            ("Case=Acc|Gender=Masc|Number=Sing", &["þanǭhw"]),
            ("Case=Acc|Gender=Fem|Number=Sing", &["þǭhw"]),
            ("Case=Acc|Gender=Neut|Number=Sing", &["þatuh"]),
            ("Case=Gen|Gender=Masc|Number=Sing", &["þasuh"]),
            ("Case=Gen|Gender=Fem|Number=Sing", &["þaizōzuh"]),
            ("Case=Gen|Gender=Neut|Number=Sing", &["þasuh"]),
            ("Case=Dat|Gender=Masc|Number=Sing", &["þammaihw"]),
            ("Case=Dat|Gender=Fem|Number=Sing", &["þaizōihw"]),
            ("Case=Dat|Gender=Neut|Number=Sing", &["þammaihw"]),
            ("Case=Ins|Gender=Masc|Number=Sing", &["þanōhw"]),
            ("Case=Ins|Gender=Fem|Number=Sing", &["þaizōhw"]),
            ("Case=Ins|Gender=Neut|Number=Sing", &["þanōhw"]),
            ("Case=Nom|Gender=Masc|Number=Plur", &["þaihw"]),
            ("Case=Nom|Gender=Fem|Number=Plur", &["þôzuh"]),
            ("Case=Nom|Gender=Neut|Number=Plur", &["þōhw"]),
            ("Case=Acc|Gender=Masc|Number=Plur", &["þanzuh"]),
            ("Case=Acc|Gender=Fem|Number=Plur", &["þōzuh"]),
            ("Case=Acc|Gender=Neut|Number=Plur", &["þōhw"]),
            ("Case=Gen|Gender=Masc|Number=Plur", &["þaizǫ̂hw"]),
            ("Case=Gen|Gender=Fem|Number=Plur", &["þaizǫ̂hw"]),
            ("Case=Gen|Gender=Neut|Number=Plur", &["þaizǫ̂hw"]),
            ("Case=Dat|Gender=Masc|Number=Plur", &["þaimazuh"]),
            ("Case=Dat|Gender=Fem|Number=Plur", &["þaimazuh"]),
            ("Case=Dat|Gender=Neut|Number=Plur", &["þaimazuh"]),
            ("Case=Ins|Gender=Masc|Number=Plur", &["þaimizuh"]),
            ("Case=Ins|Gender=Fem|Number=Plur", &["þaimizuh"]),
            ("Case=Ins|Gender=Neut|Number=Plur", &["þaimizuh"]),
        ],
    );

    // Verify selbaz (modelled as strong-only in PronounInflectionData.swift:93-108, and full
    // strong+weak adj.a on wiktionary:Reconstruction:Proto-Germanic/selbaz) resolves cleanly as adj.a.
    let adj_a = morph.class("gem-pro", "adj.a").expect("adj.a");
    let stem = match &adj_a.stem {
        StemRule::Strip { strip } => "selbaz".strip_suffix(strip.as_str()).expect("selbaz stem"),
        other => panic!("unexpected adj.a stem {other:?}"),
    };
    assert_eq!(stem, "selb");
    let masc_nom_sg = adj_a
        .slots
        .iter()
        .find(|s| s.slot.to_string() == "Case=Nom|Gender=Masc|Number=Sing|Strength=Strong")
        .expect("strong masc nom sg");
    assert_eq!(format!("{stem}{}", masc_nom_sg.endings[0].text), "selbaz");
}
