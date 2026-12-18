# wurda-morphology

Pure Rust inflection generator and morphological analyser for old Germanic languages, starting with Proto-Germanic (`gem-pro`), part of the [Wurda](https://github.com/andskur/wurda) project.

## Features

- **Deterministic paradigm generation**: Produces complete inflectional paradigms (`Paradigm`, `Row`, `Form`) with canonical slot ordering (`data/tags.toml`), rule traces (`Form.rules`), and per-lemma overrides (`Override::Forms`, `Override::Add`, `Override::Defective`, `Override::Full`) via `Morphology::generate`.
- **Reverse morphological analysis**: Matches surface forms against a reversed-suffix trie and reverses bounded sound-law / junction rules (`Morphology::analyse`), returning deterministic integer-scored `Analysis` candidates (`DEFAULT_MAX_ANALYSES = 10`, capped at `MAX_ANALYSES = 20`).
- **Sound-law and junction rules**: Compiled rule engine (`rules.toml`) applying declarative letter-class and context patterns (`gem.raise-e`, `gem.raise-eu`, `gem.sievers-ij`, `gem.vocalize-ji`, weak dental/passive alternations) deterministically across `46` Proto-Germanic classes (`21` noun, `7` adjective, `17` verb, `1` `pron.full`) and `20` rules.
- **No runtime I/O and wasm32-ready**: `#![forbid(unsafe_code)]`, zero file, network, clock, or randomness dependencies in the runtime core, loading either compiled-in defaults (`Morphology::builtin()`) or runtime `WURDATP\0` table-pack bytes (`Morphology::from_table_pack`).
- **Optional `authoring` feature**: Enables TOML table compilation (`authoring::compiler`), JSON Schema Draft 2020-12 validation (`schemas/`), and Wiktionary Wiktextract extract comparison (`authoring::report::compare_extract_jsonl`).

## Usage

```rust
use wurda_morphology::{
    AnalyseRequest, Gender, GenerateRequest, Morphology, PrincipalParts,
};

let morph = Morphology::builtin();

// Generate a Proto-Germanic neuter a-stem noun paradigm.
let swerda = morph.generate(&GenerateRequest {
    language: "gem-pro",
    lemma: "swerdą",
    class: "noun.a.n",
    gender: Some(Gender::Neut),
    stems: None,
    overrides: &[],
})?;
assert_eq!(swerda.rows.len(), 12);

// Generate a strong verb using explicit principal parts.
let belgana = morph.generate(&GenerateRequest {
    language: "gem-pro",
    lemma: "belganą",
    class: "verb.st.3",
    gender: None,
    stems: Some(&PrincipalParts {
        present: "belg".to_string(),
        past_sing: "balg".to_string(),
        past_plur: "bulg".to_string(),
        past_participle: "bulg".to_string(),
    }),
    overrides: &[],
})?;
assert_eq!(belgana.rows.len(), 51);

// Analyse an inflected surface form back to candidate lemmas and slots.
let candidates = morph.analyse(&AnalyseRequest {
    language: "gem-pro",
    form: "swerdamaz",
    max: 0,
})?;
assert_eq!(candidates[0].lemma, "swerdaz");
assert_eq!(candidates[0].slot.to_string(), "Case=Dat|Number=Plur");
```

See [src/lib.rs](src/lib.rs) for the complete public API (`compare`, `filter_accepted_differences`, `classes`, `rules`, `rule_classes`, `accepted`, and `tags`).

## Building and testing

```sh
cargo build
cargo test --workspace --all-features
cargo test --test conformance_vectors --all-features
cargo check --target wasm32-unknown-unknown
cargo doc --no-deps
```

## Documentation and conformance

- [docs/spec.md](docs/spec.md): Architecture, table format, `WURDATP\0` binary pack specification, and Rust API contract.
- [tests/vectors/morphology.json](tests/vectors/morphology.json): Deterministic full-response conformance vectors for generation, analysis, error codes, `accepted.toml` filtering, and Wiktionary comparison.
- [docs/class-census.md](docs/class-census.md): Template census against the pinned `2026-10-01` Wiktextract Proto-Germanic extract.
- [docs/comparison-report.md](docs/comparison-report.md): Generated Wiktionary comparison summary across `5,764` extract lines.
- [docs/decisions.md](docs/decisions.md): Recorded design and linguistic engineering decisions.
- [CONTRIBUTING.md](CONTRIBUTING.md): Contribution rules and source citation requirements.

## License

Licensed under the Mozilla Public License, version 2.0 (see [LICENSE](LICENSE)).
