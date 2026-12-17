use wurda_morphology::{
    Feature, Gender, MorphError, Morphology, Origin, Override, PartOfSpeech, Row, Slot, StemRule,
    Value,
};

#[test]
fn builtin_pack_loads_and_exposes_spec_tables() {
    let morph = Morphology::builtin();
    assert_eq!(morph.table_pack_version(), env!("CARGO_PKG_VERSION"));

    let langs = morph.languages();
    assert_eq!(langs.len(), 1);
    assert_eq!(langs[0].id, "gem-pro");

    let classes = morph.classes("gem-pro").expect("gem-pro classes");
    assert!(classes.len() >= 40);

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
    assert_eq!(a_neut.rules, vec!["gem.raise-e".to_string()]);
    assert_eq!(a_neut.slots.len(), 12);
    assert_eq!(a_neut.slots[0].slot.to_string(), "Case=Nom|Number=Sing");
    assert_eq!(a_neut.slots[0].endings, vec!["ą"]);
    assert_eq!(a_neut.slots[1].slot.to_string(), "Case=Nom|Number=Plur");
    assert_eq!(a_neut.slots[6].slot.to_string(), "Case=Gen|Number=Sing");
    assert_eq!(a_neut.slots[6].endings, vec!["as", "is"]);
    assert_eq!(a_neut.slots[11].slot.to_string(), "Case=Ins|Number=Plur");
    assert_eq!(a_neut.slots[11].endings, vec!["amiz"]);

    let i_fem = morph.class("gem-pro", "noun.i.f").expect("noun.i.f");
    assert_eq!(i_fem.slots.len(), 12);
    assert_eq!(i_fem.slots[7].slot.to_string(), "Case=Gen|Number=Plur");
    assert_eq!(i_fem.slots[7].endings, vec!["ijǫ̂"]);

    let rules = morph.rules("gem-pro").expect("gem-pro rules");
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].id, "gem.raise-e");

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
fn slot_parsing_and_override_variants() {
    let slot = Slot::parse("Number=Plur|Case=Dat").expect("parse slot");
    assert_eq!(slot.to_string(), "Case=Dat|Number=Plur");

    let err = Slot::parse("Case=Sing").expect_err("invalid feature-value");
    assert!(err.contains("Sing"));
    assert!(err.contains("Case"));

    let ov_forms = Override::Forms {
        slot: slot.clone(),
        forms: vec!["swerdamaz".to_string()],
    };
    let ov_add = Override::Add {
        slot: slot.clone(),
        form: "swerdōz".to_string(),
    };
    let ov_def = Override::Defective { slot: slot.clone() };
    let ov_full = Override::Full {
        rows: vec![Row {
            slot,
            forms: vec![wurda_morphology::Form {
                text: "ik".to_string(),
                origin: Origin::Override,
                rules: Vec::new(),
            }],
        }],
    };
    assert!(matches!(ov_forms, Override::Forms { .. }));
    assert!(matches!(ov_add, Override::Add { .. }));
    assert!(matches!(ov_def, Override::Defective { .. }));
    assert!(matches!(ov_full, Override::Full { .. }));
}

#[test]
fn runtime_loader_rejects_corrupt_and_invalid_table_packs() {
    use sha2::{Digest, Sha256};
    use wurda_morphology::tablepack::{FORMAT_MAJOR, FORMAT_MINOR, MAGIC, encode_table_pack};

    // Valid pack constructed in memory from builtin payload.
    let valid_bytes = encode_table_pack(
        "0.1.0-test",
        &wurda_morphology::TablePackPayload {
            format_version: 1,
            tags: Morphology::builtin().tags().clone(),
            languages: vec![wurda_morphology::LanguageTable {
                language: "gem-pro".to_string(),
                classes: Morphology::builtin()
                    .classes("gem-pro")
                    .expect("classes")
                    .to_vec(),
                rules: Morphology::builtin()
                    .rules("gem-pro")
                    .expect("rules")
                    .to_vec(),
                accepted: Morphology::builtin()
                    .accepted("gem-pro")
                    .expect("accepted")
                    .to_vec(),
            }],
        },
    )
    .expect("encode valid pack");

    let loaded = Morphology::from_table_pack(&valid_bytes).expect("load valid runtime bytes");
    assert_eq!(loaded.table_pack_version(), "0.1.0-test");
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

    // 3. Unsupported major version
    let mut bad_major = valid_bytes.clone();
    bad_major[8..10].copy_from_slice(&2u16.to_be_bytes());
    let err = Morphology::from_table_pack(&bad_major).expect_err("bad major");
    assert_eq!(err.code(), "table_pack");
    assert!(err.to_string().contains("major"));

    // 4. Payload hash mismatch
    let mut bad_hash = valid_bytes.clone();
    let last = bad_hash.len() - 1;
    bad_hash[last] ^= 0xFF;
    let err = Morphology::from_table_pack(&bad_hash).expect_err("hash mismatch");
    assert_eq!(err.code(), "table_pack");
    assert!(err.to_string().contains("SHA-256"));

    // 5. Trailing garbage byte -> length mismatch
    let mut trailing = valid_bytes.clone();
    trailing.push(0);
    let err = Morphology::from_table_pack(&trailing).expect_err("length mismatch");
    assert_eq!(err.code(), "table_pack");
    assert!(err.to_string().contains("length mismatch"));

    // 6. Garbage postcard payload with matching hash -> decode failure
    let garbage_payload = b"not-valid-postcard-data";
    let digest: [u8; 32] = Sha256::digest(garbage_payload).into();
    let mut bad_postcard = Vec::new();
    bad_postcard.extend_from_slice(MAGIC);
    bad_postcard.extend_from_slice(&FORMAT_MAJOR.to_be_bytes());
    bad_postcard.extend_from_slice(&FORMAT_MINOR.to_be_bytes());
    bad_postcard.extend_from_slice(&1u16.to_be_bytes());
    bad_postcard.push(b'1');
    bad_postcard.extend_from_slice(&digest);
    bad_postcard.extend_from_slice(&(garbage_payload.len() as u32).to_be_bytes());
    bad_postcard.extend_from_slice(garbage_payload);
    let err = Morphology::from_table_pack(&bad_postcard).expect_err("postcard decode");
    assert_eq!(err.code(), "table_pack");
    assert!(err.to_string().contains("postcard"));
}

#[cfg(feature = "authoring")]
mod authoring_tests {
    use std::path::Path;

    use wurda_morphology::Morphology;
    use wurda_morphology::authoring::{
        compile_data_dir, compile_language_strings, validate_accepted_toml, validate_rules_toml,
        validate_table_toml, validate_tags_toml,
    };
    use wurda_morphology::toml_compiler::LanguageSources;

    #[test]
    fn data_dir_validates_against_schemas_and_compiles() {
        let data_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let bytes = compile_data_dir(env!("CARGO_PKG_VERSION"), &data_dir)
            .expect("data/ must validate against schemas and compile");
        let loaded = Morphology::from_table_pack(&bytes).expect("compiled bytes load");
        assert_eq!(
            loaded.classes("gem-pro").expect("classes"),
            Morphology::builtin().classes("gem-pro").expect("classes")
        );
    }

    #[test]
    fn invalid_tags_fail_naming_offending_field() {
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

        let unordered_slot =
            tags_src.replacen("\"Case=Nom|Number=Sing\"", "\"Number=Sing|Case=Nom\"", 1);
        let err = compile_language_strings(
            "0.1.0",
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
            "0.1.0",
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
            }],
        )
        .expect_err("unknown rule");
        assert!(err.to_string().contains("classes[0].rules[0]"), "{err}");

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
            "0.1.0",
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
            }],
        )
        .expect_err("ending mismatch");
        assert!(err.to_string().contains("lemma_ending"), "{err}");

        let bad_rules = r#"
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
        let err = validate_rules_toml("rules.toml", bad_rules).expect_err("empty sources");
        assert!(err.to_string().contains("/rule/0/sources"), "{err}");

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
