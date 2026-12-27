# Changelog

All notable changes to `wurda-morphology` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.6.0] - Unreleased

### Added

- Old Frisian (`ofs`) inflection tables: 13 noun and 3 verb classes, checked against 149 Wiktionary tables.

## [0.5.0] - 2026-12-27

### Added

- Old English (`ang`) tables: 45 classes of nouns, adjectives, verbs and pronouns after the inflection templates of English Wiktionary.
- Verb slots for the inflected infinitive (`Case=Dat|VerbForm=Inf`) and for finite forms without a person (`Mood=Ind|Number=Plur`, `Mood=Sub|Number=Sing`, `Mood=Sub|Number=Plur`).

## [0.4.0] - 2026-12-26

### Added

- Gothic (`got`) noun, adjective and verb tables with rules for the end of verb stems.
- Slots for the first person singular of the present passive subjunctive, and 24 adjective slots without `Strength` for adjectives with one declension.

### Changed

- `languages()` stays sorted by code, so `got` stands before `non` and moves its position.

## [0.3.0] - 2026-12-25

### Added

- Old Norse (`non`) inflection tables for nouns, adjectives, verbs, and pronouns, including attached definite article (`Definite=Def|Ind`), mediopassive (`Voice=Mid`) `-sk` forms, i-umlaut, unrounding, `-j-`/`-v-` subclasses, `-ing`/`-an` nouns, and adjective rules.
- `runic_text` field on `Ending` and `Form` for supplying runic spelling input distinct from normalized display orthography.
- Table pack v1.2 compatibility with existing minor-0 and minor-1 packs.
- Old Norse comparison report and integration test suite.

## [0.2.0] - 2026-12-21

### Added

- Data-driven dithematic Proto-Germanic name compounding (`compound_name`), rule tables (`data/gem-pro/names.toml`), and authoring validation against `schemas/names.schema.json`.
- Support for minor-0 table packs alongside minor-1 packs with optional name rule tables.

## [0.1.0] - 2026-12-19

### Added

- Pure-Rust inflection generator and reverse morphological analyser for old Germanic languages, starting with Proto-Germanic (`gem-pro`), without runtime I/O, clocks, randomness, or `unsafe` code.
- Declarative TOML paradigm tables and junction rules compiled into the embedded `WURDATP\0` table pack (`47` classes across nouns, adjectives, verbs, and pronouns, including `noun.irreg` with `full_override = true`).
- `crates.io` package metadata and packaging exclusion rules for release.
