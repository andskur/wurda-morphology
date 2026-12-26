use std::collections::BTreeMap;

use sha2::{Digest, Sha256};
use unicode_normalization::UnicodeNormalization;
use wurda_morphology::tablepack::{FORMAT_MAJOR, FORMAT_MINOR, MAGIC, encode_table_pack};
use wurda_morphology::{
    ClassInfo, ClassSlot, Ending, Feature, Form, Gender, LanguageTable, MorphError, Morphology,
    Origin, Override, PartOfSpeech, Row, Slot, StemRule, TablePackPayload, Value, version,
};

fn build_pack_with_raw_payload(version_bytes: &[u8], payload: &[u8]) -> Vec<u8> {
    let digest: [u8; 32] = Sha256::digest(payload).into();
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&FORMAT_MAJOR.to_le_bytes());
    out.extend_from_slice(&FORMAT_MINOR.to_le_bytes());
    out.extend_from_slice(&(version_bytes.len() as u16).to_le_bytes());
    out.extend_from_slice(version_bytes);
    out.extend_from_slice(&digest);
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(payload);
    out
}

fn clone_builtin_payload() -> TablePackPayload {
    let morph = Morphology::builtin();
    TablePackPayload {
        format_version: 1,
        tags: morph.tags().clone(),
        languages: vec![LanguageTable {
            language: "gem-pro".to_string(),
            classes: morph.classes("gem-pro").expect("classes").to_vec(),
            rule_classes: BTreeMap::from([(
                "C".to_string(),
                vec!["r".to_string(), "s".to_string()],
            )]),
            rules: morph.rules("gem-pro").expect("rules").to_vec(),
            accepted: morph.accepted("gem-pro").expect("accepted").to_vec(),
            name_rules: Default::default(),
        }],
    }
}

#[test]
fn builtin_pack_loads_and_exposes_spec_tables() {
    assert!(!version().is_empty());

    let morph = Morphology::builtin();
    assert_eq!(morph.table_pack_version(), "2026.12.10");

    let langs = morph.languages();
    assert_eq!(langs.len(), 3);
    assert_eq!(langs[0].id, "gem-pro");
    assert_eq!(langs[1].id, "got");
    assert_eq!(langs[2].id, "non");

    let classes = morph.classes("gem-pro").expect("gem-pro classes");
    assert_eq!(classes.len(), 47);
    assert!(morph.class("gem-pro", "pron.full").is_ok());

    let a_neut = morph.class("gem-pro", "noun.a.n").expect("noun.a.n");
    assert_eq!(a_neut.pos, PartOfSpeech::Noun);
    assert_eq!(a_neut.gender, Some(Gender::Neut));
    assert_eq!(a_neut.lemma_ending.as_deref(), Some("ą"));
    assert_eq!(
        a_neut.stem,
        StemRule::Strip {
            strip: "ą".to_string()
        }
    );
    assert_eq!(
        a_neut.rules,
        vec!["gem.raise-e".to_string(), "gem.raise-eu".to_string()]
    );
    assert_eq!(a_neut.slots.len(), 12);
    assert_eq!(a_neut.slots[0].slot.to_string(), "Case=Nom|Number=Sing");
    assert_eq!(
        a_neut.slots[0].endings,
        vec![Ending {
            text: "ą".to_string(),
            runic_text: None,
            source: None
        }]
    );
    assert_eq!(a_neut.slots[6].slot.to_string(), "Case=Gen|Number=Sing");
    assert_eq!(
        a_neut.slots[6].endings,
        vec![
            Ending {
                text: "as".to_string(),
                runic_text: None,
                source: None
            },
            Ending {
                text: "is".to_string(),
                runic_text: None,
                source: None
            },
        ]
    );
    assert_eq!(a_neut.slots[11].slot.to_string(), "Case=Ins|Number=Plur");
    assert_eq!(
        a_neut.slots[11].endings,
        vec![Ending {
            text: "amiz".to_string(),
            runic_text: None,
            source: None,
        }]
    );

    let root_z = morph.class("gem-pro", "noun.root").expect("noun.root");
    assert_eq!(root_z.lemma_ending.as_deref(), Some("z"));
    assert_eq!(root_z.slots[0].endings[0].text, "z");

    let root_s = morph.class("gem-pro", "noun.root.s").expect("noun.root.s");
    assert_eq!(root_s.lemma_ending.as_deref(), Some("s"));
    assert_eq!(root_s.slots[0].endings[0].text, "s");

    let i_fem = morph.class("gem-pro", "noun.i.f").expect("noun.i.f");
    assert_eq!(i_fem.slots.len(), 12);
    assert_eq!(i_fem.slots[7].slot.to_string(), "Case=Gen|Number=Plur");
    assert_eq!(i_fem.slots[7].endings[0].text, "ijǫ̂");

    let st7 = morph.class("gem-pro", "verb.st.7").expect("verb.st.7");
    assert_eq!(st7.subclasses, vec!["7a", "7b", "7c", "7d", "7e"]);

    let rules = morph.rules("gem-pro").expect("gem-pro rules");
    assert_eq!(rules.len(), 20);
    assert_eq!(rules[0].id, "gem.raise-e");
    assert_eq!(rules[0].right_context, "@C* [iīj]");

    let tags = morph.tags();
    assert_eq!(
        tags.map_wiktionary_tag("nominative"),
        Some((Feature::Case, Value::Nom))
    );
    assert_eq!(
        tags.map_wiktionary_tag("strong"),
        Some((Feature::Strength, Value::Strong))
    );
    assert!(Feature::Strength.is_local());
    assert!(!Feature::Case.is_local());
}

#[test]
fn unknown_language_and_class_return_spec_error_codes() {
    let morph = Morphology::builtin();

    let lang_err = morph.classes("non-x").expect_err("unknown language");
    assert_eq!(lang_err.code(), "unknown_language");
    assert_eq!(
        lang_err,
        MorphError::UnknownLanguage {
            id: "non-x".to_string()
        }
    );

    let class_err = morph
        .class("gem-pro", "noun.missing")
        .expect_err("unknown class");
    assert_eq!(class_err.code(), "unknown_class");
    assert_eq!(
        class_err,
        MorphError::UnknownClass {
            id: "noun.missing".to_string()
        }
    );
}

#[test]
fn slot_parsing_and_override_postcard_roundtrip() {
    let slot = Slot::parse("Number=Plur|Case=Dat").expect("parse slot");
    assert_eq!(slot.to_string(), "Case=Dat|Number=Plur");

    let err = Slot::parse("Case=Sing").expect_err("invalid feature-value");
    assert!(err.contains("Sing"));
    assert!(err.contains("Case"));

    let overrides = vec![
        Override::Forms {
            slot: slot.clone(),
            forms: vec!["swerdamaz".to_string()],
        },
        Override::Add {
            slot: slot.clone(),
            form: "swerdōz".to_string(),
        },
        Override::Defective { slot: slot.clone() },
        Override::Full {
            rows: vec![Row {
                slot,
                forms: vec![Form {
                    text: "ik".to_string(),
                    runic_text: None,
                    origin: Origin::Override,
                    rules: Vec::new(),
                }],
            }],
        },
    ];

    let bytes = postcard::to_allocvec(&overrides).expect("serialize overrides");
    let decoded: Vec<Override> = postcard::from_bytes(&bytes).expect("deserialize overrides");
    assert_eq!(decoded, overrides);
}

#[test]
fn runtime_loader_rejects_corrupt_and_invalid_table_packs() {
    let valid_bytes =
        encode_table_pack("2026.12.1-test", &clone_builtin_payload()).expect("encode valid pack");

    let loaded = Morphology::from_table_pack(&valid_bytes).expect("load valid runtime bytes");
    assert_eq!(loaded.table_pack_version(), "2026.12.1-test");
    assert_eq!(
        loaded.classes("gem-pro").expect("classes").len(),
        Morphology::builtin()
            .classes("gem-pro")
            .expect("classes")
            .len()
    );

    // 1. Truncated header
    let err = Morphology::from_table_pack(b"WURDATP\0").expect_err("truncated");
    assert_eq!(err.code(), "table_pack");
    assert!(err.to_string().contains("truncated"));

    // 2. Bad magic
    let mut bad_magic = valid_bytes.clone();
    bad_magic[0..4].copy_from_slice(b"NOPE");
    let err = Morphology::from_table_pack(&bad_magic).expect_err("bad magic");
    assert_eq!(err.code(), "table_pack");
    assert!(err.to_string().contains("bad magic"));

    // 3. Unsupported major version (little-endian)
    let mut bad_major = valid_bytes.clone();
    bad_major[8..10].copy_from_slice(&2u16.to_le_bytes());
    let err = Morphology::from_table_pack(&bad_major).expect_err("bad major");
    assert_eq!(err.code(), "table_pack");
    assert!(err.to_string().contains("major"));

    // 4. Truncated after version field
    let mut trunc_after_ver = Vec::new();
    trunc_after_ver.extend_from_slice(MAGIC);
    trunc_after_ver.extend_from_slice(&FORMAT_MAJOR.to_le_bytes());
    trunc_after_ver.extend_from_slice(&FORMAT_MINOR.to_le_bytes());
    trunc_after_ver.extend_from_slice(&40u16.to_le_bytes());
    trunc_after_ver.extend_from_slice(&[b'1'; 40]);
    let err = Morphology::from_table_pack(&trunc_after_ver).expect_err("truncated after version");
    assert_eq!(err.code(), "table_pack");
    assert!(err.to_string().contains("truncated"));

    // 5. Non-UTF-8 version string
    let bad_utf8 = build_pack_with_raw_payload(&[0xFF, 0xFE], b"dummy");
    let err = Morphology::from_table_pack(&bad_utf8).expect_err("non-utf8 version");
    assert_eq!(err.code(), "table_pack");
    assert!(err.to_string().contains("version"));

    // 6. Payload hash mismatch
    let mut bad_hash = valid_bytes.clone();
    let last = bad_hash.len() - 1;
    bad_hash[last] ^= 0xFF;
    let err = Morphology::from_table_pack(&bad_hash).expect_err("hash mismatch");
    assert_eq!(err.code(), "table_pack");
    assert!(err.to_string().contains("SHA-256"));

    // 7. Trailing garbage byte -> length mismatch
    let mut trailing = valid_bytes.clone();
    trailing.push(0);
    let err = Morphology::from_table_pack(&trailing).expect_err("length mismatch");
    assert_eq!(err.code(), "table_pack");
    assert!(err.to_string().contains("length mismatch"));

    // 8. Garbage postcard payload with valid SHA-256 -> decode failure
    let bad_postcard = build_pack_with_raw_payload(b"1", b"not-valid-postcard-data");
    let err = Morphology::from_table_pack(&bad_postcard).expect_err("postcard decode");
    assert_eq!(err.code(), "table_pack");
    assert!(err.to_string().contains("postcard"));

    // 9. Valid SHA-256, duplicate class -> names offending field path and reason
    let mut dup_class_payload = clone_builtin_payload();
    let dup_idx = dup_class_payload.languages[0].classes.len();
    let first_class = dup_class_payload.languages[0].classes[0].clone();
    dup_class_payload.languages[0].classes.push(first_class);
    let raw = postcard::to_allocvec(&dup_class_payload).expect("serialize");
    let err = Morphology::from_table_pack(&build_pack_with_raw_payload(b"1", &raw))
        .expect_err("duplicate class");
    let err_msg = err.to_string();
    assert!(err_msg.contains(&format!("classes[{dup_idx}].id")), "{err}");
    assert!(err_msg.contains("duplicate class"), "{err}");

    // 10. Valid SHA-256, unknown rule reference -> names offending field path
    let mut bad_rule_payload = clone_builtin_payload();
    bad_rule_payload.languages[0].classes[0].rules = vec!["gem.missing".to_string()];
    let raw = postcard::to_allocvec(&bad_rule_payload).expect("serialize");
    let err = Morphology::from_table_pack(&build_pack_with_raw_payload(b"1", &raw))
        .expect_err("unknown rule ref");
    assert!(err.to_string().contains("classes[0].rules[0]"), "{err}");

    // 11. Valid SHA-256, non-NFC ending -> names slot key and ending index
    let mut non_nfc_payload = clone_builtin_payload();
    let nfd_ending: String = "ą̄".nfd().collect();
    non_nfc_payload.languages[0].classes[1].slots[0].endings[0].text = nfd_ending;
    let raw = postcard::to_allocvec(&non_nfc_payload).expect("serialize");
    let err = Morphology::from_table_pack(&build_pack_with_raw_payload(b"1", &raw))
        .expect_err("non-NFC ending");
    assert!(
        err.to_string()
            .contains("classes[1].slots[Case=Nom|Number=Sing][0]"),
        "{err}"
    );

    // 12. Valid SHA-256, slot not in slot_order -> names offending slot path
    let mut unknown_slot_payload = clone_builtin_payload();
    unknown_slot_payload.languages[0].classes.push(ClassInfo {
        id: "noun.extra".to_string(),
        pos: PartOfSpeech::Noun,
        gender: Some(Gender::Masc),
        lemma_ending: Some("az".to_string()),
        subclasses: Vec::new(),
        stem: StemRule::Strip {
            strip: "az".to_string(),
        },
        rules: Vec::new(),
        source: "test".to_string(),
        slots: vec![ClassSlot {
            slot: Slot::parse("Case=Nom|Number=Dual").expect("slot"),
            endings: vec![Ending {
                text: "ō".to_string(),
                runic_text: None,
                source: None,
            }],
        }],
    });
    let raw = postcard::to_allocvec(&unknown_slot_payload).expect("serialize");
    let err = Morphology::from_table_pack(&build_pack_with_raw_payload(b"1", &raw))
        .expect_err("slot not in slot_order");
    assert!(
        err.to_string().contains("slots[Case=Nom|Number=Dual]"),
        "{err}"
    );
}

#[test]
fn inline_rule_context_rejects_combining_marks() {
    use wurda_morphology::parse_context;

    let classes = BTreeMap::new();
    let err = parse_context("[į\u{0304}]", &classes).expect_err("combining mark in inline set");
    assert!(err.contains("combining marks"), "{err}");
}

#[cfg(feature = "authoring")]
mod authoring_tests {
    use std::path::Path;

    use wurda_morphology::Morphology;
    use wurda_morphology::authoring::compiler::LanguageSources;
    use wurda_morphology::authoring::{
        compile_data_dir, compile_language_strings, validate_accepted_toml, validate_manifest_toml,
        validate_rules_toml, validate_table_toml, validate_tags_toml,
    };

    #[test]
    fn data_dir_validates_against_schemas_and_compiles() {
        let data_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let bytes =
            compile_data_dir(&data_dir).expect("data/ must validate against schemas and compile");
        let loaded = Morphology::from_table_pack(&bytes).expect("compiled bytes load");
        assert_eq!(
            loaded.table_pack_version(),
            Morphology::builtin().table_pack_version()
        );
        assert_eq!(
            loaded.classes("gem-pro").expect("classes"),
            Morphology::builtin().classes("gem-pro").expect("classes")
        );
    }

    #[test]
    fn invalid_manifest_and_tags_fail_naming_offending_field() {
        let bad_manifest = "format_version = 1\ncontent_version = \"bad\"\n";
        let err = validate_manifest_toml("manifest.toml", bad_manifest).expect_err("bad manifest");
        assert!(err.to_string().contains("/content_version"), "{err}");

        let tags_src = include_str!("../data/tags.toml");

        let bad_version = tags_src.replacen("format_version = 1", "format_version = 2", 1);
        let err = validate_tags_toml("tags.toml", &bad_version).expect_err("bad format_version");
        assert!(err.to_string().contains("format_version"), "{err}");

        let bad_prop = format!("{tags_src}\nextra_unknown = 123\n");
        let err = validate_tags_toml("tags.toml", &bad_prop).expect_err("unknown property");
        assert!(err.to_string().contains("extra_unknown"), "{err}");

        let bad_feature = tags_src.replacen("id = \"Case\"", "id = \"BadFeature\"", 1);
        let err = validate_tags_toml("tags.toml", &bad_feature).expect_err("invalid feature");
        assert!(err.to_string().contains("/feature/0/id"), "{err}");

        let dup_wikt = tags_src.replacen(
            "wiktionary = [\"vocative\"]",
            "wiktionary = [\"nominative\"]",
            1,
        );
        let err = compile_language_strings(
            "2026.12.1",
            "tags.toml",
            &dup_wikt,
            &[LanguageSources {
                language: "gem-pro",
                tables: &[(
                    "gem-pro/nouns.toml",
                    include_str!("../data/gem-pro/nouns.toml"),
                )],
                rules_file: (
                    "gem-pro/rules.toml",
                    include_str!("../data/gem-pro/rules.toml"),
                ),
                accepted_file: (
                    "gem-pro/accepted.toml",
                    include_str!("../data/gem-pro/accepted.toml"),
                ),
                names_file: None,
            }],
        )
        .expect_err("duplicate wiktionary tag");
        assert!(err.to_string().contains("wiktionary[0]"), "{err}");

        let implied_with_wikt = tags_src.replacen(
            "implied = true\nwiktionary = []",
            "implied = true\nwiktionary = [\"finite\"]",
            1,
        );
        let err = compile_language_strings(
            "2026.12.1",
            "tags.toml",
            &implied_with_wikt,
            &[LanguageSources {
                language: "gem-pro",
                tables: &[(
                    "gem-pro/nouns.toml",
                    include_str!("../data/gem-pro/nouns.toml"),
                )],
                rules_file: (
                    "gem-pro/rules.toml",
                    include_str!("../data/gem-pro/rules.toml"),
                ),
                accepted_file: (
                    "gem-pro/accepted.toml",
                    include_str!("../data/gem-pro/accepted.toml"),
                ),
                names_file: None,
            }],
        )
        .expect_err("implied with non-empty wiktionary list");
        assert!(err.to_string().contains("wiktionary"), "{err}");

        let unordered_slot =
            tags_src.replacen("\"Case=Nom|Number=Sing\"", "\"Number=Sing|Case=Nom\"", 1);
        let err = compile_language_strings(
            "2026.12.1",
            "tags.toml",
            &unordered_slot,
            &[LanguageSources {
                language: "gem-pro",
                tables: &[(
                    "gem-pro/nouns.toml",
                    include_str!("../data/gem-pro/nouns.toml"),
                )],
                rules_file: (
                    "gem-pro/rules.toml",
                    include_str!("../data/gem-pro/rules.toml"),
                ),
                accepted_file: (
                    "gem-pro/accepted.toml",
                    include_str!("../data/gem-pro/accepted.toml"),
                ),
                names_file: None,
            }],
        )
        .expect_err("unordered slot");
        assert!(err.to_string().contains("slot_order.NOUN[0]"), "{err}");
    }

    #[test]
    fn invalid_tables_rules_and_accepted_fail_naming_offending_field() {
        let bad_table_prop = r#"
format_version = 1
language = "gem-pro"

[[class]]
id = "noun.a.n"
pos = "NOUN"
gender = "Neut"
lemma_endings = "ą"
stem = { strip = "ą" }
source = "wiktionary:gem-decl-noun"
"#;
        let err = validate_table_toml("nouns.toml", bad_table_prop).expect_err("typo field");
        assert!(err.to_string().contains("lemma_endings"), "{err}");

        let empty_slot = r#"
format_version = 1
language = "gem-pro"

[[class]]
id = "noun.a.n"
pos = "NOUN"
gender = "Neut"
lemma_ending = "ą"
stem = { strip = "ą" }
source = "wiktionary:gem-decl-noun"

[class.slots]
"Case=Nom|Number=Sing" = []
"#;
        let err = validate_table_toml("nouns.toml", empty_slot).expect_err("empty slot array");
        assert!(
            err.to_string()
                .contains("/class/0/slots/Case=Nom|Number=Sing"),
            "{err}"
        );

        let bad_pos = r#"
format_version = 1
language = "gem-pro"

[[class]]
id = "noun.a.n"
pos = "ADV"
stem = { strip = "ą" }
source = "wiktionary:gem-decl-noun"
"#;
        let err = validate_table_toml("nouns.toml", bad_pos).expect_err("bad pos");
        assert!(err.to_string().contains("/class/0/pos"), "{err}");

        let bad_rule_ref = r#"
format_version = 1
language = "gem-pro"

[[class]]
id = "noun.a.n"
pos = "NOUN"
gender = "Neut"
lemma_ending = "ą"
stem = { strip = "ą" }
rules = ["gem.missing"]
source = "wiktionary:gem-decl-noun"
"#;
        let err = compile_language_strings(
            "2026.12.1",
            "tags.toml",
            include_str!("../data/tags.toml"),
            &[LanguageSources {
                language: "gem-pro",
                tables: &[("gem-pro/nouns.toml", bad_rule_ref)],
                rules_file: (
                    "gem-pro/rules.toml",
                    include_str!("../data/gem-pro/rules.toml"),
                ),
                accepted_file: (
                    "gem-pro/accepted.toml",
                    include_str!("../data/gem-pro/accepted.toml"),
                ),
                names_file: None,
            }],
        )
        .expect_err("unknown rule");
        assert!(err.file == "gem-pro/nouns.toml", "{err}");
        assert!(err.to_string().contains("class[0].rules[0]"), "{err}");

        let ending_mismatch = r#"
format_version = 1
language = "gem-pro"

[[class]]
id = "noun.a.n"
pos = "NOUN"
gender = "Neut"
lemma_ending = "az"
stem = { strip = "ą" }
source = "wiktionary:gem-decl-noun"
"#;
        let err = compile_language_strings(
            "2026.12.1",
            "tags.toml",
            include_str!("../data/tags.toml"),
            &[LanguageSources {
                language: "gem-pro",
                tables: &[("gem-pro/nouns.toml", ending_mismatch)],
                rules_file: (
                    "gem-pro/rules.toml",
                    include_str!("../data/gem-pro/rules.toml"),
                ),
                accepted_file: (
                    "gem-pro/accepted.toml",
                    include_str!("../data/gem-pro/accepted.toml"),
                ),
                names_file: None,
            }],
        )
        .expect_err("ending mismatch");
        assert!(err.file == "gem-pro/nouns.toml", "{err}");
        assert!(err.to_string().contains("class[0].lemma_ending"), "{err}");

        let bad_rules_sources = r#"
format_version = 1
language = "gem-pro"

[[rule]]
id = "gem.raise-e"
match = "e"
action = { replace = "i" }
mode = "variant"
sources = []
examples = ["swirdis"]
"#;
        let err = validate_rules_toml("rules.toml", bad_rules_sources).expect_err("empty sources");
        assert!(err.to_string().contains("/rule/0/sources"), "{err}");

        let bad_rules_regex = r#"
format_version = 1
language = "gem-pro"

[[rule]]
id = "gem.raise-e"
match = "e"
right_context = "[^aeiou]*[i]"
action = { replace = "i" }
mode = "variant"
sources = ["Ringe 2017"]
examples = ["swirdis"]
"#;
        let err = validate_rules_toml("rules.toml", bad_rules_regex).expect_err("regex context");
        assert!(err.to_string().contains("/rule/0/right_context"), "{err}");

        let unknown_rule_class = r#"
format_version = 1
language = "gem-pro"

[[rule]]
id = "gem.raise-e"
match = "e"
right_context = "@Missing* [i]"
action = { replace = "i" }
mode = "variant"
sources = ["Ringe 2017"]
examples = ["swirdis"]
"#;
        let err = compile_language_strings(
            "2026.12.1",
            "tags.toml",
            include_str!("../data/tags.toml"),
            &[LanguageSources {
                language: "gem-pro",
                tables: &[(
                    "gem-pro/nouns.toml",
                    include_str!("../data/gem-pro/nouns.toml"),
                )],
                rules_file: ("gem-pro/rules.toml", unknown_rule_class),
                accepted_file: (
                    "gem-pro/accepted.toml",
                    include_str!("../data/gem-pro/accepted.toml"),
                ),
                names_file: None,
            }],
        )
        .expect_err("unknown letter class in context");
        assert!(err.to_string().contains("rule[0].right_context"), "{err}");

        let combining_in_inline_set = r#"
format_version = 1
language = "gem-pro"

[[rule]]
id = "gem.raise-e"
match = "e"
right_context = "[į̄]"
action = { replace = "i" }
mode = "variant"
sources = ["Ringe 2017"]
examples = ["swirdis"]
"#;
        let err = compile_language_strings(
            "2026.12.1",
            "tags.toml",
            include_str!("../data/tags.toml"),
            &[LanguageSources {
                language: "gem-pro",
                tables: &[(
                    "gem-pro/nouns.toml",
                    include_str!("../data/gem-pro/nouns.toml"),
                )],
                rules_file: ("gem-pro/rules.toml", combining_in_inline_set),
                accepted_file: (
                    "gem-pro/accepted.toml",
                    include_str!("../data/gem-pro/accepted.toml"),
                ),
                names_file: None,
            }],
        )
        .expect_err("combining mark in inline context set");
        assert_eq!(err.file, "gem-pro/rules.toml");
        assert!(err.to_string().contains("rule[0].right_context"), "{err}");

        let dup_class_toml = r#"
format_version = 1
language = "gem-pro"

[[class]]
id = "noun.a.n"
pos = "NOUN"
gender = "Neut"
lemma_ending = "ą"
stem = { strip = "ą" }
source = "wiktionary:gem-decl-noun"

[[class]]
id = "noun.a.n"
pos = "NOUN"
gender = "Neut"
lemma_ending = "ą"
stem = { strip = "ą" }
source = "wiktionary:gem-decl-noun"
"#;
        let err = compile_language_strings(
            "2026.12.1",
            "tags.toml",
            include_str!("../data/tags.toml"),
            &[LanguageSources {
                language: "gem-pro",
                tables: &[("gem-pro/nouns.toml", dup_class_toml)],
                rules_file: (
                    "gem-pro/rules.toml",
                    include_str!("../data/gem-pro/rules.toml"),
                ),
                accepted_file: (
                    "gem-pro/accepted.toml",
                    include_str!("../data/gem-pro/accepted.toml"),
                ),
                names_file: None,
            }],
        )
        .expect_err("duplicate class in TOML");
        assert_eq!(err.file, "gem-pro/nouns.toml");
        assert!(err.to_string().contains("class[1].id"), "{err}");
        assert!(err.to_string().contains("duplicate class"), "{err}");

        let bad_rule_class_empty = r#"
format_version = 1
language = "gem-pro"

[classes]
Bad = [""]

[[rule]]
id = "gem.raise-e"
match = "e"
action = { replace = "i" }
mode = "variant"
sources = ["Ringe 2017"]
examples = ["swirdis"]
"#;
        let err = wurda_morphology::authoring::compiler::compile_sources(
            "2026.12.1",
            "tags.toml",
            include_str!("../data/tags.toml"),
            &[LanguageSources {
                language: "gem-pro",
                tables: &[(
                    "gem-pro/nouns.toml",
                    include_str!("../data/gem-pro/nouns.toml"),
                )],
                rules_file: ("gem-pro/rules.toml", bad_rule_class_empty),
                accepted_file: (
                    "gem-pro/accepted.toml",
                    include_str!("../data/gem-pro/accepted.toml"),
                ),
                names_file: None,
            }],
        )
        .expect_err("empty rule class entry");
        assert_eq!(err.file, "gem-pro/rules.toml");
        assert_eq!(err.field, "classes.Bad[0]");

        let bad_accepted = r#"
format_version = 1
language = "gem-pro"

[[accepted]]
entry_id = "swerdą"
slot = "Case=Ins|Number=Plur"
wurda_forms = ["swerdamiz"]
wiktionary_forms = ["swerdamaz"]
reason = "Checked against Ringe"
reviewer = "andrew"
date = "2026/12/17"
"#;
        let err = validate_accepted_toml("accepted.toml", bad_accepted).expect_err("bad date");
        assert!(err.to_string().contains("/accepted/0/date"), "{err}");
    }
}
