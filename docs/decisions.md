# Morphology Engine Decisions

Earlier cross-engine and SF-369 decisions live in [wurda/docs/decisions.md](https://github.com/andskur/wurda/blob/main/docs/decisions.md).

## Conditional `wa-stem` and `nd-stem` noun classes remain omitted

- **Date**: 2026-12-17
- **Question**: Should `noun.wa.m`, `noun.wa.n`, and `noun.nd.m` be populated in `data/gem-pro/nouns.toml`?
- **Options**: (1) Populate them despite 0 extract class tags, or (2) Keep them omitted per `docs/spec.md` ("if present").
- **Choice**: Option (2), keep `noun.wa.m`, `noun.wa.n`, and `noun.nd.m` omitted.
- **Reason**: The 2026-10-01 Kaikki extract contains 0 `wa-stem` and 0 `nd-stem` class tags (`docs/class-census.md`). `*snaiwaz` and `*knewą` carry `a-stem` and follow `noun.a.m` / `noun.a.n`; `nd`-nouns such as `*fijandz` carry no `class` tag and match `noun.root` consonant-stem endings.
- **Spec section**: Classes (`docs/spec.md` lines 94, 103, 116)
- **PR**: `wurda-morphology#6` (`SF-370`)

## `noun.i-jo.f` strips `-ī` only

- **Date**: 2026-12-17
- **Question**: Should `noun.i-jo.f` keep `strip_any = ["ō", "ī"]` or strip `-ī` only?
- **Options**: (1) `strip_any = ["ō", "ī"]`, or (2) `strip = "ī"` with `lemma_ending = "ī"`.
- **Choice**: Option (2), `stem = { strip = "ī" }`.
- **Reason**: All 22 `ī/jō-stem` nouns in the 2026-10-01 extract end in `-ī` (0 end in `-ō`), matching `ProtoGermanicDictionary@6879580:ProtoGermanicDictionary/Services/Inflections/NounInflectionService.swift:62`. Light-stem `ī/jō` variants (such as `*mawī` / `*mawjǭ`) are deferred to `SF-374`/`SF-376` Sievers-law handling or per-lemma overrides.
- **Spec section**: Classes (`docs/spec.md` line 96)
- **PR**: `wurda-morphology#6` (`SF-370`)

## `noun.jo.f` retained as a spec row with 0 extract members

- **Date**: 2026-12-17
- **Question**: How should `noun.jo.f` be handled given that Wiktionary tags `*sibjō` and `*haljō` as `ō-stem`?
- **Options**: (1) Drop `noun.jo.f` from `nouns.toml`, or (2) Retain `noun.jo.f` as a spec row with `ō`-stem endings and note 0 extract members.
- **Choice**: Option (2), retain `noun.jo.f` with `ō`-stem endings and document that it has 0 extract members.
- **Reason**: `docs/spec.md` lists `noun.jo.f` explicitly, while Wiktionary's extract emits `ō-stem` for `*sibjō` and `*haljō` (0 `jō-stem` tags in `docs/class-census.md`). Spec cleanup is tracked in `SF-426`.
- **Spec section**: Classes (`docs/spec.md` line 96)
- **PR**: `wurda-morphology#6` (`SF-370`)

## `noun.a.m`, `noun.ja.m`, and `noun.ja.n` variants and `Ins Plur` `-amiz`

- **Date**: 2026-12-17
- **Question**: How should `a`/`ja`-stem endings differing between Wiktionary and `ProtoGermanicDictionary@6879580` be represented and cited?
- **Options**: (1) Keep only old-app endings, or (2) Include Wiktionary variants `-ōs` (`Nom`/`Voc Plur`) and `-is` (`Gen Sing`) and credit `wiktionary:gem-decl-noun` on `Ins Plur` `-amiz`.
- **Choice**: Option (2), include `-ōs` and `-is` as sourced variants and use `wiktionary:gem-decl-noun` default source on `-amiz`.
- **Reason**: Wiktionary's `gem-decl-noun` tables attest `dagōz`/`dagōs`, `dagas`/`dagis`, and `-amiz` (`dagamiz`, `swerdamiz`, `harjamiz`, `hirdijamiz`, `abnijamiz`, `kunjamiz`), resolving the spec's `"old app; to check"` note (tracked for removal in `SF-426`).
- **Spec section**: Paradigm tables (`docs/spec.md` lines 124-162)
- **PR**: `wurda-morphology#6` (`SF-370`)

## `noun.r` `Voc Sing` uses Wiktionary `-er` only

- **Date**: 2026-12-17
- **Question**: Should `noun.r` `Voc Sing` include old-app `-ēr` alongside Wiktionary `-er`?
- **Options**: (1) Keep both `-er` and `-ēr`, or (2) Keep `-er` only.
- **Choice**: Option (2), `-er` only.
- **Reason**: Wiktionary has only `-er` for `*fader`, `*swester`, `*brōþer`, and `*mōder`; `NounInflectionService.swift:355` copied the nominative `-ēr` into vocative singular. Wiktionary tables are the normative comparison target.
- **Spec section**: Comparison with Wiktionary (`docs/spec.md` lines 228-236)
- **PR**: `wurda-morphology#6` (`SF-370`)

## `i`-stem `Gen Plur` `-ijǫ̂` vs `-jǫ̂` accepted for light stems

- **Date**: 2026-12-17
- **Question**: How should light `i`-stems with `Gen Plur` `-jǫ̂` (`*winiz` -> `winjǫ̂`, `*mari` -> `marjǫ̂`) be handled when other light `i`-stems keep `-ijǫ̂` (`*hugiz` -> `hugijǫ̂`)?
- **Options**: (1) Add `-jǫ̂` as an unconditional table variant on all `i`-stems, or (2) Keep `-ijǫ̂` in `noun.i.m`/`f`/`n` and accept `winiz` and `mari` in `accepted.toml` pending `SF-374`/`SF-376`.
- **Choice**: Option (2), accept `winiz` and `mari` in `data/gem-pro/accepted.toml`.
- **Reason**: The `-jǫ̂` vs `-ijǫ̂` split is lexical rather than predictable from syllable weight alone (`*hugiz` has `hugijǫ̂`), so adding `-jǫ̂` globally would over-generate forms on every heavy and `hugiz`-type `i`-stem.
- **Spec section**: Comparison with Wiktionary (`docs/spec.md` lines 234-236)
- **PR**: `wurda-morphology#6` (`SF-370`)

## `noun.root` `Nom Sing` single ending and `s`-final roots

- **Date**: 2026-12-17
- **Question**: How should `noun.root` represent `Nom Sing` (`-s`, `-z`, and zero-ending `s`-final roots such as `*mūs`, `*lūs`, `*gans`) before `SF-373`?
- **Options**: (1) List both `-s` and `-z` in `Nom Sing`, or (2) Keep a single `Nom Sing` ending (`-s`) and record `-z` roots (`*burgz`) and `s`-final roots (`*mūs`, `*lūs`, `*gans`) in `accepted.toml` until `SF-373`.
- **Choice**: Option (2), single `Nom Sing` ending `-s` with `burgz`, `mūs`, `lūs`, and `gans` recorded in `data/gem-pro/accepted.toml`.
- **Reason**: Listing both `-s` and `-z` generates non-existent forms (`*rīkz`, `*burgs`) for every root noun, and the difference between `-s`, `-z`, and zero-ending `s`-final roots is not simple voicing (`*mūs` and `*gans` keep stem-final `s`). `SF-373` will handle stem-rule metadata and `s`-final root overrides cleanly.
- **Spec section**: Stems and principal parts (`docs/spec.md` lines 164-170)
- **PR**: `wurda-morphology#6` (`SF-370`)

## `ja`-stem junction rules anchored on `+`

- **Date**: 2026-12-17
- **Question**: How should `gem.sievers-ij` and `gem.vocalize-ji` apply only across the stem-ending boundary?
- **Options**: (1) Match unanchored `iji` and `ji` anywhere in a word, or (2) Anchor both rules on the `+` junction marker (`ij+i -> ī`, `@C` + `j+i -> i`).
- **Choice**: Option (2), anchor both rules on `+`.
- **Reason**: `noun.ja.m` and `noun.ja.n` strip `-az` / `-ą` keeping `j` per `docs/spec.md`; anchoring on `+` ensures `gem.sievers-ij` and `gem.vocalize-ji` fire only at the stem-ending junction when `SF-374` executes rules.
- **Spec section**: Junction rules (`docs/spec.md` lines 171-180)
- **PR**: `wurda-morphology#6` (`SF-370`)
