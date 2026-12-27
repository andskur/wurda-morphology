# Morphology Engine Decisions

Earlier cross-engine and table-format decisions live in [wurda/docs/decisions.md](https://github.com/andskur/wurda/blob/main/docs/decisions.md).

## Conditional `wa-stem` and `nd-stem` noun classes remain omitted

- **Date**: 2026-12-17
- **Question**: Should `noun.wa.m`, `noun.wa.n`, and `noun.nd.m` be populated in `data/gem-pro/nouns.toml`?
- **Options**: (1) Populate them despite 0 extract class tags, or (2) Keep them omitted per `docs/spec.md` ("if present").
- **Choice**: Option (2), keep `noun.wa.m`, `noun.wa.n`, and `noun.nd.m` omitted.
- **Reason**: The 2026-10-01 Kaikki extract contains 0 `wa-stem` and 0 `nd-stem` class tags (`docs/class-census.md`). `*snaiwaz` and `*knewą` carry `a-stem` and follow `noun.a.m` / `noun.a.n`; `nd`-nouns such as `*fijandz` carry no `class` tag and match `noun.root` consonant-stem endings.
- **Spec section**: Classes (`docs/spec.md` lines 94, 103, 116)
- **PR**: `wurda-morphology#6`

## `noun.i-jo.f` strips `-ī` only

- **Date**: 2026-12-17
- **Question**: Should `noun.i-jo.f` keep `strip_any = ["ō", "ī"]` or strip `-ī` only?
- **Options**: (1) `strip_any = ["ō", "ī"]`, or (2) `strip = "ī"` with `lemma_ending = "ī"`.
- **Choice**: Option (2), `stem = { strip = "ī" }`.
- **Reason**: All 22 `ī/jō-stem` nouns in the 2026-10-01 extract end in `-ī` (0 end in `-ō`), matching `ProtoGermanicDictionary@6879580:ProtoGermanicDictionary/Services/Inflections/NounInflectionService.swift:62`. Light-stem `ī/jō` variants (such as `*mawī` / `*mawjǭ`) are deferred to junction-rule or comparison Sievers-law handling or per-lemma overrides.
- **Spec section**: Classes (`docs/spec.md` line 96)
- **PR**: `wurda-morphology#6`

## `noun.jo.f` retained as a spec row with 0 extract members

- **Date**: 2026-12-17
- **Question**: How should `noun.jo.f` be handled given that Wiktionary tags `*sibjō` and `*haljō` as `ō-stem`?
- **Options**: (1) Drop `noun.jo.f` from `nouns.toml`, or (2) Retain `noun.jo.f` as a spec row with `ō`-stem endings and note 0 extract members.
- **Choice**: Option (2), retain `noun.jo.f` with `ō`-stem endings and document that it has 0 extract members.
- **Reason**: `docs/spec.md` lists `noun.jo.f` explicitly, while Wiktionary's extract emits `ō-stem` for `*sibjō` and `*haljō` (0 `jō-stem` tags in `docs/class-census.md`). Spec cleanup is tracked for spec alignment.
- **Spec section**: Classes (`docs/spec.md` line 96)
- **PR**: `wurda-morphology#6`

## `noun.a.m`, `noun.ja.m`, and `noun.ja.n` variants and `Ins Plur` `-amiz`

- **Date**: 2026-12-17
- **Question**: How should `a`/`ja`-stem endings differing between Wiktionary and `ProtoGermanicDictionary@6879580` be represented and cited?
- **Options**: (1) Keep only old-app endings, or (2) Include Wiktionary variants `-ōs` (`Nom`/`Voc Plur`) and `-is` (`Gen Sing`) and credit `wiktionary:gem-decl-noun` on `Ins Plur` `-amiz`.
- **Choice**: Option (2), include `-ōs` and `-is` as sourced variants and use `wiktionary:gem-decl-noun` default source on `-amiz`.
- **Reason**: Wiktionary's `gem-decl-noun` tables attest `dagōz`/`dagōs`, `dagas`/`dagis`, and `-amiz` (`dagamiz`, `swerdamiz`, `harjamiz`, `hirdijamiz`, `abnijamiz`, `kunjamiz`), resolving the spec's `"old app; to check"` note (tracked for removal in spec alignment).
- **Spec section**: Paradigm tables (`docs/spec.md` lines 124-162)
- **PR**: `wurda-morphology#6`

## `noun.r` `Voc Sing` uses Wiktionary `-er` only

- **Date**: 2026-12-17
- **Question**: Should `noun.r` `Voc Sing` include old-app `-ēr` alongside Wiktionary `-er`?
- **Options**: (1) Keep both `-er` and `-ēr`, or (2) Keep `-er` only.
- **Choice**: Option (2), `-er` only.
- **Reason**: Wiktionary has only `-er` for `*fader`, `*swester`, `*brōþer`, and `*mōder`; `NounInflectionService.swift:355` copied the nominative `-ēr` into vocative singular. Wiktionary tables are the normative comparison target.
- **Spec section**: Comparison with Wiktionary (`docs/spec.md` lines 228-236)
- **PR**: `wurda-morphology#6`

## `i`-stem `Gen Plur` `-ijǫ̂` vs `-jǫ̂` parked for review

- **Date**: 2026-12-17
- **Question**: How should light `i`-stems with `Gen Plur` `-jǫ̂` (`*winiz` -> `winjǫ̂`, `*mari` -> `marjǫ̂`) be handled when other light `i`-stems keep `-ijǫ̂` (`*hugiz` -> `hugijǫ̂`)?
- **Options**: (1) Add `-jǫ̂` as an unconditional table variant on all `i`-stems, or (2) Keep `-ijǫ̂` in `noun.i.m`/`f`/`n` and park `winiz` and `mari` in `docs/class-census.md` and open spec items for human sign-off / junction-rule or comparison.
- **Choice**: Option (2), keep `-ijǫ̂` in `noun.i.*` and park `winiz` / `mari` for spec alignment without agent-signed `accepted.toml` entries.
- **Reason**: The `-jǫ̂` vs `-ijǫ̂` split is lexical rather than predictable from syllable weight alone (`*hugiz` has `hugijǫ̂`), and `accepted.toml` entries require a real human reviewer (pending spec review).
- **Spec section**: Comparison with Wiktionary (`docs/spec.md` lines 234-236)
- **PR**: `wurda-morphology#6`

## `noun.root` (`-z`) and `noun.root.s` (`-s`) split, with `s`-final roots deferred to curated overrides

- **Date**: 2026-12-17
- **Question**: How should root nouns ending in `-z` (`*burgz`, `*fijandz`), `-s` (`*rīks`, `*fōts`), and `s`-final roots (`*mūs`, `*lūs`, `*gans`) be modeled without inventing non-existent nominatives or cutting root-final `s`?
- **Options**: (1) Single `noun.root` class emitting `-s` (or `-s`/`-z`) for all lemmas, or (2) Split into `noun.root` (strips `z`, `Nom Sing` = `z`) and `noun.root.s` (strips `s`, `Nom Sing` = `s`), and defer `s`-final roots (`*mūs`, `*lūs`, `*gans`) to curated `stems.set` overrides in curated data.
- **Choice**: Option (2), split `noun.root` (`-z`) and `noun.root.s` (`-s`), and list `mūs`, `lūs`, `gans` for curated stem overrides (pending spec review in `docs/class-census.md`).
- **Reason**: The `-s` vs `-z` difference is not uniform voicing and `mūs`/`lūs`/`gans` retain stem-final `s` across all oblique cases (`mūsiz`, `mūsų`, vocative `mūs`). Splitting `-z` and `-s` ensures every regular root noun's nominative equals its lemma without changing the table pack format; `wurda-lexicon-builder` will map `-s` root nouns to `noun.root.s` during pack building.
- **Spec section**: Classes and Stems (`docs/spec.md` lines 105, 164-170)
- **PR**: `wurda-morphology#6`

## `ja`-stem junction rules anchored on `+`

- **Date**: 2026-12-17
- **Question**: How should `gem.sievers-ij` and `gem.vocalize-ji` apply only across the stem-ending boundary?
- **Options**: (1) Match unanchored `iji` and `ji` anywhere in a word, or (2) Anchor both rules on the `+` junction marker (`ij+i -> ī`, `@C` + `j+i -> i`).
- **Choice**: Option (2), anchor both rules on `+`.
- **Reason**: `noun.ja.m` and `noun.ja.n` strip `-az` / `-ą` keeping `j` per `docs/spec.md`; anchoring on `+` ensures `gem.sievers-ij` and `gem.vocalize-ji` fire only at the stem-ending junction when the generator executes rules.
- **Spec section**: Junction rules (`docs/spec.md` lines 171-180)
- **PR**: `wurda-morphology#6`

## `ADJ` slot order finalized for positive strong/weak and comparison

- **Date**: 2026-12-17
- **Question**: What canonical slot set and display order should `slot_order.ADJ` use in `data/tags.toml`?
- **Options**: (1) Add `Degree=Pos` to all 60 positive slots and expand full 30-slot paradigms for `Cmp`/`Sup`, or (2) Use the 60 `Case|Gender|Number|Strength` slots (30 `Strong`, 30 `Weak`, matching Wiktionary `gem-decl-adj` 1:1) followed by `Degree=Cmp` and `Degree=Sup`.
- **Choice**: Option (2), 60 positive `Case|Gender|Number|Strength` slots plus `Degree=Cmp` and `Degree=Sup`.
- **Reason**: Wiktionary declension tables (`gem-decl-adj` and `gem-decl-adj-a`) tag the 60 positive forms without a `positive` tag and do not emit degree rows; comparative (`izô`) and superlative (`istaz`) citation slots come from `{{gem-adj}}` headword arguments (e.g. `{{gem-adj|*langizô|*langistaz}}`), while full comparative/superlative paradigms have standalone weak (`adj.in`/`adj.n`) or `a`-stem entries. Many adjectives use a bare `{{gem-adj}}` (`midjaz`, `wilþijaz`, `garwaz`, `alþizô`, `flaizô`, `ufumô`) or superlative-only `{{gem-adj||*aftumistaz}}`; how Wiktionary comparison handles lemmas lacking comparative/superlative headwords during comparison (skip comparing unattested degree slots vs track separately) is pending spec review. Weak-only classes (`adj.n`, `adj.in`) populate the 30 `Strength=Weak` slots cleanly.
- **Spec section**: Tag set (`docs/spec.md` lines 67-84), Timeline and Comparison with Wiktionary
- **PR**: `wurda-morphology#7`

## `adj.ja` strips `-az` keeping `j` and reuses `ja`-stem junction rules

- **Date**: 2026-12-17
- **Question**: Should `adj.ja` strip `-jaz` (dropping `j`) or strip `-az` (keeping `j`)?
- **Options**: (1) Strip `-jaz`, or (2) Strip `-az` (keeping `j`) with `rules = ["gem.sievers-ij", "gem.vocalize-ji"]`.
- **Choice**: Option (2), `stem = { strip = "az" }`.
- **Reason**: Heavy `ja`-stem adjectives (`*wilþijaz`) and light `ja`-stem adjectives (`*midjaz`, `*niwjaz`) both end in `-az` and share the exact `ij+i -> ī` and `@C + j+i -> i` alternations (`midis`/`midiniz`, `wilþīs`/`wilþīniz`, `niwizô`/`niwistaz`) with `noun.ja.m`. Updating `docs/spec.md` Classes from `strip -az or -jaz` to `strip -az` (together with `gem-decl-adj` and `gem-decl-adj-anin`) is tracked for spec alignment.
- **Spec section**: Classes (`docs/spec.md` line 106; updated for spec alignment)
- **PR**: `wurda-morphology#7`

## `adj.wa` retained as a spec row sharing `adj.a` endings

- **Date**: 2026-12-17
- **Question**: How should `adj.wa` be represented given that Wiktionary tags `*garwaz` as `a-stem`?
- **Options**: (1) Drop `adj.wa`, or (2) Retain `adj.wa` in `data/gem-pro/adjectives.toml` with `adj.a` endings and park the keep-or-drop decision for spec alignment.
- **Choice**: Option (2), retain `adj.wa` as a copy of `adj.a` and park keep-or-drop for spec alignment.
- **Reason**: `docs/spec.md` lists `adj.wa` explicitly without "if present", while Wiktionary has 0 `wa-stem` tags and puts `*garwaz` under `a-stem`.
- **Spec section**: Classes (`docs/spec.md` line 106; keep-or-drop pending spec review)
- **PR**: `wurda-morphology#7`

## Adjective variant endings, `adj.in` NFC, and curated overrides

- **Date**: 2026-12-17
- **Question**: How should Wiktionary `-at`/`-atō`/`-jatō`/`-is`/`-īs` variants, `adj.in` feminine `į̄`, and irregular comparative/`u`-stem forms be modeled?
- **Options**: (1) Omit Wiktionary variants or put unreviewed `accepted.toml` entries, or (2) Apply one uniform `-at`/`-atō` rule across `adj.a`/`adj.wa`/`adj.ja` per unified `{{gem-decl-adj}}`, include `-jatō`/`-is`/`-īs`, normalize `į̄` to NFC `į̄`, use `-izô`/`-istaz` from `{{gem-adj}}` as default `Degree=Cmp`/`Sup`, and park template/lexical exceptions for spec alignment / `curated`.
- **Choice**: Option (2).
- **Reason**: The unified `{{gem-decl-adj}}` template emits `-ą, -at, -atō` for both `a-stem` and `ja-stem` entries in the 2026-10-01 extract (while older `{{gem-decl-adj-a}}` omits `-at`, pending spec review); `{{gem-adj}}` provides regular `-izô`/`-istaz`, while lexical `-ōzô`/`-ōstaz` adjectives (12 extract entries), suppletives (`gōdaz`, `mikilaz`, etc.), and labiovelar `u`-stems (`anguz`, `ganhuz`, `hnaskuz`, `þekuz`) require per-lemma curated overrides.
- **Spec section**: Paradigm tables and Overrides (`docs/spec.md` lines 118-192)
- **PR**: `wurda-morphology#7`

## `Morphology::rule_classes()` exposed alongside table accessors

- **Date**: 2026-12-17
- **Question**: Should `Morphology::rule_classes()` be public on `Morphology` before the generator stage?
- **Options**: (1) Keep `rule_classes` private on `LanguageTable` until the generator stage, or (2) Expose `Morphology::rule_classes(&self, language: &str)` alongside `class()`, `rules()`, and `accepted()`.
- **Choice**: Option (2), expose `rule_classes()`, and track updating the `Rust API` section of `docs/spec.md` (`class()`, `rules()`, `accepted()`, `rule_classes()`) for spec alignment.
- **Reason**: Allows callers and table verification tests to inspect declared rule letter classes (`@C`) directly from the loaded pack without hardcoding duplicate sets.
- **Spec section**: Rust API (`docs/spec.md`; spec update tracked for spec alignment)
- **PR**: `wurda-morphology#7`

## `VERB` slot order trimmed to 51 slots and Kaikki verb tags audited

- **Date**: 2026-12-17
- **Question**: Should `slot_order.VERB` retain `Mood=Imp|Number=Plur|Person=1` and `Mood=Sub|Number=Sing|Person=1|...|Voice=Pass`, and what finite tags exist in the Kaikki extract?
- **Options**: (1) Keep 53 slots with one defective and one `'?'` row, or (2) Remove those two rows to leave the 51 attested Proto-Germanic verb slots (parking `'?'` policy for spec alignment).
- **Choice**: Option (2), 51 canonical `VERB` slots in `data/tags.toml`.
- **Reason**: Across all 1,835 verbs in the 2026-10-01 extract (and `VerbInflectionService.swift`), `1p` Imperative Active is defective (em dash on Wiktionary) and `1s` Present Subjunctive Passive is unknown (`'?'` on live Wiktionary `beraną`, `rīdaną`, `aināną`, `fijāną`, `þulāną`, rendered as `'-'` in Kaikki). Whether `'?'` slots stay omitted or use old-app forms is pending spec review. Extract audit also showed `0` finite verb rows carry `'present'`, `'past'`, or `'finite'` (present vs past active finite rows carry identical mood/person/number/voice tags distinguished only by row order, while participle rows carry `'present'` or `'past'` and past participles carry `'subjunctive'`). Because the spec's `Tense` rule (*"a finite verb form with no tense tag is present"*) does not hold for Kaikki past finite rows, updating `Tense` and comparison mapping is queued for spec alignment and comparison.
- **Spec section**: Tag set (`docs/spec.md` lines 67-84; tracked for spec alignment)
- **PR**: `wurda-morphology#8`

## Principal parts mapping for strong (`st`, `st-j`) and preterite-present (`pp`) verbs

- **Date**: 2026-12-17
- **Question**: How do `principal_parts = 4` (`verb.st.*`, `verb.st-j.*`) and `principal_parts = 3` (`verb.pp`) map stems to `[class.slots]`?
- **Options**: (1) Add per-slot stem indices to the table pack schema, or (2) Keep `[class.slots]` uniform and derive principal-part selection deterministically from `(StemRule::PrincipalParts, Slot)`.
- **Choice**: Option (2), deterministic slot-to-stem mapping without changing the table pack format.
- **Reason**: For `principal_parts = 4`: `stems[0]` supplies `Inf`, `Tense=Pres` (Ind/Sub/Imp, Act/Pass), and `Pres Part` (`st-j` `stems[0]` = `arg 1 + the template's j= value`, i.e. `'j'` on light stems such as `bidjaną` and `'ij'` on heavy stems such as `wahsijaną` and `wōpijaną`, noting that `docs/spec.md`'s `Stems` section saying the builder copies stems straight from template arguments does not hold as written for `st-j`, pending spec review); `stems[1]` supplies `Past Ind Sing` (`1s/2s/3s`); `stems[2]` supplies `Past Ind Dual/Plur` and `Past Sub`; `stems[3]` supplies `Past Part`. For `principal_parts = 3` (`verb.pp`): `stems[0]` supplies `Inf`, `Pres Ind Dual/Plur`, `Pres Sub`, and `Pres Part`; `stems[1]` supplies `Pres Ind Sing` (`1s/2s/3s`); `stems[2]` supplies all `Tense=Past` finite slots and `Past Part`.
- **Spec section**: Stems and principal parts (`docs/spec.md` lines 164-170; `st-j` stem note tracked for spec alignment)
- **PR**: `wurda-morphology#8`

## Weak verb stem choices (`verb.wk.1`, `verb.wk.3`, `verb.wk.4`)

- **Date**: 2026-12-17
- **Question**: How should `verb.wk.1` heavy/light stems, `verb.wk.3` `-āną`/unknown `'?'` slots, and `verb.wk.4` `-naną` be modeled?
- **Options**: (1) Force literal spec strings (`-ēną`, `-ną`) that reject extract lemmas, or (2) Intentionally align `verbs.toml` with attested Wiktionary paradigms (`-āną`, `-naną`) and queue spec updates for spec alignment.
- **Choice**: Option (2): `verb.wk.1` keeps `strip = "janą"` with 3 `i+i` junction rules (`gem.wk1-long-i-cons`, `gem.wk1-long-i-end`, `gem.wk1-short-i-past`); `verb.wk.3` strips `"āną"` (78/78 extract lemmas, intentional departure from spec `-ēną`) and omits Wiktionary `'?'` (unknown) Present Subjunctive and `1s` Pass Ind slots (`VerbInflectionService.swift:416-508` alternative pending spec review); `verb.wk.4` strips `"naną"` (22 single-template entries: 1 suffix `-naną` + 21 verbs, plus dual-template `turnaną` = 23 total; intentional departure from spec `-ną`), uses short `-a-` dual/plural, and omits defective Passive and Past Participle (`ParticipleInflectionService.swift:239`).
- **Spec section**: Classes (`docs/spec.md` line 111; `-āną`/`-naną` and `'?'` slots queued for spec alignment)
- **PR**: `wurda-morphology#8`

## `verb.wk.3-j` included while `gem-conj-wk1-j` and `gem-conj-wk-nosuff` stay out as overrides

- **Date**: 2026-12-17
- **Question**: Why add `verb.wk.3-j` to `data/gem-pro/verbs.toml` when `docs/spec.md` lists only `verb.wk.1` to `verb.wk.4` and `gem-conj-wk1-j` / `gem-conj-wk-nosuff` remain omitted?
- **Options**: (1) Omit all three extra weak templates until spec update, or (2) Include `verb.wk.3-j` as a regular class and keep `gem-conj-wk1-j` and `gem-conj-wk-nosuff` as curated overrides, queueing `verb.wk.3-j` for spec alignment.
- **Choice**: Option (2), include `verb.wk.3-j` and park `gem-conj-wk1-j` and `gem-conj-wk-nosuff` as curated overrides.
- **Reason**: Per `docs/spec.md` line 116 (*"The exact list of class labels and template names comes from counting them in the pinned extract"*), `gem-conj-wk3-j` (`7` entries: `furaisagjaną`, `gahabjaną`, `habjaną`, `hugjaną`, `libjaną`, `sagjaną`, `þagjaną`) is a completely uniform 40-slot single-stem class (`lemma_ending = "janą"`, `stem = { strip = "janą" }`, passive defective) requiring zero per-lemma overrides. By contrast, `gem-conj-wk1-j` (`28` entries) has lexically irregular dental-syncopated past stems (`sōhtǭ`, `buhtǭ`, `alastǭ`) alongside regular `verb.wk.1` present/participles, and `gem-conj-wk-nosuff` (`3` entries: `bringaną`/`branht`, `brūkaną`/`brūht`, `būaną`/`būd`) has 3 irregular mixed verbs that cannot be derived from a single stripped stem without per-lemma curated overrides (or multi-stem classes if spec alignment adds them). Spec alignment tracks adding `verb.wk.3-j` to the spec `Classes` table.
- **Spec section**: Classes (`docs/spec.md` lines 111, 116; tracked for spec alignment)
- **PR**: `wurda-morphology#8`

## Verb junction rules (`gem.raise-e-verb`, `gem.raise-eu`, `gem.wk1-*`, `gem.past2s-*`)

- **Date**: 2026-12-17
- **Question**: How should `st.3..5` `e -> i` raising, `st.2` `eu -> iu` raising, heavy `wk1` `i+i` alternations, and strong/pp `2s` `-t` spirantization be handled?
- **Options**: (1) Reuse `gem.raise-e` (`mode = "variant"`) on verbs and hardcode per-lemma past `2s` forms, or (2) Add `gem.raise-e-verb` (`mode = "replace"`), `gem.raise-eu` (`mode = "replace"`), `gem.wk1-*`, and 12 `gem.past2s-*` rules before `#` in `data/gem-pro/rules.toml`.
- **Choice**: Option (2), declared replace-mode verb junction rules in `rules.toml`.
- **Reason**: Wiktionary strong verbs show only raised `birizi`/`biridi`/`birid` and `biudizi`/`biudidi`/`biudid` without unraised variants, so `verb.st.3..5` require `mode = "replace"` (`gem.raise-e-verb`) rather than `gem.raise-e` (`mode = "variant"`, previously kept for `noun.a.n`; later `gem.raise-e` was also changed to `mode = "replace"`). Together with `gem.wk1-*` (630/631 `gem-conj-wk1` forms) and the 12 `gem.past2s-*` rules (552/553 `gem-conj-st`/`st-j`/`pp` `2s` forms), only `bregdaną` (`brahst`), 6 Verner `past_indc_stem` verbs, and `sniumijaną` remain as curated overrides.
- **Spec section**: Junction rules (`docs/spec.md` lines 171-180)
- **PR**: `wurda-morphology#8`

## Enable `data/gem-pro/pronouns.toml` with `pron.full`

- **Date**: 2026-12-17
- **Question**: How should Proto-Germanic pronouns be represented in the paradigm table pack when pronouns are irregular and `docs/spec.md` line 120 omits `pronouns.toml` from the data directory listing?
- **Options**: (a) Keep `pronouns.toml` omitted and inject `pron.full` in code; (b) Include `data/gem-pro/pronouns.toml` with `pron.full` (`pos = "PRON"`, `stem = { full_override = true }`) and register `"pronouns.toml"` in `TABLE_FILES`.
- **Choice**: Option (b): include `data/gem-pro/pronouns.toml` defining `pron.full` with `stem = { full_override = true }`, and add `"pronouns.toml"` to `TABLE_FILES` (`src/authoring/data_dir.rs`).
- **Reason**: `docs/spec.md` (`Paradigm tables`, `Classes`, `Overrides`, `Repository layout`) already defines `pron.full`, `full_override = true`, and `Override::Full`, while line 120 had omitted `pronouns.toml` when pronouns were deferred to pronoun integration. Declaring `pron.full` in `pronouns.toml` gives `Morphology::builtin()` and `class("gem-pro", "pron.full")` a real table entry and keeps all POS classes uniform in `data/gem-pro/` (spec alignment updates `docs/spec.md` line 120).
- **Spec section**: Paradigm tables and Classes (`docs/spec.md` lines 120, 145-167, 240-264)
- **PR**: `wurda-morphology#9`

## Finalize `slot_order.PRON` (50 slots, no `Voc`, no `Case=Poss`)

- **Date**: 2026-12-17
- **Question**: What canonical slot list should `slot_order.PRON` define, and how should Swift's `.possessive` case, transnumeral reflexive `*se-`, and missing personal `Gen`/merged `Dat`/`Ins` behave?
- **Options**: (a) Expand `Feature::Case` with `Poss` and drop `Gen` slots; (b) Keep the spec `Case` values (`Nom, Voc, Acc, Gen, Dat, Ins`), omit `Voc`, keep a uniform 5-case grid across `Case|Number` (`15`), transnumeral `Case` (`5`), and `Case|Gender|Number` (`30`), and move possessives to `adj.a`.
- **Choice**: Option (b): 50 canonical `slot_order.PRON` slots (`15` `Case|Number`, `5` numberless `Case`, `30` `Case|Gender|Number`), with `Voc` omitted and possessives modeled under `adj.a`.
- **Reason**: Neither `ProtoGermanicDictionary` (`PronounInflectionData.swift`, `IrregularDeterminers.swift`) nor Wiktionary pronoun/determiner tables have a Vocative case for pronouns. Wiktionary `{{gem-pro-personal pronouns}}` lists only nominative, accusative, dative/instrumental, and possessive columns (no genitive, and dative/instrumental are merged), so keeping the uniform `Case` grid leaves personal and reflexive `Case=Gen` slots defective in Wurda without a Wiktionary `"-"` behind them and copies `Dat` into `Ins` (comparison accounts for these uniform-grid defective `Gen` slots). `*se-` carries no `Number` tag on Wiktionary, whereas Swift repeats `se/sek/siz/siz` across `Sing`/`Dual`/`Plur`. On Wiktionary, the 7 possessives in Swift `.possessive` (`mīnaz`, `þīnaz`, `sīnaz`, `unkeraz`, `inkweraz`, `unseraz`, `izweraz`) expand as `"a-stem, strong only"`, so moving them to `adj.a` requires marking all 30 weak slots defective (or using a strong-only flag) in curated data (spec alignment pending).
- **Spec section**: Tag set and Paradigm tables (`docs/spec.md` lines 78-100, 155-167)
- **PR**: `wurda-morphology#9`

## Reconcile `ProtoGermanicDictionary` vs Wiktionary Pronoun Diffs for curated overrides and spec alignment

- **Date**: 2026-12-17
- **Question**: How should discrepancies between `ProtoGermanicDictionary` (`PronounInflectionData.swift`, `IrregularDeterminers.swift`) and Wiktionary `gem-pro-2026-10-01.jsonl` be handled before populating curated `overrides.set` (`kind = "full"`) YAML entries in `wurda-lexicon-data`?
- **Options**: (a) Add agent-authored entries to `data/gem-pro/accepted.toml`; (b) Leave `accepted.toml` empty, follow Wiktionary in documented Swift copy-paste bug cases, keep old-app-only `*sahw` isolated as unverified, and track linguistic/scope decisions for spec alignment ahead of curated override population.
- **Choice**: Option (b): keep `data/gem-pro/accepted.toml` empty, document every Swift vs Wiktionary difference in `docs/class-census.md`, and hand off `overrides.set` (`kind = "full"`) population to curated data once open linguistic items are confirmed.
- **Reason**: Two Swift copy-paste typos (`saī` Acc Masc Plur `"þanzuh"` and Acc Fem Plur `"þôzī"` vs Wiktionary `þanzī` and `þōzī`; `hwazuh` Acc Fem Sing `"hwōhw"` vs Wiktionary `hwǭhw`), `hwaz`/`hwazuh` `hwī` Ins variant, `sa` `þatō` variant, `hiz` uncertain `hijō?`, unstressed personal variants (`ik`, `mik`, `þik`, `sik`, `wit`, `wiz`, `jit`, `jīz`), `*se-` having no nominative (Wiktionary shows the stem `(*se-)` in parentheses, kept defective vs Swift `"se"`), old-app-only `sahw` (absent from Wiktionary and the extract), `selbaz` (Swift 30 strong slots vs Wiktionary `{{gem-decl-adj-a|selb}}` 60 strong+weak slots), strong-only possessives under `adj.a` (requiring weak slots marked defective), and regular enclitics `hwarjazuh`/`hwaþerazuh` all require curated `overrides.set` (`kind = "full"` or `defective`) entries in `wurda-lexicon-data` and human review (pronoun table integration leaves `accepted.toml` empty).
- **Spec section**: Overrides and accepted differences (`docs/spec.md` lines 240-264)
- **PR**: `wurda-morphology#9`

## `gem.raise-e` set to `mode = "replace"` for nouns

- **Date**: 2026-12-17
- **Question**: When `Morphology::generate()` executes `data/gem-pro/rules.toml` directly on the noun reference words, `gem.raise-e` (`mode = "variant"`) emits unraised `"swerdis"`, `"weriwiz"`, `"speriwǫ̂"`, and `"hertiniz"` alongside raised forms. Should nouns keep `mode = "variant"` or switch `gem.raise-e` to `mode = "replace"`?
- **Options**: (1) Keep `gem.raise-e` as `mode = "variant"` and accept unattested `"swerdis"`/`"weriwiz"` forms, or (2) Set `gem.raise-e` to `mode = "replace"` in `data/gem-pro/rules.toml` (while keeping `RuleMode::Variant` supported in the engine).
- **Choice**: Option (2), set `gem.raise-e` to `mode = "replace"` in `data/gem-pro/rules.toml`.
- **Reason**: `data/gem-pro/nouns.toml` already lists both `"as"` and `"is"` endings in `Case=Gen|Number=Sing`, so `"as"` produces `"swerdas"` directly and `"is"` must produce only `"swirdis"`. In the 2026-10-01 Wiktionary extract, 0 of 105 monosyllabic-stem `e` a-stem nouns (nor `*weruz`, `*speru`, `*hertô`) emit both raised and unraised variants. The temporary noun-table test stand-in (`noun_tables_tests.rs`) previously masked this by applying `gem.raise-e` as a replacement. Spec alignment tracks updating `docs/spec.md` line 179 accordingly.
- **Spec section**: Junction rules (`docs/spec.md` line 179; tracked for spec alignment)
- **PR**: `wurda-morphology#10`

## Generator validation, rule matching, and override precedence

- **Date**: 2026-12-17
- **Question**: How should `Morphology::generate()` handle `req.gender`, override ordering with `Override::Full`, missing `Override::Full` on `full_override` classes, unexpected `stems`, empty derived stems, NFC limit counting, and multiple rule matches?
- **Options**: (1) Ignore `req.gender`/unexpected `stems`, apply `Full` only at index 0, and return 0 rows without `Full`, or (2) Validate `req.gender` via `gender_mismatch` and define explicit deterministic checks reusing existing spec `MorphError` codes (`lemma_class_mismatch`, `missing_stems`, `bad_override`, `input_too_long`).
- **Choice**: Option (2): validate `language` and `class` before override checks; validate `req.gender` against `class.gender` when both are `Some` (`gender_mismatch` on conflict; `None` allowed); reject empty derived stems (`lemma_class_mismatch`); require `Override::Full` on `full_override` classes (`missing_stems` when absent); reject `stems` on non-principal-parts classes, empty `Override::Forms`, duplicate `Override::Full` (`slot = "<full>"`), and empty/whitespace override texts (`bad_override`); enforce `48`-char limits after NFC normalization; apply `Override::Full` first (at most one) followed by `Forms`, `Add`, and `Defective` in list order; and scan junction rule matches left-to-right across all non-overlapping matches without re-matching replacement text (with combining-mark boundary checks on match ends and context atoms, matching Alphabet's rule model).
- **Reason**: Matches `docs/spec.md` Errors, Limits, Junction rules, and Testing ("generates without error, or is listed in the report with a reason") while pre-compiling rule contexts and class rule indices on table pack load so strong verb generation runs well below the 100 us budget. Spec alignment tracks adding `gender_mismatch` and these `When`/`Data` cases to the `Errors` table in `docs/spec.md`.
- **Spec section**: Generator, Junction rules, Overrides, Errors, Limits (`docs/spec.md` lines 164-203, 251-320)
- **PR**: `wurda-morphology#10`

## Morphological analyser candidate reconstruction and ranking

- **Date**: 2026-12-17
- **Question**: How should `Morphology::analyse()` handle `req.max == 0`, cross-junction rule suffixes (`ij+i -> ī`, `j+i -> i`, `i+i -> ī/i`, `X+t`), `PrincipalParts` verb classes without guessing ablaut, `MAX_UNDO_DEPTH`/`MAX_CANDIDATE_STEMS_PER_ENTRY`, and ranking tie-breaks within the 20-candidate cap?
- **Options**: (1) Only match literal table endings (`ending.text`) with raw `max` (`0` = 0 results), guess strong verb ablaut, and sort purely by `(ending_chars, undone_rules, class_idx)` without `has_lemma_ending` or stem-glide tie-breaks, or (2) Index both literal endings and dynamically derived cross-junction surface suffixes in the load-time reversed-suffix trie, forward-verify every candidate through precomputed non-junction/class rules, restrict `PrincipalParts` lemma reconstruction to present-stem slots via the `VerbForm=Inf` ending, enforce a `4 * 48` raw pre-NFC bound, treat `req.max == 0` as `DEFAULT_MAX_ANALYSES` (`10`, capped at `MAX_ANALYSES` = `20`), bound rule-undo expansion (`MAX_UNDO_DEPTH = 2`, `MAX_CANDIDATE_STEMS_PER_ENTRY = 16`), and sort strictly by `(score DESC [ending_chars DESC, undone_rules ASC], has_lemma_ending DESC, glide_score DESC, class_idx ASC, slot_idx ASC, lemma ASC, undone_rules ASC)` (with soft `stem_glide_score`, no hard glide filter, and no cross-score bonus).
- **Choice**: Option (2).
- **Reason**: Dynamically indexing cross-junction surface suffixes allows forms like `hirdīs`, `hirdī`, `haris`, `abnīsi`, and `abnī` to recover `hirdijaz`, `harjaz`, and `abnijaną` accurately; forward verification ensures every returned `(lemma, class, slot, undone_rules)` really produces the input surface form; restricting `PrincipalParts` reconstruction to present-stem slots honors `docs/spec.md` line 12 (no ablaut guessing; excluding past-stem slots from standalone `analyse` is pending spec review vs the `Testing` property); `req.max == 0` uses `DEFAULT_MAX_ANALYSES` (`10`) per `Limits`; `MAX_UNDO_DEPTH = 2` and `MAX_CANDIDATE_STEMS_PER_ENTRY = 16` bound adversarial rule-undo expansion; and sorting strictly by `(score DESC, has_lemma_ending DESC, glide_score DESC, class_idx ASC, slot_idx ASC, lemma ASC, undone_rules ASC)` without a hard glide filter preserves `ginn(ij)az`, places `swerdaz`/`swerdą` at `#1`/`#2` for `swerdamaz` and `swerdą` at `#16` (`2_800` behind 0-rule `2_900` matches) for `swirdis`, keeps multi-char syncretic slots such as `abagebanatō` (`-atō`, `3_900`), and achieves `1,140` `(lemma, class, slot)` misses (`899` `(lemma, class)` misses) at `cap = 20` vs `0` misses when unbounded across `4,977` templated regular entries mapped by the analyser extract audit (`161,603` present-stem forms, out of `5,764` total lines in `gem-pro-2026-10-01.jsonl`; extracts containing `fraetaną` [`verb.st.5`] produce `64` unbounded misses because its generated present stem is `fraitaną` rather than the lemma's stem, an `a` vs `ae` extract spelling artefact tracked for spec alignment). Because short-ending syncretism buckets (`-ō` 39 slots, `-ai` 29 slots, `-ī` 24 slots, `-andai` 21 slots) exceed `20` entries, the `Testing` slot property vs `cap = 20` conflict and ranking tie-breaks are logged for spec alignment.
- **Spec section**: Analyser, Rust API, Limits, Security, Testing (`docs/spec.md` lines 204-216, 252, 277-278, 313-320, 404, 414; tracked for spec alignment)
- **PR**: `wurda-morphology#11`

## Wiktionary comparison oracle, systematic rule fixes, shared lexicon conventions, and public API

- **Date**: 2026-12-17
- **Question**: How should `Morphology::compare` and `authoring::report::compare_extract_jsonl` align with `wurda-lexicon`, which public API items are added beyond the spec's `compare` line, which systematic raising rules belong in the tables, and how are remaining differences tracked?
- **Options**: (1) Keep line-order `entry_id` assignment, `"-"` as `WiktionaryDefective` in JSONL import, lemma-stem hyphen expansion, and a catch-all bucket labeling all differences curated data, or (2) Align JSONL comparison conventions with `wurda-lexicon#10` (`assign_lexicon_ids` ordering unique `(page, pos, etymology_number, lemma)` including affixes to match `wurda-lexicon-builder`'s `ids.rs`, `is_accepted_diff` matching exact `<lang>/<slug>-<n>` IDs, dropping `""`/`-`/U+2014/U+2013/`?` placeholders during extract import while preserving `ReferenceForm` empty-list `WiktionaryDefective` in `Morphology::compare`, sibling-full-form hyphen suffix expansion, `gem-proper noun`/`head g`/`m-p`/`f-p`/`n-p`/category-object gender extraction, and the `table-tags`-resetting verb tense block state machine), revert `adj.u` (`gem.raise-e`) and `verb.st.2` (`gem.raise-e-verb`) because they regressed `þekuz` and `ubergeutaną`, commit `docs/comparison-report.md` verbatim from `ComparisonReport::to_markdown()` with an honest `Unexplained` bucket, and keep `data/gem-pro/accepted.toml` empty (`accepted = []`) until maintainer sign-off.
- **Choice**: Option (2).
- **Reason**: Aligning ID assignment, placeholders, gender extraction, sibling suffix expansion, and verb tense state-machine parsing guarantees `wurda-morphology` and `wurda-lexicon-builder` produce identical IDs and reference paradigms across the full `5,764`-line `gem-pro-2026-10-01.jsonl` extract (`5,007` compared [`4,121` clean, `886` with diffs] + `6` generation errors + `751` skipped `= 5,764`; `0` `suffix_only_wiktionary_cells`, `0` `uncompared_verb_slots`, and `24` `adverb` tags counted in `unmapped_wiktionary_tags`; `fraetaną` is included in `5,007` and `15` nouns previously skipped are recovered via `gem-proper noun`/`head g`). Keeping `data/gem-pro/accepted.toml` empty avoids agent-signed human acceptance records while reporting all `4,578` unexplained slot differences honestly (`2,894` in enumerated open-policy buckets: `1,400` bare `gem-adj`, `878` legacy `-at`, `614` Sievers `-j-`/`-ij-`, `2` `adj.in` superlative; plus `1,684` in `Unexplained` awaiting per-lemma curated overrides or rule updates). Reverting `gem.raise-e` on `adj.u` (`þekuz`) and `gem.raise-e-verb` on `verb.st.2` (`ubergeutaną`) ensures every rule change moves strictly toward Wiktionary (`kwerruz`/`merkuz` and `blewwaną`..`þrewwaną` await prefix-aware or per-entry handling), while keeping `gem.raise-eu` (nouns), `gem.raise-e` + `gem.raise-eu` (`noun.o.f`, `adj.n`, `adj.in`) brings `adj.n` (3/3), `noun.r` (7/7), `noun.in.f` (53/53), `noun.u.f` (7/7), `verb.pp` (15/15), `verb.st-j` (26/26), `verb.wk.3-j` (7/7), and `verb.wk.4` (21/21) to zero differences. Every CI build runs `wiktionary_committed_samples_verify_oracle_and_report` against the verbatim-field 49-entry fixture `tests/wiktionary/gem-pro-samples.jsonl`; running `wiktionary_full_extract_comparison_audit` in CI on data releases waits on uploading `gem-pro-2026-10-01.jsonl.zst` (pending pinned extract upload). New public API beyond the spec's `Morphology::compare` (queued for spec Rust API update): `Morphology::filter_accepted_differences`, `pub mod compare` (`ReferenceForm`, `DifferenceKind`, `Difference`), and `authoring::report::{compare_extract_jsonl, ComparisonReport, ClassReportSummary, ReportedDifference}`.
- **Spec section**: Comparison with Wiktionary, Accepted differences, Rust API (`compare`), Repository (`compare.rs`, `authoring/report`, `tests/wiktionary/`), Testing (`docs/spec.md` lines 228-237, 254, 384-392, 413, 433; shared conventions, CI extract upload, and API additions pending spec update)
- **PR**: `wurda-morphology#12`

## Full-response conformance vectors, regeneration workflow, and CI pinning

- **Date**: 2026-12-18
- **Question**: Should Morphology conformance vectors store selected slot/candidate subsets by hand or full-response engine outputs, how are vectors regenerated and reviewed, and how does CI execute them?
- **Options**: (1) Keep hand-written partial assertions covering only selected slots/candidates and unpinned `@main` CI workflow, or (2) Store full-response deterministic JSON vectors (`tests/vectors/morphology.json`, `format_version = 1`) capturing complete `Paradigm` outputs (every slot, form, `origin`, and rule trace), complete ranked `Vec<Analysis>` lists, full `Difference` / `filter_accepted_differences` outputs, error codes, and the 49-entry Wiktionary oracle check, add an `#[ignore]` generator (`regenerate_morphology_vectors`) inside `tests/conformance_vectors.rs`, assert both full struct equality and exact serialized JSON equality in CI, and pin `.github/workflows/ci.yml` to `andskur/wurda-ci/.github/workflows/rust-ci.yml@a597275872ee16d328671014e26817f1cc8e2e0b`.
- **Choice**: Option (2).
- **Reason**: Full-response equality ensures CI fails on any drift in any slot, form variant, rule trace, error code, or candidate ranking without silent gaps. Vectors are regenerated deterministically via `cargo test --test conformance_vectors --all-features -- --ignored --exact suite::regenerate_morphology_vectors`; reviewers inspect the `git diff tests/vectors/morphology.json` against `docs/spec.md` and `data/gem-pro/*.toml` before accepting any vector update so unintended engine drift cannot be normalized. Pinning `wurda-ci` matches `wurda`, and the shared workflow's single `ubuntu-latest` runner for `conformance-command` (versus the Linux/macOS/Windows/wasm32 matrix in `docs/spec.md`) is tracked for spec alignment.
- **Spec section**: Testing and acceptance (`docs/spec.md` lines 404-435), conformance vectors
- **PR**: `wurda-morphology#13`

## Ignore private `andskur/wurda-ci*` reusable workflows in Dependabot

- **Date**: 2026-12-18
- **Question**: How should `.github/dependabot.yml` handle `git_dependencies_not_reachable` errors when scanning reusable workflow references to the private `andskur/wurda-ci` repository?
- **Options**: (1) Configure a Dependabot `git` registry credential with a PAT for `andskur/wurda-ci`, or (2) Ignore `andskur/wurda-ci*` in the `github-actions` update block and bump `wurda-ci` commit SHAs explicitly when shared workflows change.
- **Choice**: Option (2).
- **Reason**: Avoids storing a broad personal-account PAT in Dependabot secrets while keeping third-party GitHub Actions updates active and pinned by SHA. Under `cargo`, `jsonschema >= 0.19.0` is also ignored temporarily because `0.24.3` deprecates `JSONSchema` / `compile` (failing `-D warnings`) and introduces transitive `borrow-or-share` (`MIT-0`), which requires a coordinated cross-repo upgrade across all four Rust repositories.
- **Spec section**: Repository CI / Dependabot configuration

## Upgrade `jsonschema` to `0.66` and allow `MIT-0` in `deny.toml`

- **Date**: 2026-12-18
- **Question**: How should the temporary `jsonschema >= 0.19.0` Dependabot ignore be lifted while keeping Draft 2020-12 schema validation offline-only and `cargo deny` green?
- **Options**: (1) Keep `jsonschema = "0.18"` pinned with the Dependabot ignore, or (2) upgrade to the latest stable `jsonschema` (`0.66.1`, `version = "0.66"`, `default-features = false`), migrate to `jsonschema::draft202012::new`, add `"MIT-0"` to `deny.toml`, and remove the Dependabot ignore.
- **Choice**: Option (2).
- **Reason**: `jsonschema 0.66.1` has Draft 2020-12 built in (no `draft202012` feature flag needed) and keeping `default-features = false` keeps `resolve-http`, `resolve-file`, `tls-aws-lc-rs`, and `idna` disabled so validation stays local-only. Its transitive dependency `borrow-or-share` (via `referencing` -> `fluent-uri`) uses `MIT-0`, which is OSI-approved and more permissive than `MIT`.
- **Spec section**: Repository CI / Dependabot configuration, Authoring schema validation

## Old English classes

- **Date**: 2026-12-25
- **Question**: Which classes does Old English get, and what may the engine generate without a Wiktionary table?
- **Options**: (1) One class per handbook subclass, with rules for i-mutation and syncope in strong verbs, or (2) the classes that the `ang-decl-noun`, `ang-adecl` and `ang-conj` templates name, with stems from the table where the vowel changes.
- **Choice**: Option (2). Strong verbs have four principal parts, read from the Wiktionary table. Preterite-present, irregular and third-class weak verbs take their whole table from there.
- **Reason**: Wiktionary writes most plural, subjunctive and inflected infinitive forms for all persons in one cell, so those slots have no person. The second and third person singular present of strong verbs have i-mutation and lose their vowel in West Saxon (`hilpþ`), while Anglian texts keep the full ending. The engine gives the full ending; packs show the forms of Wiktionary where a table exists. The second person singular past is not generated, because its stem is the one of the plural.
- **Known differences**: Class 1 weak verbs with a doubled consonant (`fremman`, `settan`) have a single consonant in part of the table, which the engine does not model. Loss of the middle vowel (`enġel`, `enġlas`) is not modelled either. Neither is used for words without a Wiktionary table.

## Gothic tables

- **Date**: 2026-12-25
- **Question**: Where do the Gothic endings come from, and how are stems that end in b, d or z handled?
- **Options**: (1) one class per declension with rules that change b, d and z at the end of a word, or (2) a class of its own for each of these stems.
- **Choice**: Option (2) for nouns and adjectives, option (1) for strong and preterite-present verbs.
- **Reason**: A noun shows only *f*, *þ* or *s* in the headword (*hlaifs*, *hlaibis*), so a rule can't know the stem from the lemma. A strong verb has its stems in the lexicon, so the rules `got.final-b`, `got.final-d` and `got.t-ending-*` apply. Every ending is copied from the inflection tables of English Wiktionary and names its template. The rules cite sections 56, 74, 78, 80 and 81 of Braune's grammar (Balg's translation, 1883). `docs/comparison-report-got.md` lists every group of differences.
- **Points where grammars or readers may expect something else**:
  - `adj.ja-ei` has *-i* in the nominative singular feminine (*wilþi*), as Wiktionary prints it. The Gothic Bible supports it: 2 Corinthians 2:15 has *dauns sijum woþi*, and *dauns* is feminine.
  - `verb.wk3` writes *ā* before a nasal (*habān*, *habām*), as Wiktionary's tables do. Its headwords have both *-ān* (*habān*) and *-an* (*slawan*), so the class takes both, and `analyse` can offer both for one form. The dictionary decides which one is a word.
  - The vocative singular of the *u* stems is *-au*, as in Wiktionary's table. The text also has *-u* (*sunu Daweidis*, Luke 18:38), which the tables do not list yet.
- **Spec section**: Stems and principal parts, Junction rules

## Old Frisian inflection tables

- **Date**: 2026-12-25
- **Question**: Which Old Frisian inflection classes does Morphology carry, and where do they come from?
- **Options**: (1) Tables from a grammar, or (2) the noun and verb templates of English Wiktionary, checked against every table in the pinned extract.
- **Choice**: Option (2), for 13 noun classes, two weak verb classes and one strong class with four principal parts.
- **Reason**: Wiktionary leads for Old Frisian, and all 149 regular tables are generated exactly. Words with a second stem (*dei*, plural *degar*; *kiāsa*, *kiusth*) and irregular words have no class, and the lexicon stores their forms. Three things are left out on purpose:
  - Adjectives have no class. The extract tags the plural cells of `ofs-adecl` as feminine singular, so the plural can't be read safely.
  - The past participle with *e-* in front (*eāskad*) is not generated, because endings can't add a prefix.
  - The extract drops a cell whose form repeats an earlier one with the same tags, so the weak classes have no imperative plural, and the past subjunctive plural lists only the form in *-e*.
