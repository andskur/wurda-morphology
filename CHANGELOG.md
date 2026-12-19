# Changelog

All notable changes to `wurda-morphology` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-19

### Added

- Pure-Rust inflection generator and reverse morphological analyser for old Germanic languages, starting with Proto-Germanic (`gem-pro`), without runtime I/O, clocks, randomness, or `unsafe` code.
- Declarative TOML paradigm tables and junction rules compiled into the embedded `WURDATP\0` table pack (`47` classes across nouns, adjectives, verbs, and pronouns, including `noun.irreg` with `full_override = true`).
- `crates.io` package metadata and packaging exclusion rules for release.
