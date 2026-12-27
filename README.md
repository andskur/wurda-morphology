# wurda-morphology

Pure-Rust inflection generator and reverse morphological analyser for old Germanic languages (Proto-Germanic `gem-pro`, Old Norse `non`, and Gothic `got`), part of the [Wurda](https://github.com/andskur/wurda) project. It generates full paradigms from declarative TOML tables and junction rules, and reverses inflected forms back to candidate lemmas and grammatical slots without runtime I/O, clocks, randomness, or `unsafe` code.

## Example

```rust
use wurda_morphology::{AnalyseRequest, Gender, GenerateRequest, Morphology};

let morph = Morphology::builtin();

let swerda = morph.generate(&GenerateRequest {
    language: "gem-pro",
    lemma: "swerdą",
    class: "noun.a.n",
    gender: Some(Gender::Neut),
    stems: None,
    overrides: &[],
})?;
assert_eq!(swerda.rows.len(), 12);

let candidates = morph.analyse(&AnalyseRequest {
    language: "gem-pro",
    form: "swerdamaz",
    max: 0,
})?;
assert_eq!(candidates[0].lemma, "swerdaz");
assert_eq!(candidates[0].slot.to_string(), "Case=Dat|Number=Plur");
```

## Status and Licence

Status: `0.6.0`, not released yet; `0.5.0` with Old English is published on crates.io and GitHub Releases (supports Proto-Germanic `gem-pro` and Old Norse `non` inflection tables, including definite articles, mediopassive `-sk` forms, and `runic_text`, Gothic `got` noun, adjective, and verb tables, Old English `ang` noun, adjective, verb, and pronoun tables, and Old Frisian `ofs` noun and verb tables; Wiktionary comparison differences are documented in [docs/comparison-report.md](docs/comparison-report.md)).

Licensed under the Mozilla Public License, version 2.0 (see [LICENSE](LICENSE)).

## Capabilities

- **Deterministic paradigm generation** (`Morphology::generate`): Produces complete paradigms with canonical slot ordering ([data/tags.toml](data/tags.toml)), rule traces, and per-lemma overrides (`Forms`, `Add`, `Defective`, `Full`).
- **Reverse morphological analysis** (`Morphology::analyse`): Matches surface forms against a reversed-suffix trie and reverses bounded sound-law and junction rules (`DEFAULT_MAX_ANALYSES = 10`, capped at `MAX_ANALYSES = 20`).
- **Declarative tables and junction rules**: Covers 46 Proto-Germanic classes (21 noun, 7 adjective, 17 verb, 1 `pron.full`) and 20 rules (`gem.raise-e`, `gem.raise-eu`, `gem.sievers-ij`, `gem.vocalize-ji`, weak dental/passive alternations).
- **No runtime I/O and wasm32-ready**: Loads compiled-in defaults (`Morphology::builtin()`) or runtime `WURDATP\0` table-pack bytes (`Morphology::from_table_pack`).
- **Optional `authoring` feature**: Enables TOML table compilation, Draft 2020-12 JSON Schema validation ([schemas/](schemas/)), and Wiktionary Wiktextract extract comparison.

## Building and Testing

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo check --target wasm32-unknown-unknown
cargo doc --no-deps
```

## Documentation and Conformance

- Architecture, table format, and Rust API contract: [docs/spec.md](docs/spec.md)
- Conformance vector suite: [tests/vectors/morphology.json](tests/vectors/morphology.json)
- Template census and Wiktionary comparison report: [docs/class-census.md](docs/class-census.md), [docs/comparison-report.md](docs/comparison-report.md)
- Decision log: [docs/decisions.md](docs/decisions.md)
- Contribution and source citation rules: [CONTRIBUTING.md](CONTRIBUTING.md)
