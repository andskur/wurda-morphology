use core::fmt;
use std::fs;
use std::path::Path;

use serde_json::Value as JsonValue;

use crate::toml_compiler::{LanguageSources, compile_sources};

const TAGS_SCHEMA: &str = include_str!("../../schemas/tags.schema.json");
const TABLE_SCHEMA: &str = include_str!("../../schemas/paradigm-table.schema.json");
const RULES_SCHEMA: &str = include_str!("../../schemas/rules.schema.json");
const ACCEPTED_SCHEMA: &str = include_str!("../../schemas/accepted.schema.json");

const TABLE_FILES: &[&str] = &[
    "nouns.toml",
    "adjectives.toml",
    "verbs.toml",
    "pronouns.toml",
];

/// Error returned during authoring schema validation or table pack compilation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuthoringError {
    pub file: String,
    pub field: String,
    pub message: String,
}

impl AuthoringError {
    fn new(file: impl Into<String>, field: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            file: file.into(),
            field: field.into(),
            message: message.into(),
        }
    }
}

impl fmt::Display for AuthoringError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: field `{}`: {}", self.file, self.field, self.message)
    }
}

impl std::error::Error for AuthoringError {}

/// Validates a `tags.toml` string against `schemas/tags.schema.json`.
pub fn validate_tags_toml(file: &str, toml_str: &str) -> Result<(), AuthoringError> {
    validate_toml_with_schema(file, toml_str, TAGS_SCHEMA)
}

/// Validates a paradigm table TOML string against `schemas/paradigm-table.schema.json`.
pub fn validate_table_toml(file: &str, toml_str: &str) -> Result<(), AuthoringError> {
    validate_toml_with_schema(file, toml_str, TABLE_SCHEMA)
}

/// Validates a `rules.toml` string against `schemas/rules.schema.json`.
pub fn validate_rules_toml(file: &str, toml_str: &str) -> Result<(), AuthoringError> {
    validate_toml_with_schema(file, toml_str, RULES_SCHEMA)
}

/// Validates an `accepted.toml` string against `schemas/accepted.schema.json`.
pub fn validate_accepted_toml(file: &str, toml_str: &str) -> Result<(), AuthoringError> {
    validate_toml_with_schema(file, toml_str, ACCEPTED_SCHEMA)
}

fn validate_toml_with_schema(
    file: &str,
    toml_str: &str,
    schema_json: &str,
) -> Result<(), AuthoringError> {
    let toml_value: toml::Value = toml::from_str(toml_str)
        .map_err(|err| AuthoringError::new(file, "toml", err.to_string()))?;
    let instance: JsonValue = serde_json::to_value(&toml_value)
        .map_err(|err| AuthoringError::new(file, "json", err.to_string()))?;
    let schema: JsonValue = serde_json::from_str(schema_json)
        .map_err(|err| AuthoringError::new(file, "schema", err.to_string()))?;
    let validator = jsonschema::validator_for(&schema)
        .map_err(|err| AuthoringError::new(file, "schema", err.to_string()))?;

    if let Err(err) = validator.validate(&instance) {
        let mut field = err.instance_path().to_string();
        if field.is_empty() {
            field = "$".to_string();
        }
        return Err(AuthoringError::new(file, field, err.to_string()));
    }
    Ok(())
}

/// Validates against JSON Schemas and compiles in-memory TOML inputs into `WURDATP\0` bytes.
pub fn compile_language_strings(
    version: &str,
    tags_file: &str,
    tags_src: &str,
    languages: &[LanguageSources<'_>],
) -> Result<Vec<u8>, AuthoringError> {
    validate_tags_toml(tags_file, tags_src)?;
    for lang in languages {
        for &(file, src) in lang.tables {
            validate_table_toml(file, src)?;
        }
        validate_rules_toml(lang.rules_file.0, lang.rules_file.1)?;
        validate_accepted_toml(lang.accepted_file.0, lang.accepted_file.1)?;
    }
    compile_sources(version, tags_file, tags_src, languages)
        .map_err(|err| AuthoringError::new(err.file, err.field, err.message))
}

/// Reads a `data/` directory, validates every file against JSON Schemas, and compiles a table pack.
pub fn compile_data_dir(version: &str, data_dir: &Path) -> Result<Vec<u8>, AuthoringError> {
    let tags_path = data_dir.join("tags.toml");
    let tags_src = fs::read_to_string(&tags_path)
        .map_err(|err| AuthoringError::new("tags.toml", "io", err.to_string()))?;

    let mut lang_dirs = Vec::new();
    let entries =
        fs::read_dir(data_dir).map_err(|err| AuthoringError::new("data", "io", err.to_string()))?;
    for entry in entries {
        let entry = entry.map_err(|err| AuthoringError::new("data", "io", err.to_string()))?;
        let path = entry.path();
        if path.is_dir()
            && let Some(name) = path.file_name().and_then(|n| n.to_str())
        {
            lang_dirs.push((name.to_string(), path));
        }
    }
    lang_dirs.sort_by(|a, b| a.0.cmp(&b.0));

    struct OwnedLanguage {
        lang: String,
        tables: Vec<(String, String)>,
        rules: (String, String),
        accepted: (String, String),
    }

    let mut owned = Vec::with_capacity(lang_dirs.len());
    for (lang, dir) in lang_dirs {
        let mut tables = Vec::new();
        for &table_name in TABLE_FILES {
            let p = dir.join(table_name);
            if p.exists() {
                let rel = format!("{lang}/{table_name}");
                let content = fs::read_to_string(&p)
                    .map_err(|err| AuthoringError::new(&rel, "io", err.to_string()))?;
                tables.push((rel, content));
            }
        }
        let rules_rel = format!("{lang}/rules.toml");
        let rules_src = fs::read_to_string(dir.join("rules.toml"))
            .map_err(|err| AuthoringError::new(&rules_rel, "io", err.to_string()))?;
        let accepted_rel = format!("{lang}/accepted.toml");
        let accepted_src = fs::read_to_string(dir.join("accepted.toml"))
            .map_err(|err| AuthoringError::new(&accepted_rel, "io", err.to_string()))?;
        owned.push(OwnedLanguage {
            lang,
            tables,
            rules: (rules_rel, rules_src),
            accepted: (accepted_rel, accepted_src),
        });
    }

    let table_refs: Vec<Vec<(&str, &str)>> = owned
        .iter()
        .map(|o| {
            o.tables
                .iter()
                .map(|(f, s)| (f.as_str(), s.as_str()))
                .collect()
        })
        .collect();

    let sources: Vec<LanguageSources<'_>> = owned
        .iter()
        .zip(table_refs.iter())
        .map(|(o, t)| LanguageSources {
            language: o.lang.as_str(),
            tables: t.as_slice(),
            rules_file: (o.rules.0.as_str(), o.rules.1.as_str()),
            accepted_file: (o.accepted.0.as_str(), o.accepted.1.as_str()),
        })
        .collect();

    compile_language_strings(version, "tags.toml", &tags_src, &sources)
}
