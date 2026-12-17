#![forbid(unsafe_code)]

use std::env;
use std::fs;
use std::path::PathBuf;

#[allow(dead_code)]
#[path = "src/authoring/compiler.rs"]
mod authoring_compiler;
#[allow(dead_code)]
#[path = "src/authoring/data_dir.rs"]
mod data_dir;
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

use authoring_compiler::{compile_sources, parse_manifest};
use data_dir::read_data_dir;
use tablepack::decode_table_pack;

fn main() {
    for path in [
        "build.rs",
        "data",
        "schemas",
        "src/error.rs",
        "src/rules.rs",
        "src/tablepack.rs",
        "src/tables.rs",
        "src/tags.rs",
        "src/authoring/compiler.rs",
        "src/authoring/data_dir.rs",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let contents = read_data_dir(&manifest_dir.join("data")).unwrap_or_else(|err| {
        panic!(
            "failed to read data/ at {} (`{}`): {}",
            err.file, err.field, err.message
        )
    });
    let version = parse_manifest("manifest.toml", &contents.manifest).unwrap_or_else(|err| {
        panic!(
            "failed to parse {} (`{}`): {}",
            err.file, err.field, err.message
        )
    });
    let table_refs = contents.table_refs();
    let sources = contents.as_sources(&table_refs);

    let bytes =
        compile_sources(&version, "tags.toml", &contents.tags, &sources).unwrap_or_else(|err| {
            panic!(
                "failed to compile builtin table pack at {} (`{}`): {}",
                err.file, err.field, err.message
            )
        });

    // Verify round-trip decoding at build time so Morphology::builtin() cannot fail at runtime.
    decode_table_pack(&bytes).unwrap_or_else(|err| {
        panic!("compiled builtin table pack failed self-check: {err}");
    });

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    fs::write(out_dir.join("builtin.wurdatp"), bytes).expect("write builtin.wurdatp");
}
