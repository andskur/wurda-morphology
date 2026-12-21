//! Authoring tools: JSON Schema validation, TOML compilation, and table pack building.

pub mod compiler;
pub mod data_dir;
pub mod report;

use core::fmt;
use std::path::Path;

use serde_json::Value as JsonValue;

use compiler::{LanguageSources, compile_sources, parse_manifest};
use data_dir::read_data_dir;

const MANIFEST_SCHEMA: &str = include_str!("../../schemas/manifest.schema.json");
const TAGS_SCHEMA: &str = include_str!("../../schemas/tags.schema.json");
const TABLE_SCHEMA: &str = include_str!("../../schemas/paradigm-table.schema.json");
const RULES_SCHEMA: &str = include_str!("../../schemas/rules.schema.json");
const ACCEPTED_SCHEMA: &str = include_str!("../../schemas/accepted.schema.json");
const NAMES_SCHEMA: &str = include_str!("../../schemas/names.schema.json");

/// Error returned during authoring schema validation or table pack compilation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuthoringError {
    /// Source file name where validation or compilation failed.
    pub file: String,
    /// Offending JSON pointer or TOML field path.
    pub field: String,
    /// Human-readable error explanation.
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

/// Validates a `manifest.toml` string against `schemas/manifest.schema.json`.
pub fn validate_manifest_toml(file: &str, toml_str: &str) -> Result<(), AuthoringError> {
    validate_toml_with_schema(file, toml_str, MANIFEST_SCHEMA)
}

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

/// Validates a `names.toml` string against `schemas/names.schema.json`.
pub fn validate_names_toml(file: &str, toml_str: &str) -> Result<(), AuthoringError> {
    validate_toml_with_schema(file, toml_str, NAMES_SCHEMA)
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
    let compiled = jsonschema::draft202012::new(&schema)
        .map_err(|err| AuthoringError::new(file, "schema", err.to_string()))?;

    if let Err(err) = compiled.validate(&instance) {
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
        if let Some((names_file, names_src)) = lang.names_file {
            validate_names_toml(names_file, names_src)?;
        }
    }
    compile_sources(version, tags_file, tags_src, languages)
        .map_err(|err| AuthoringError::new(err.file, err.field, err.message))
}

/// Reads a `data/` directory, validates every file against JSON Schemas, and compiles a table pack.
pub fn compile_data_dir(data_dir: &Path) -> Result<Vec<u8>, AuthoringError> {
    let contents = read_data_dir(data_dir)
        .map_err(|err| AuthoringError::new(err.file, err.field, err.message))?;
    validate_manifest_toml("manifest.toml", &contents.manifest)?;
    let version = parse_manifest("manifest.toml", &contents.manifest)
        .map_err(|err| AuthoringError::new(err.file, err.field, err.message))?;
    let table_refs = contents.table_refs();
    let sources = contents.as_sources(&table_refs);
    compile_language_strings(&version, "tags.toml", &contents.tags, &sources)
}
