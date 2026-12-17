#![forbid(unsafe_code)]

use std::env;
use std::fs;
use std::path::PathBuf;

#[allow(dead_code)]
#[path = "src/error.rs"]
mod error;
#[allow(dead_code)]
#[path = "src/rules.rs"]
mod rules;
#[allow(dead_code)]
#[path = "src/tablepack.rs"]
mod tablepack;
#[allow(dead_code)]
#[path = "src/tables.rs"]
mod tables;
#[allow(dead_code)]
#[path = "src/tags.rs"]
mod tags;
#[path = "src/toml_compiler.rs"]
mod toml_compiler;

use toml_compiler::{LanguageSources, compile_sources};

const TABLE_FILES: &[&str] = &[
    "nouns.toml",
    "adjectives.toml",
    "verbs.toml",
    "pronouns.toml",
];

fn main() {
    println!("cargo:rerun-if-changed=data");

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let data_dir = manifest_dir.join("data");
    let tags_src = fs::read_to_string(data_dir.join("tags.toml")).expect("read data/tags.toml");

    let mut lang_dirs = Vec::new();
    for entry in fs::read_dir(&data_dir).expect("read data/") {
        let entry = entry.expect("dir entry");
        let path = entry.path();
        if path.is_dir()
            && let Some(name) = path.file_name().and_then(|n| n.to_str())
        {
            lang_dirs.push((name.to_string(), path));
        }
    }
    lang_dirs.sort_by(|a, b| a.0.cmp(&b.0));

    struct OwnedLang {
        name: String,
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
                tables.push((
                    format!("{lang}/{table_name}"),
                    fs::read_to_string(&p).expect("read table TOML"),
                ));
            }
        }
        let rules = (
            format!("{lang}/rules.toml"),
            fs::read_to_string(dir.join("rules.toml")).expect("read rules.toml"),
        );
        let accepted = (
            format!("{lang}/accepted.toml"),
            fs::read_to_string(dir.join("accepted.toml")).expect("read accepted.toml"),
        );
        owned.push(OwnedLang {
            name: lang,
            tables,
            rules,
            accepted,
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
            language: o.name.as_str(),
            tables: t.as_slice(),
            rules_file: (o.rules.0.as_str(), o.rules.1.as_str()),
            accepted_file: (o.accepted.0.as_str(), o.accepted.1.as_str()),
        })
        .collect();

    let version = env::var("CARGO_PKG_VERSION").expect("CARGO_PKG_VERSION");
    let bytes = compile_sources(&version, "tags.toml", &tags_src, &sources).unwrap_or_else(|err| {
        panic!(
            "failed to compile builtin table pack at {} (`{}`): {}",
            err.file, err.field, err.message
        )
    });

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    fs::write(out_dir.join("builtin.wurdatp"), bytes).expect("write builtin.wurdatp");
}
