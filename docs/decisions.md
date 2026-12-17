# Morphology Engine Decisions

## 2026-12-17: Proto-Germanic Noun Tables (`SF-370`)

1. **Conditional `wa-stem` and `nd-stem` noun classes remain omitted**:
   Per `docs/spec.md` ("if present") and `docs/class-census.md`, the 2026-10-01 Kaikki extract contains 0 `wa-stem` and 0 `nd-stem` class tags. `wa`-stem words such as `*snaiwaz` and `*knewą` carry `a-stem` and match `noun.a.m` / `noun.a.n`; `nd`-nouns such as `*fijandz` carry no `class` tag and follow `noun.root` consonant-stem endings.

2. **`noun.i-jo.f` strips `-ī` only**:
   All 22 `ī/jō-stem` nouns in the 2026-10-01 extract end in `-ī` (0 end in `-ō`), matching `ProtoGermanicDictionary@6879580:ProtoGermanicDictionary/Services/Inflections/NounInflectionService.swift:62`. Light-stem `ī/jō` variants (such as `*mawī` / `*mawjǭ`) are left for `SF-374`/`SF-376` Sievers-law handling or per-lemma overrides.

3. **Variant endings between Wiktionary and `ProtoGermanicDictionary@6879580`**:
   - **`noun.a.m` / `noun.ja.m` `Nom Plur`, `Voc Plur`**: Primary `-ōz` (both sources), secondary `-ōs` (`wiktionary:gem-decl-noun`).
   - **`noun.a.m` / `noun.ja.m` / `noun.ja.n` `Gen Sing`**: Primary `-as` (both sources), secondary `-is` (`wiktionary:gem-decl-noun`).
   - **`noun.r` `Voc Sing`**: Primary `-er` (`wiktionary:gem-decl-noun`, attested in `*fadēr`, `*brōþēr`, `*mōdēr`, `*duhtēr`, `*swestēr`), secondary `-ēr` (`ProtoGermanicDictionary@6879580:.../NounInflectionService.swift:355`).
   - **`noun.root` `Nom Sing`**: Lists `-s` (`ProtoGermanicDictionary@6879580:.../NounInflectionService.swift:389`, voiceless stems such as `*rīks`, `*fōts`) and `-z` (`wiktionary:gem-decl-noun`, voiced stems such as `*burgz`, `*fijandz`). Conditioning `-s` vs `-z` on stem-final consonant voicing is deferred to `SF-374`/`SF-376`.

4. **`ja`-stem junction rules (`gem.sievers-ij`, `gem.vocalize-ji`)**:
   `noun.ja.m` and `noun.ja.n` strip `-az` / `-ą` keeping `j` per `docs/spec.md`, with `gem.sievers-ij` (`iji -> ī`) and `gem.vocalize-ji` (`@C + ji -> i`) handling light (`*harjaz` -> `hari`, `haris`; `*kunją` -> `kunis`) and heavy (`*hirdijaz` -> `hirdī`, `hirdīs`; `*abniją` -> `abnīs`) forms uniformly.
