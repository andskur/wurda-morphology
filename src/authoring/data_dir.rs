//! Shared data-directory reader used by both `build.rs` and `authoring`.

use std::fs;
use std::path::Path;

use crate::authoring_compiler::{CompileError, LanguageSources};

/// Canonical per-language paradigm table files (`nouns.toml`, `adjectives.toml`, `verbs.toml`,
/// and `pronouns.toml`).
pub const TABLE_FILES: &[&str] = &[
    "nouns.toml",
    "adjectives.toml",
    "verbs.toml",
    "pronouns.toml",
];

/// Loaded raw TOML strings for one language directory.
pub struct OwnedLanguageDir {
    /// Language tag matching the directory name.
    pub language: String,
    /// Loaded `(relative_path, toml_source)` pairs for table files.
    pub tables: Vec<(String, String)>,
    /// Loaded `(relative_path, toml_source)` for `rules.toml`.
    pub rules: (String, String),
    /// Loaded `(relative_path, toml_source)` for `accepted.toml`.
    pub accepted: (String, String),
    /// Optional loaded `(relative_path, toml_source)` for `names.toml`.
    pub names: Option<(String, String)>,
}

/// Loaded raw TOML strings from a `data/` root directory.
pub struct DataDirContents {
    /// Raw contents of `data/manifest.toml`.
    pub manifest: String,
    /// Raw contents of `data/tags.toml`.
    pub tags: String,
    /// Sorted per-language directories and their TOML files.
    pub languages: Vec<OwnedLanguageDir>,
}

impl DataDirContents {
    /// Borrows loaded language files as `LanguageSources` slices for compilation.
    pub fn as_sources<'a>(
        &'a self,
        table_refs: &'a [Vec<(&'a str, &'a str)>],
    ) -> Vec<LanguageSources<'a>> {
        self.languages
            .iter()
            .zip(table_refs.iter())
            .map(|(lang, tables)| LanguageSources {
                language: lang.language.as_str(),
                tables: tables.as_slice(),
                rules_file: (lang.rules.0.as_str(), lang.rules.1.as_str()),
                accepted_file: (lang.accepted.0.as_str(), lang.accepted.1.as_str()),
                names_file: lang.names.as_ref().map(|(f, s)| (f.as_str(), s.as_str())),
            })
            .collect()
    }

    /// Builds borrowed `(file, content)` table slices aligned with `self.languages`.
    pub fn table_refs(&self) -> Vec<Vec<(&str, &str)>> {
        self.languages
            .iter()
            .map(|lang| {
                lang.tables
                    .iter()
                    .map(|(f, s)| (f.as_str(), s.as_str()))
                    .collect()
            })
            .collect()
    }
}

/// Reads `manifest.toml`, `tags.toml`, and all language directories under `data_dir`.
pub fn read_data_dir(data_dir: &Path) -> Result<DataDirContents, CompileError> {
    let manifest = fs::read_to_string(data_dir.join("manifest.toml"))
        .map_err(|err| CompileError::new("manifest.toml", "io", err.to_string()))?;
    let tags = fs::read_to_string(data_dir.join("tags.toml"))
        .map_err(|err| CompileError::new("tags.toml", "io", err.to_string()))?;

    let mut lang_dirs = Vec::new();
    let entries =
        fs::read_dir(data_dir).map_err(|err| CompileError::new("data", "io", err.to_string()))?;
    for entry in entries {
        let entry = entry.map_err(|err| CompileError::new("data", "io", err.to_string()))?;
        let path = entry.path();
        if path.is_dir()
            && let Some(name) = path.file_name().and_then(|n| n.to_str())
        {
            lang_dirs.push((name.to_string(), path));
        }
    }
    lang_dirs.sort_by(|a, b| a.0.cmp(&b.0));

    let mut languages = Vec::with_capacity(lang_dirs.len());
    for (lang, dir) in lang_dirs {
        let mut tables = Vec::new();
        for &table_name in TABLE_FILES {
            let p = dir.join(table_name);
            if p.exists() {
                let rel = format!("{lang}/{table_name}");
                let content = fs::read_to_string(&p)
                    .map_err(|err| CompileError::new(&rel, "io", err.to_string()))?;
                tables.push((rel, content));
            }
        }
        let rules_rel = format!("{lang}/rules.toml");
        let rules_src = fs::read_to_string(dir.join("rules.toml"))
            .map_err(|err| CompileError::new(&rules_rel, "io", err.to_string()))?;
        let accepted_rel = format!("{lang}/accepted.toml");
        let accepted_src = fs::read_to_string(dir.join("accepted.toml"))
            .map_err(|err| CompileError::new(&accepted_rel, "io", err.to_string()))?;
        let names_path = dir.join("names.toml");
        let names = if names_path.exists() {
            let names_rel = format!("{lang}/names.toml");
            let names_src = fs::read_to_string(&names_path)
                .map_err(|err| CompileError::new(&names_rel, "io", err.to_string()))?;
            Some((names_rel, names_src))
        } else {
            None
        };
        languages.push(OwnedLanguageDir {
            language: lang,
            tables,
            rules: (rules_rel, rules_src),
            accepted: (accepted_rel, accepted_src),
            names,
        });
    }

    Ok(DataDirContents {
        manifest,
        tags,
        languages,
    })
}
