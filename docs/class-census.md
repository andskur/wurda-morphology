# Proto-Germanic Class Census (2026-10-01 Extract)

## Source and Method

- **Extract file**: `gem-pro-2026-10-01.jsonl` (5764 total entries: 5310 counted entries with an inflection template or class tag, plus 454 skipped entries with neither)
- **SHA-256**: `6c077b266f5f9525e77803862c851be1493984c8f1e4d662a0ad767f9a42e236`
- **Query used**:

```python
import json
from collections import Counter, defaultdict

total = 0
skipped_by_pos = Counter()
pair_counts = Counter()
pos_pair_counts = defaultdict(Counter)
untagged_nouns = []

with open("gem-pro-2026-10-01.jsonl", "r", encoding="utf-8") as f:
    for line in f:
        total += 1
        obj = json.loads(line)
        pos = obj.get("pos", "")
        tpls = [t.get("name", "") for t in obj.get("inflection_templates", [])]
        cls_tags = [fm.get("form", "") for fm in obj.get("forms", []) if "class" in fm.get("tags", [])]
        if not tpls and not cls_tags:
            skipped_by_pos[pos] += 1
            continue
        tpl_key = ",".join(sorted(set(tpls))) if tpls else "(none)"
        cls_key = ",".join(sorted(set(cls_tags))) if cls_tags else "(none)"
        pair_counts[(tpl_key, cls_key)] += 1
        pos_pair_counts[pos][(tpl_key, cls_key)] += 1
        if pos == "noun" and "gem-decl-noun" in tpls and not cls_tags:
            untagged_nouns.append(obj.get("word", ""))
```

### Skipped Entries Breakdown (454 entries)

454 entries in the extract carry neither `inflection_templates` nor a `class` tag (uninflected parts of speech or stub entries):
`adv` (98), `verb` (68), `noun` (55), `pron` (40), `suffix` (32), `num` (29), `prep` (28), `prefix` (25), `adj` (25), `conj` (15), `det` (15), `particle` (12), `name` (9), `intj` (3).
Counted (5310) + skipped (454) = 5764 total entries.

## Exact `(template, class)` Counts and Mappings

### Nouns (`pos = "noun"`)

| Template | Class tag | Count | Wurda class mapping |
| --- | --- | --- | --- |
| `gem-decl-noun` | `a-stem` | 976 | `noun.a.m` / `noun.a.n` (by gender) |
| `gem-decl-noun` | `ō-stem` | 350 | `noun.o.f` |
| `gem-decl-noun` | `an-stem` | 294 | `noun.an.m` / `noun.an.n` (by gender) |
| `gem-decl-noun` | `i-stem` | 279 | `noun.i.m` / `noun.i.f` / `noun.i.n` (by gender) |
| `gem-decl-noun` | `ōn-stem` | 170 | `noun.on.f` |
| `gem-decl-noun` | `ja-stem` | 140 | `noun.ja.m` / `noun.ja.n` (by gender) |
| `gem-decl-noun` | `u-stem` | 124 | `noun.u.m` / `noun.u.f` / `noun.u.n` (by gender) |
| `gem-decl-noun` | `(none)` | 73 | `noun.root` and per-lemma overrides (detailed below) |
| `gem-decl-noun` | `īn-stem` | 54 | `noun.in.f` |
| `gem-decl-noun` | `z-stem` | 35 | `noun.z.n` |
| `gem-decl-noun` | `ī/jō-stem` | 22 | `noun.i-jo.f` |
| `gem-decl-noun` | `r-stem` | 7 | `noun.r` |
| `gem-decl-noun` | `on-stem` | 2 | `noun.on.f` (un-macroned spelling variant in `bijǭ`, `rīgǭ`) |
| `gem-decl-noun` | `a-stem,an-stem` | 2 | dual-inflection entries mapped per gender/stem |
| `gem-conj-wk1` | `1` | 1 | `kambijaną` (miscategorized verb entry in extract) |

Conditional spec rows omitted: `wa-stem` (0 entries) and `nd-stem` (0 class tags; `nd`-nouns appear in the untagged `gem-decl-noun` set below). `noun.wa.m`, `noun.wa.n`, and `noun.nd.m` are omitted per `docs/spec.md`.

#### Classification of the 73 Untagged `gem-decl-noun` Nouns

Python classification over `untagged_nouns` (`73` total = `10 + 4 + 11 + 48`):

```python
mann = [w for w in untagged_nouns if w.lower().endswith("mann-")]
nd = [w for w in untagged_nouns if w.endswith(("ndz", "ndþs"))]
other_irreg = [w for w in untagged_nouns if w in {
    "aigin", "aiz", "alu", "berô", "fōr", "gǭ", "ili", "kōz", "mili", "sūz", "watōr"
}]
root_cons = [w for w in untagged_nouns if w not in mann and w not in nd and w not in other_irreg]
```

- **`mann-` and compounds (10, require irregular/per-lemma overrides in noun table)**:
  `Alamann-`, `akramann-`, `alamann-`, `harjamann-`, `mann-` (tagged `Proto-Germanic irregular nouns`), `markōmann-`, `nurþramann-`, `skipamann-`, `wardamann-`, `wīgamann-`.
- **`nd`-stem nouns (4, mapped to `noun.root` for regular `-z` stems, or curated overrides)**:
  `fijandz`, `frijōndz`, `wisundz`, `þrōwōndz`.
- **Irregular, heteroclitic, `s`-final, or consonant-alternating untagged nouns (14, require per-lemma `stems.set` / form overrides in curated)**:
  - `s`-final roots (3, stem ends in `-s` with zero nominative suffix): `gans`, `lūs`, `mūs`.
  - Irregular / heteroclitic / consonant-alternating (11): `aigin`, `aiz`, `alu`, `berô`, `fōr` (3 `gem-decl-noun` templates), `gǭ`, `ili`, `kōz`, `mili`, `sūz` (tagged `Proto-Germanic irregular nouns`), `watōr`.
- **Root / consonant-stem nouns (45 regular `-z` / `-s` stems, plus `asunz`, `metaþs`, `stuþs`, `tanþs`, `wrōts`, `ēbanþs` with stem-internal alternations)**:
  - `-z` root nouns (`noun.root`): `anadz`, `asunz` (stem alternation), `bragz`, `burgz`, `dungz`, `durz`, `erþaburgz`, `skelduburgz`, `spurdz`, `turbz`, `wītwōdz`.
  - `-s` root nouns (`noun.root.s`): `aiks`, `albits`, `alhs`, `arwīts`, `austrōmēnōþs`, `brusts`, `brōks`, `bōks`, `drōhs`, `erþōhnuts`, `furhs`, `fōts`, `gaits`, `harbistamēnōþs`, `hnits`, `hnuts`, `ibahs`, `jehwlamēnōþs`, `magaþs`, `meluks`, `metaþs` (Verner alternation), `midjanahts`, `mēnōþs`, `nahts`, `rīks`, `stuþs` (Verner alternation), `sulhs`, `tanþs` (ablaut), `walhahnuts`, `wrōts` (ablaut), `wīks`, `þeuhabrōks`, `þrūhs`, `ēbanþs` (ablaut).

## Pending Acceptance and curated Overrides (Parked on spec alignment)

Open linguistic differences identified during noun table are kept out of `data/gem-pro/accepted.toml` until reviewed by a human reviewer (pending spec review):

1. **Light `i`-stem `Gen Plur` (`-ijǫ̂` vs `-jǫ̂`)**: `winiz` (`winjǫ̂`) and `mari` (`marjǫ̂`) show `-jǫ̂` in Wiktionary while other light `i`-stems (`hugiz` -> `hugijǫ̂`) keep `-ijǫ̂`. Deferred to the generator and comparison stages and pending spec review.
2. **`s`-final root nouns (`gans`, `lūs`, `mūs`)**: Stem ends in `-s` with zero nominative suffix (`Voc Sing` = `gans`, `lūs`, `mūs`; `Nom Plur` = `gansiz`, `lūsiz`, `mūsiz`). Stripping `-s` in `noun.root.s` would break all oblique slots; requires per-lemma `stems.set` overrides in curated data (curated lexicon data).
3. **Ablaut / Verner / irregular root nouns (`aiz`, `asunz`, `metaþs`, `stuþs`, `tanþs`, `wrōts`, `ēbanþs`, `kōz`, `sūz`, `mann-` compounds, heteroclitics)**: Require per-lemma stem or paradigm overrides in curated data.
4. **`adj.wa` (`wa-stem` adjectives, 0 extract tags)**: Wiktionary classifies `wa`-stem adjectives such as `*garwaz` under `a-stem`; `adj.wa` is retained as a copy of `adj.a` per `docs/spec.md`, with keep-or-drop pending spec review.
5. **Template-version `-at` split across `adj.a`, `adj.wa`, and `adj.ja`**: The `-at` vs `-atō`-only split follows the Wiktionary template version, not stem weight: the unified `{{gem-decl-adj}}` template emits `-ą, -at, -atō` for all 160 `a-stem` and all 26 `ja-stem` entries in the 2026-10-01 extract (both light like `midjaz` and heavy like `ainaugijaz`), whereas the older `{{gem-decl-adj-a}}` template (`blindaz`, `garwaz`, `mikilaz`, `niwjaz`, `wilþijaz`, etc.) renders `-ą, -atō` only. `adj.a`, `adj.wa`, and `adj.ja` follow one rule (`["ą", "at", "atō"]`); how Wiktionary comparison handles `-at` differences on older `gem-decl-adj-a` pages is pending spec review.
6. **Labiovelar `w`-loss `u`-stem adjectives (`anguz`, `ganhuz`, `hnaskuz`, `þekuz`)**: In Wiktionary, these 4 `u`-stem adjectives restore `w` before `i`/`ī` (`angwī`, `angwijai`, `þekwī`, `þekwijai`), requiring per-lemma `stems.set` overrides in curated data (pending spec review).
7. **Lexical `-ōzô`/`-ōstaz` and suppletive comparatives/superlatives**: 12 `a`/`ja`-stem adjectives in the extract take `-ōzô`/`-ōstaz` (`afteraz`, `argaz`, `arjaz`, `armaz`, `austraz`, `blaudaz`, etc.) instead of default `-izô`/`-istaz`, and 7 irregular pairs in `ComparisonService.swift:67-112` (`gōdaz`, `ubilaz`, `mikilaz`, `lītilaz`, `jungaz`, `aldaz`, `sinīgaz`) are suppletive/irregular; both require per-lemma overrides in curated data (pending spec review).
8. **`adj.n` / `adj.in` Kaikki template omission and missing `'weak'` tag**: Live Wiktionary uses `{{gem-decl-adj-n}}` (`alþizô`, `flaizô`) and `{{gem-decl-adj-anin}}` (`aftumô`, `ufumô`, note template name `gem-decl-adj-anin` rather than spec `gem-decl-adj-in`), though the 2026-10-01 Kaikki extract leaves `inflection_templates` empty and omits the `'weak'` tag on their 30 slots (`Strength=Weak` per `docs/spec.md` and `AdjectiveInflectionService.swift:297-381`). Tracked for Wiktionary comparison and spec alignment.
9. **Adjectives lacking `{{gem-adj}}` comparative/superlative headwords**: Comparative and superlative forms come from `{{gem-adj}}` headword arguments (`{{gem-adj|*langizô|*langistaz}}`), not from `gem-decl-adj`. Many adjectives have bare `{{gem-adj}}` (`midjaz`, `wilþijaz`, `garwaz`, `alþizô`, `flaizô`, `ufumô`) or superlative-only `{{gem-adj||*aftumistaz}}` (`aftumô`). How Wiktionary comparison handles missing `Degree=Cmp`/`Sup` headwords during Wiktionary comparison (skip comparing unattested degree slots vs report separately) is pending spec review.
10. **Weak class 3 (`verb.wk.3`) `-āną` ending and unknown (`'?'`) Present Subjunctive**: All 78 `gem-conj-wk3` entries in the 2026-10-01 extract end in `-āną` (not spec `-ēną`) and mark all Present Subjunctive slots and `Pres Ind Pass 1s` as unknown (`'?'` on live Wiktionary, emitted as placeholder `'-'` in Kaikki; NOT defective), whereas `VerbInflectionService.swift:416-508` defines active subjunctives (`-aų`, `-is`, `-ai`, ...). `verb.wk.3` omits those `'?'` slots; spec update (`-ēną` -> `-āną`) and whether `'?'` slots stay omitted or use old-app endings are pending spec review.
11. **Weak class 4 (`verb.wk.4`) `-naną` ending, short `-a-`, and defective Passive/Past Participle**: In the 2026-10-01 extract, all `23` `gem-conj-wk4` entries (`22` single-template entries: `1` suffix `-naną` + `21` non-suffix verbs, plus `1` dual-template `turnaną`) end in `-naną` (intentional departure from spec `strip -ną`), use short `-a-` in `1p`/`2p`/`2d` Present Indicative/Imperative (`fullnamaz`, `fullnaþ`, `fullnaþiz` vs `VerbInflectionService.swift:373-397` `-ā-`), and mark Passive and Past Participle defective (em dash on live Wiktionary, `'-'` in Kaikki; `ParticipleInflectionService.swift:239`). Parked for spec alignment.
12. **Extra weak verb extract templates (`gem-conj-wk3-j`, `gem-conj-wk1-j`, `gem-conj-wk-nosuff`)**: `verb.wk.3-j` (`7` entries: `furaisagjaną`, `gahabjaną`, `habjaną`, `hugjaną`, `libjaną`, `sagjaną`, `þagjaną`) is added as a regular 40-slot class (passive defective) per `docs/spec.md` line 116; `gem-conj-wk1-j` (`28` entries with irregular dental-syncopated past stems `sōhtǭ`, `buhtǭ`, `alastǭ` and regular `verb.wk.1` present/participles) and `gem-conj-wk-nosuff` (`3` entries: `bringaną`, `brūkaną`, `būaną`) stay as curated per-lemma overrides (or dedicated classes if approved for spec alignment). See `docs/decisions.md`.
13. **Strong verb `e`-raising (`gem.raise-e-verb`), spirantization, and curated stem overrides**: `verb.st.3..5` use `gem.raise-e-verb` (`mode = "replace"`) and `nouns.toml` uses `gem.raise-e` (updated to `mode = "replace"` in the generator stage); `verb.st.2` uses `gem.raise-eu` (`mode = "replace"`); `Past Ind 2s` and `pp Pres Ind 2s` use `-t` + 12 spirantization rules (vs old app `-st`), leaving `bregdaną` (`brahst`), the 6 labiovelar Verner `past_indc_stem` verbs (`gasehwaną`, `gawahwaną`, `līhwaną`, `sehwaną`, `sīhwaną`, `uzsehwaną`), and `sniumijaną` (`gem-conj-wk1` Wiktionary typo) as curated overrides, alongside `verb.irreg` (`7` entries + `waldaną`) `full` overrides. Verified that extract verbs carrying `nopass=1` (`arjaną`, `aukaną`, `faraną`, `rīdaną`, `wahsijaną`, `werþaną`, `wīkwaną`, `wōpijaną`) render all 11 passive forms in the extract just as live Wiktionary does, matching our tables without needing curated passive omissions.
14. **`slot_order.VERB` trim and Kaikki verb tag omissions**: `1p` Present Imperative Active is defective (em dash on Wiktionary) and `1s` Present Subjunctive Passive is unknown (`'?'` on live Wiktionary `beraną`, `rīdaną`, `aināną`, etc.) across all `1,835` verbs in the extract; both are trimmed from `slot_order.VERB` (`53` -> `51` slots; keeping vs filling `'?'` pending spec review). Confirmed in Kaikki: `0` of `1,835` templated verbs carry `'present'`, `'past'`, or `'finite'` on finite rows (present vs past active finite rows carry identical tags distinguished only by row order, while participle rows carry `'present'`/`'past'` and past participles carry a spurious `'subjunctive'` tag; spec alignment updates the spec `Tense` row for Wiktionary comparison).
15. **Personal and reflexive pronouns (`ek`, `þū`, `*se-` vs Swift `PronounInflectionData.swift:18-40`)**:
    - Swift models `GrammaticalCase.possessive` inside personal/reflexive pronoun tables (`mīnaz`, `þīnaz`, `sīnaz`, `unkeraz`, `inkweraz`, `unseraz`, `izweraz`), whereas `tags.toml` and `docs/spec.md` `Case` only have `Nom, Voc, Acc, Gen, Dat, Ins` (no `Case=Poss`). On Wiktionary (`gem-pro-2026-10-01.jsonl`), all 7 possessives are standalone `adj.a` determiners (`{{gem-decl-adj}}`, expanded `"strong only"`), so moving them to `adj.a` requires weak slots marked defective (or a strong-only flag) in curated data curation (pending spec review).
    - Swift repeats reflexive `se`/`sek`/`siz`/`siz` across `Sing`, `Dual`, and `Plur`, whereas Wiktionary `*se-` carries no `Number` tag (5 numberless `Case` slots in `slot_order.PRON`, with no nominative where Wiktionary shows the stem `(*se-)` in parentheses, so `Case=Nom` stays defective; pending spec review).
    - Wiktionary `{{gem-pro-personal pronouns}}` lists only nominative, accusative, dative/instrumental, and possessive columns (no genitive, and dative/instrumental are merged), so personal/reflexive `Case=Gen` stays defective and `Ins` copies `Dat`. It also lists unstressed variants (`ik`, `mik`, `þik`, `sik`, `wit`, `wiz`) plus `jut`/`jit` and `jūz`/`jīz` variants absent from Swift. Spec alignment and curated `overrides.set` (`kind = "full"`) own canonical form selection.
16. **Gendered pronouns and irregular determiners (`Swift` vs Wiktionary `gem-pro-2026-10-01.jsonl`)**:
    - `iz` (`30` Sing+Plur slots, `PronounInflectionData.swift:109-124`) and `bai` (`15` Plur slots, `IrregularDeterminers.swift:13-23`) match Wiktionary with zero differences.
    - `sa` (`30` slots, `IrregularDeterminers.swift:24-41`) matches Wiktionary except Wiktionary adds `þatō` alongside `þat` in Neut Nom/Acc Sing.
    - `hiz` (`30` slots, `IrregularDeterminers.swift:42-59`) matches Wiktionary except Wiktionary marks Fem Nom Sing uncertain (`hijō?`, kept visible in the fixture annotation and pending spec review for human confirmation before curated override population).
    - `hwaz` (`15` Sing slots, `PronounInflectionData.swift:52-59`) matches Wiktionary except Wiktionary lists `["hwē", "hwī", "hwō"]` in Ins Masc/Neut Sing (Swift splits `hwē` Masc vs `hwō` Neut).
    - `hwazuh` (`15` Sing slots, `PronounInflectionData.swift:41-51`) has two Swift copy-paste errors vs Wiktionary: Swift uses `"hwōhw"` in Acc Fem Sing where Wiktionary has `hwǭhw`, and Swift splits Ins Masc/Neut Sing (`hwēhw`/`hwōhw`) where Wiktionary lists `["hwēhw", "hwīhw", "hwōhw"]` (preferring Wiktionary pending spec review).
    - `saī` (`30` slots, `PronounInflectionData.swift:77-92`) has two Swift copy-paste errors vs Wiktionary: Swift has `"þanzuh"` in Acc Masc Plur and `"þôzī"` in Acc Fem Plur, where Wiktionary has `þanzī` and `þōzī` (preferring Wiktionary pending spec review).
    - `sahw` (`30` slots, `PronounInflectionData.swift:61-76`) is present only in the old Swift app (absent from Wiktionary and the `2026-10-01` extract; isolated in `old_app_only_sahw_unverified` and pending spec review for expert check before curated override population).
    - `selbaz` (`PronounInflectionData.swift:93-108`) models 30 strong-only slots in Swift, whereas Wiktionary `pron:selbaz` (`{{gem-decl-adj-a|selb}}`) has the full 60 strong+weak `adj.a` slots (`64` forms with `*selbą, -atō` in Neut Nom/Acc Sing and `-is`, `Strength=Strong/Weak`; moving `*selbaz` to `adj.a` pending spec review).
    - Two regular enclitic determiners in the extract (`det:hwarjazuh`, `32` forms, and `det:hwaþerazuh`, `32` forms) behave as strong `adj.ja`/`adj.a` + `-uh` rather than `pron.full` overrides (curated data / spec alignment).
17. **`slot_order.PRON` finalization and `pronouns.toml` inclusion**: Finalized `slot_order.PRON` to 50 canonical slots (`15` `Case|Number`, `5` transnumeral `Case`, `30` `Case|Gender|Number`; `Voc` omitted matching Wiktionary and Swift `PronounInflectionData`/`IrregularDeterminers`), and restored `pronouns.toml` (`pron.full`, `pos = "PRON"`, `stem = { full_override = true }`) in `TABLE_FILES` (`docs/spec.md` line 120 flagged for spec alignment).

### Adjectives, Determiners, Numerals (`pos = "adj"`, `"det"`, `"num"`)

Note on spec vs extract: `docs/spec.md` lists Wiktionary templates `gem-decl-adj-a`, `gem-decl-adj-i`, `gem-decl-adj-u`, `gem-decl-adj-n`, and `gem-decl-adj-in` in its Classes table, but those split names do not appear in `inflection_templates` in the 2026-10-01 extract. Instead, the extract emits `gem-decl-adj` combined with a `class` form tag (`a-stem`, `i-stem`, `ja-stem`, `u-stem`), while `{{gem-decl-adj-a}}` (412 `a-stem`, 36 `ja-stem`, 2 `i-stem`, 2 `u-stem`), `{{gem-decl-adj-anin}}` (27 `an/īn-stem`), and `{{gem-decl-adj-n}}` (3 `n-stem`) pages appear with `inflection_templates = []` even though their parsed 30/60 forms and `class` tags are present. Note also that the live `an/īn`-stem template name is `gem-decl-adj-anin`, not `gem-decl-adj-in`. Flagged for spec Classes table update (pending spec review).

| POS | Template | Class tag | Count | Wurda class mapping |
| --- | --- | --- | --- | --- |
| `adj` | `(none)` | `a-stem` | 412 | `adj.a` (older `{{gem-decl-adj-a}}` template not emitted in extract `inflection_templates`; 60 parsed forms) |
| `adj` | `gem-decl-adj` | `a-stem` | 160 | `adj.a` |
| `adj` | `gem-decl-adj` | `i-stem` | 84 | `adj.i` |
| `adj` | `(none)` | `ja-stem` | 36 | `adj.ja` (older `{{gem-decl-adj-a|...|j=j}}` not emitted in `inflection_templates`; 60 parsed forms) |
| `adj` | `gem-decl-adj` | `u-stem` | 32 | `adj.u` |
| `adj` | `(none)` | `an/īn-stem` | 27 | `adj.in` (live `{{gem-decl-adj-anin}}` not emitted in `inflection_templates`; 30 weak forms) |
| `adj` | `gem-decl-adj` | `ja-stem` | 26 | `adj.ja` |
| `adj` | `(none)` | `n-stem` | 3 | `adj.n` (`alþizô`, `flaizô`, `tehswô`; live `{{gem-decl-adj-n}}`, 30 weak forms) |
| `adj` | `(none)` | `u-stem` | 2 | `adj.u` |
| `adj` | `(none)` | `i-stem` | 2 | `adj.i` |
| `adj` | `gem-decl-noun` | `a-stem` | 1 | anomalous noun-templated adjective entry |
| `adj` | `(none)` | `a-stem,ja-stem` | 1 | dual-tagged adjective entry |
| `det` | `gem-decl-adj` | `a-stem` | 11 | `adj.a` / `pron.full` (pronoun table) |
| `det` | `(none)` | `a-stem` | 5 | determiner headword-only |
| `det` | `gem-decl-adj` | `ja-stem` | 2 | `adj.ja` / `pron.full` (pronoun table) |
| `num` | `gem-decl-adj` | `a-stem` | 2 | `adj.a` / `pron.full` (pronoun table) |

### Verbs (`pos = "verb"`)

| Template | Class tag | Count | Wurda class mapping |
| --- | --- | --- | --- |
| `gem-conj-wk1` | `1` | 642 | `verb.wk.1` |
| `gem-conj-wk2` | `2` | 443 | `verb.wk.2` |
| `gem-conj-st` | `3` | 141 | `verb.st.3` |
| `gem-conj-st` | `1` | 103 | `verb.st.1` |
| `gem-conj-st` | `2` | 93 | `verb.st.2` |
| `gem-conj-wk3` | `3` | 79 | `verb.wk.3` |
| `gem-conj-st` | `5` | 55 | `verb.st.5` |
| `gem-conj-st` | `6` | 44 | `verb.st.6` |
| `gem-conj-st` | `4` | 34 | `verb.st.4` |
| `gem-conj-wk1-j` | `1 j-present` | 28 | flagged for spec update (not yet in `verbs.toml`) |
| `gem-conj-st` | `7c` | 24 | `verb.st.7` (subclass `7c`) |
| `gem-conj-st` | `7d` | 24 | `verb.st.7` (subclass `7d`) |
| `gem-conj-wk4` | `4` | 22 | `verb.wk.4` (22 single-template = 1 suffix `-naną` + 21 verbs; plus 1 dual-template `turnaną` = 23 total) |
| `gem-conj-st-j` | `6 j-present` | 18 | `verb.st-j.6` |
| `gem-conj-pp` | `(none)` | 15 | `verb.pp` |
| `gem-conj-st` | `7e` | 14 | `verb.st.7` (subclass `7e`) |
| `gem-conj-st` | `7a` | 12 | `verb.st.7` (subclass `7a`) |
| `gem-conj-irreg` | `(none)` | 7 | `verb.irreg` |
| `gem-conj-st` | `7b` | 7 | `verb.st.7` (subclass `7b`) |
| `gem-conj-st-j` | `5 j-present` | 7 | `verb.st-j.5` |
| `gem-conj-wk3-j` | `3 j-present` | 7 | `verb.wk.3-j` (added in verb table; spec alignment parked on spec alignment) |
| `gem-conj-wk-nosuff` | `(none)` | 3 | flagged for spec update (`bringaną`, `brūkaną`, `būaną`; not yet in `verbs.toml`) |
| `(none)` | `a-stem` | 2 | participial entries under `verb` POS (`buranaz`, `witōdaz`) |
| `gem-conj-pp,gem-conj-st` | `(none)` | 1 | dual-template verb entry |
| `gem-conj-st-j` | `7 j-present` | 1 | `verb.st-j.7` |
| `gem-conj-st` | `7` | 1 | `verb.st.7` |
| `gem-conj-st,gem-conj-wk4` | `3,4` | 1 | dual-template verb entry |
| `gem-conj-irreg,gem-conj-st` | `7c` | 1 | dual-template verb entry |
| `gem-conj-st-j,gem-conj-wk1` | `1,7 j-present` | 1 | dual-template verb entry |

### Pronouns, Determiners, Names, and Suffixes (`pos = "pron"`, `"det"`, `"name"`, `"suffix"`)

| POS | Template | Class tag | Count | Notes |
| --- | --- | --- | --- | --- |
| `pron` | `{{gem-decl-pron-hwaz}}` | `(none)` | 1 | `hwaz` (`pron.full`, `pronoun table`) |
| `pron` | `{{gem-decl-adj-a}}` (omitted in Kaikki) | `a-stem` | 1 | `selbaz` (`{{gem-decl-adj-a\|selb}}`, renders full `adj.a` 60-slot table) |
| `pron` | `{{gem-pro-personal pronouns}}` (`l-self` in Kaikki) | `(none)` | 8 | Personal/reflexive headwords emitting the shared personal table (`ek`, `þū`, `wet`, `jut`, `wīz`, `uns`, `jūz`, `se-` covering `ek`/`þū`/`se-`) |
| `pron` / `det` | `{{gem-decl-adj-irreg}}` / `{{gem-decl-num-pron}}` / `{{gem-decl-pron-hwazuh}}` / `{{gem-decl-sa\|clitic=ī}}` (omitted in Kaikki; `table-tags = irregular`) | `(none)` | 6 | `iz`, `sa`, `hiz`, `bai`, `hwazuh`, `saī` (`pron.full`, `pronoun table`; old Swift app also adds unverified `sahw`) |
| `det` | `{{gem-decl-adj}}` / `{{gem-decl-adj-a}}` | `a-stem` / `ja-stem` | 20 | Includes 7 strong-only possessives (`mīnaz`, `þīnaz`, `sīnaz`, `unkeraz`, `inkweraz`, `unseraz`, `izweraz`), 2 strong enclitics (`hwarjazuh`, `hwaþerazuh`), and 11 regular `adj.a`/`adj.ja` determiners |
| `name` | `gem-decl-noun` | `a-stem` / `u-stem` / `i-stem` / `ja-stem` / `ō-stem` / `an-stem` / `ōn-stem` / `ī/jō-stem` / `(none)` | 104 | 47 `a-stem`, 12 `u-stem`, 12 `(none)`, 9 `i-stem`, 8 `ja-stem`, 8 `ō-stem`, 5 `an-stem`, 2 `ōn-stem`, 1 `ī/jō-stem`; share noun stem classes |
| `suffix` | `gem-decl-noun` / `gem-decl-adj` / `gem-conj-wk*` / `(none)` | various | 39 | 23 `gem-decl-noun`, 8 `gem-decl-adj`, 3 `gem-conj-*`, 5 `(none)` headword-tagged entries |

## Non-slot Form Tags Observed

- Metadata tags ignored per `docs/spec.md`: `table-tags` (5381), `class` (5215), `inflection-template` (4853).
- Additional non-slot annotation tags observed in `forms`: `alternative` (657), `canonical` (20), `error-unrecognized-form` (5).
