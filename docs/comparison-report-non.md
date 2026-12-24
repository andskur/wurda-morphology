# Old Norse Wiktionary Comparison Report

This report compares the compiled `non` morphology tables in `data/non/` against the pinned English Wiktionary Old Norse extract (`kaikki.org-dictionary-OldNorse-2026-10-30.jsonl.gz`, SHA-256 `ac9074feab199424c751c42ad6fa7725fff513d1e6deafa67fb8f91fd0b959ea`, 11,403 JSONL records).

Reproduce with:

```sh
cargo run --all-features --example wiktionary_non_report -- <path-to-uncompressed-extract.jsonl>
```

Table pack version: `2026.12.7` (wire format `WURDATP\0` 1.2). `data/non/accepted.toml` stays empty until a human reviewer signs off on individual entries.

Primary grammar reference: Michael Barnes, *A New Introduction to Old Norse, Part I: Grammar*, 3rd ed. (Viking Society for Northern Research, 2008):
- Labial mutation (u-umlaut): §3.1.7.1 (pp. 39-41), §3.3.8.1 (pp. 98-99)
- Front mutation (i-umlaut): §3.1.7.2 (pp. 41-44), §3.3.8.2 (pp. 99-100), §3.6.5.2 (p. 142)
- Breaking: §3.1.7.3 (p. 44)
- Feminine `-ing`/`-ung` dative singular `-u`: §3.1.7.4(3) (p. 45)
- `-j-`/`-v-` insertion and `v`-loss before rounded vowels: §3.1.7.5(4) (p. 46), §3.3.8.5(5) (p. 103), §3.6.9.1(1) (p. 165), §3.6.9.2(6) (pp. 168-169)
- Adjective dental `-t` assimilation, long-vowel `-tt`, and disyllabic paradigms: §3.3.8.4(2) (p. 101), §3.3.8.5(1)-(3) (p. 102), §3.3.9 paradigms 1-17 (pp. 104-110)

## Summary By Class (with Cell-Level Accuracy)

| Class | Total | Exact | Diff | GenErr | Defect | Override | SlotDiffs | CellsMatch | CellsTotal | CellPct | >=98% Gate |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| `noun.a-ll.m` | 50 | 29 | 21 | 0 | 0 | 0 | 200 | 600 | 800 | 75.00% | no |
| `noun.a-nn.m` | 22 | 16 | 6 | 0 | 0 | 0 | 52 | 300 | 352 | 85.23% | no |
| `noun.a-ss.m` | 7 | 5 | 2 | 0 | 0 | 0 | 24 | 88 | 112 | 78.57% | no |
| `noun.a.m` | 427 | 306 | 76 | 30 | 15 | 0 | 561 | 5,551 | 6,112 | 90.82% | no |
| `noun.a.n` | 272 | 203 | 45 | 0 | 24 | 0 | 246 | 3,722 | 3,968 | 93.80% | no |
| `noun.an.m` | 194 | 132 | 46 | 2 | 14 | 0 | 268 | 2,580 | 2,848 | 90.59% | no |
| `noun.an.n` | 11 | 8 | 2 | 0 | 1 | 0 | 8 | 152 | 160 | 95.00% | no |
| `noun.c.f` | 34 | 8 | 22 | 0 | 4 | 0 | 129 | 351 | 480 | 73.12% | no |
| `noun.c1.m` | 29 | 0 | 0 | 0 | 0 | 29 | 0 | 0 | 0 | - | override |
| `noun.c2.m` | 5 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | - | override |
| `noun.i-an.f` | 33 | 27 | 6 | 0 | 0 | 0 | 29 | 499 | 528 | 94.51% | no |
| `noun.i.f` | 97 | 63 | 32 | 0 | 2 | 0 | 239 | 1,281 | 1,520 | 84.28% | no |
| `noun.i1.m` | 36 | 9 | 18 | 3 | 6 | 0 | 70 | 362 | 432 | 83.80% | no |
| `noun.i2.m` | 48 | 18 | 29 | 1 | 0 | 0 | 140 | 612 | 752 | 81.38% | no |
| `noun.i3.m` | 12 | 0 | 10 | 0 | 2 | 0 | 39 | 121 | 160 | 75.62% | no |
| `noun.in.f` | 19 | 15 | 2 | 0 | 2 | 0 | 10 | 134 | 144 | 93.06% | no |
| `noun.ja-short.n` | 23 | 22 | 0 | 0 | 1 | 0 | 0 | 352 | 352 | 100.00% | yes |
| `noun.ja.m` | 50 | 22 | 12 | 4 | 12 | 0 | 96 | 448 | 544 | 82.35% | no |
| `noun.ja.n` | 67 | 43 | 14 | 0 | 10 | 0 | 66 | 846 | 912 | 92.76% | no |
| `noun.jo-short.f` | 13 | 2 | 11 | 0 | 0 | 0 | 47 | 161 | 208 | 77.40% | no |
| `noun.jo.f` | 22 | 14 | 7 | 0 | 1 | 0 | 62 | 274 | 336 | 81.55% | no |
| `noun.jon.f` | 37 | 22 | 14 | 0 | 1 | 0 | 28 | 548 | 576 | 95.14% | no |
| `noun.nd.m` | 20 | 4 | 15 | 0 | 1 | 0 | 34 | 270 | 304 | 88.82% | no |
| `noun.o-ing.f` | 27 | 26 | 1 | 0 | 0 | 0 | 2 | 430 | 432 | 99.54% | yes |
| `noun.o.f` | 60 | 26 | 33 | 0 | 1 | 0 | 248 | 696 | 944 | 73.73% | no |
| `noun.o2.f` | 39 | 8 | 31 | 0 | 0 | 0 | 226 | 398 | 624 | 63.78% | no |
| `noun.on.f` | 212 | 162 | 40 | 0 | 10 | 0 | 170 | 3,062 | 3,232 | 94.74% | no |
| `noun.r.f` | 6 | 0 | 0 | 0 | 0 | 6 | 0 | 0 | 0 | - | override |
| `noun.r.m` | 2 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | - | override |
| `noun.u.m` | 92 | 53 | 29 | 6 | 4 | 0 | 233 | 1,079 | 1,312 | 82.24% | no |
| `noun.wa.m` | 15 | 7 | 8 | 0 | 0 | 0 | 39 | 201 | 240 | 83.75% | no |
| `noun.wa.n` | 11 | 11 | 0 | 0 | 0 | 0 | 0 | 176 | 176 | 100.00% | yes |
| `noun.wo.f` | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 80 | 80 | 100.00% | yes |
| `noun.won.f` | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 32 | 32 | 100.00% | yes |
| `verb.st` | 135 | 21 | 113 | 0 | 1 | 0 | 1,116 | 6,924 | 7,920 | 87.42% | no |
| `verb.wk.1.long` | 122 | 74 | 44 | 0 | 4 | 0 | 200 | 6,880 | 7,020 | 98.01% | yes |
| `verb.wk.1.long.j` | 35 | 28 | 7 | 0 | 0 | 0 | 7 | 2,093 | 2,100 | 99.67% | yes |
| `verb.wk.1.long.v` | 5 | 1 | 4 | 0 | 0 | 0 | 5 | 295 | 300 | 98.33% | yes |
| `verb.wk.1.short` | 87 | 14 | 73 | 0 | 0 | 0 | 750 | 4,470 | 4,649 | 96.15% | no |
| `verb.wk.2` | 152 | 125 | 12 | 6 | 9 | 0 | 342 | 7,878 | 7,980 | 98.72% | yes |
| `verb.wk.2.j` | 10 | 6 | 2 | 0 | 2 | 0 | 60 | 420 | 420 | 100.00% | yes |

Note: `CellsMatch`/`CellsTotal` count only slots present in Wiktionary's reference table (excluding `MissingInReference` slots such as mediopassive cells omitted by active-only verbs). `noun.o-ing.f`'s single mismatch is `yfirdróttning` where Wiktionary lists the definite form `yfirdróttningunni` in the indefinite dative singular cell.

## Adjective Audit

### `form-of` records (1,094 records; 1,571 pairs checked)

| Type | Matched | Total | Pct |
|---|---:|---:|---:|
| `adj.a (-ligr)` | 11 | 11 | 100.00% |
| `adj.a (-ðr/-dr/-tr)` | 339 | 362 | 93.65% |
| `adj.a (long vowel)` | 62 | 150 | 41.33% |
| `adj.a (plain)` | 592 | 838 | 70.64% |
| `adj.ad (-aðr)` | 8 | 8 | 100.00% |
| `adj.al (-all)` | 58 | 63 | 92.06% |
| `adj.ig (-igr)` | 8 | 16 | 50.00% |
| `adj.in (-inn)` | 50 | 105 | 47.62% |
| `adj.ug (-ugr)` | 32 | 32 | 100.00% |

### `non-decl-cell` tables (exact slot comparison)

| Type | Matched | Total | Pct |
|---|---:|---:|---:|
| `adj.a (-ligr)` | 2,016 | 2,160 | 93.33% |
| `adj.a (-ðr/-dr/-tr)` | 6,841 | 7,128 | 95.97% |
| `adj.a (long vowel)` | 210 | 1,368 | 15.35% |
| `adj.a (plain)` | 9,295 | 10,944 | 84.93% |
| `adj.ad (-aðr)` | 967 | 1,008 | 95.93% |
| `adj.al (-all)` | 504 | 504 | 100.00% |
| `adj.ig (-igr)` | 220 | 432 | 50.93% |
| `adj.in (-inn)` | 1,784 | 2,232 | 79.93% |
| `adj.ug (-ugr)` | 834 | 1,152 | 72.40% |

Notes:
- `adj.a (-ligr)`: all 28 regular `-ligr` adjectives match 100.00%; the only two mismatches in Wiktionary `non-decl-cell` are typos in the source (`karlmannligr -> karlmaðrligr`, `varligr -> varligrr`).
- `adj.al (-all)`: 504/504 (100.00%) on `non-decl-cell`; the 5 `form-of` misses are suppletive comparative/superlative forms of `gamall` (`ellri`, `ellztr`).
- `adj.a (-ðr/-dr/-tr)`: dental `-t` assimilation resolves `kaldr -> kalt`, `harðr -> hart`, `dauðr -> dautt`, `góðr -> gótt` (Wiktionary also lists `gott` as the primary doublet).
- `adj.in (-inn)`, `adj.ig (-igr)`, `adj.ug (-ugr)`, `adj.ad (-aðr)`, and `adj.ja`/`adj.wa` are grounded in Barnes §3.3.8-§3.3.9; because several subclasses fall below 98% on Wiktionary `non-decl-cell` tables (often due to syncope variation or diphthongal stems such as `einn`/`hreinn`), only verified subclasses (`adj.al`, `adj.a (-ligr)`) should receive generated tables without a Wiktionary table.

## Improvements Over Previous Report

- **`noun.u.m`**: exact entries rose from `17/92` to `53/92` (SlotDiffs `447 -> 233`) via i-umlaut (`~i`), breaking (`jǫ -> i`), and reverse u-umlaut (`~a`, including adding `x` to `@C` for `vǫxtr -> vaxtar`).
- **`noun.c.f`**: exact entries rose from `3/34` to `8/34` (SlotDiffs `205 -> 129`) via i-umlaut, reverse u-umlaut, and `r`-assimilation after `n`/`s` (`brýnn`, `lýss`, `gæss`).
- **`noun.o-ing.f`**: split from `noun.o.f` with dative singular `-u`/`-unni` (`430/432 = 99.54%`).
- **`noun.i-an.f`**: split from `noun.i.f` with `stem = { strip = "an" }` and `-unum`/`-ununum` dative plural (`27/33` exact, `499/528 = 94.51%`, resolving `skipunum`, `sǫnnunum`, `dǫgunum`, `skǫpunum`, `ǫngunum`).
- **`noun.wa.n`**: `11/11` exact (`176/176 = 100.00%`) via consonant-conditioned `v`-loss before `u` (`hǫggum` vs `frævum`).
- **`verb.wk.1.long`** (`6,880/7,020 = 98.01%`, exact `62 -> 74` with `non.dental-zk-dd`), **`verb.wk.1.long.j`** (`2,093/2,100 = 99.67%`), and **`verb.wk.1.long.v`** (`295/300 = 98.33%`): separated palatal `-j-` and labial `-v-` stems from `verb.wk.1.long`, cutting SlotDiffs from `817` to `200`.
- **`verb.wk.2`** (`7,878/7,980 = 98.72%`) and **`verb.wk.2.j`** (`420/420 = 100.00%`).
- **`verb.st`**: exact entries rose from `3/135` to `21/135` (SlotDiffs `2,208 -> 1,116`, `6,924/7,920 = 87.42%`) via past subjunctive i-umlaut (`~i`, including `ǫ́ -> æ`, `á -> æ`, `u -> y`).
- **`verb.wk.1.short`**: exact entries rose from `1/87` to `14/87` (SlotDiffs `1,565 -> 750`, `4,470/4,649 = 96.15%`) via past subjunctive i-umlaut (`flytta`, `berða`, `legða`, `spyrða`, `telda`).

## Skipped Entries Outside Single-Template Comparison

- 27 nouns with multiple declension templates
- 3,220 noun records with no declension template (mostly form-of records)
- 18 verbs with multiple conjugation templates
- 2,504 verb records with no conjugation template (mostly form-of records)
- 16 strong verbs missing one or more of the 4 principal part args
- 4 single-entry edge templates (`non-conj-strong/ala`, `non-conj-weak1-short-i`, `non-decl-f-i`, `non-decl-f-on` on verb POS)

## Difference Groups Explained

Every remaining mismatch group below is left visible rather than silenced in `data/non/accepted.toml`. Where `wurda-lexicon-builder` emits per-entry overrides (`non-decl-blank-full`, `non-conj-table` `1i`/`3i`/`2t`/`2s`) or stores Wiktionary's exact table cells in built packs, that is noted per group; standalone Morphology generation without overrides retains the known gaps documented below.

1. **Irregular and umlauted noun stems (`noun.c1.m`, `noun.c2.m`, `noun.r.m`, `noun.r.f`)**: 42 entries (`maðr`, `fótr`, `bróðir`, `dóttir`, etc.) are declared `full_override` and require complete per-entry paradigms. In built packs, `wurda-lexicon-builder` imports `non-decl-blank-full` overrides and Wiktionary table cells; standalone Morphology cannot generate these classes on its own.
2. **Feminine consonant stems (`noun.c.f`, 22 diff, 351/480 = 73.12%)**: i-umlaut, reverse u-umlaut, and `r`-assimilation after `n`/`s` raised exact matches from 3 to 8 of 34 (`SlotDiffs 205 -> 129`). Remaining diffs are irregular root-vowel alternations (`hnot -> hnetr`, `rót -> rœtr`, `nótt -> nætr` in Gen Sg, `bók -> bǿkr` optional Gen Sg doublet, `kýr -> kú`), `kinn` (`kinnn` vs `kinnr`/`kiðr`, known `nn+r` assimilation bug), and hiatus contraction on vowel-final monosyllables (`ló -> lóna`, `tá -> tána`). **Covered in built packs** by Wiktionary-table-leads; standalone Morphology remains a known gap.
3. **Masculine `u`-stems (`noun.u.m`, 29 diff, 6 gen_err, 1,079/1,312 = 82.24%)**: i-umlaut, breaking, and reverse u-umlaut raised exact matches from 17 to 53 of 92 (`SlotDiffs 447 -> 233`). Remaining diffs are diphthong/vowel exceptions (`dauðr -> dauði`, not `dayði`; `óðr -> óði`, not `ǿði`; `sonr -> syni`, not `søni`), `knǫrr` (`knǫr` vs `knǫrr`), and 6 consonant-final/contracted `gen_err` entries (`fé`, `áss`, `bjǫrn`, `ǫrn`, etc.). **Covered in built packs** by Wiktionary-table-leads; standalone Morphology remains a known gap.
4. **Masculine `nd`-stems (`noun.nd.m`, 15 diff, 270/304 = 88.82%)**: `non.i-umlaut-*` handles Nom/Acc Pl (`gangendr`, `bǿndr`), leaving Dat Pl `-ǫndum`/`-undum` (`gǫngundum`, `búǫndum`, `dómǫndum`, `fǫrundum`) because `a -> ǫ`/`u` occurs inside the `-and-` suffix rather than across the root junction. **Covered in built packs** by Wiktionary-table-leads; standalone Morphology remains a known gap.
5. **Vowel-final stems and optional `-u` dative in `noun.o.f` (33 diff, 696/944 = 73.73%), `noun.o2.f` (31 diff, 398/624 = 63.78%), and `noun.i.f` (32 diff, 1,281/1,520 = 84.28%)**:
   - Monosyllabic vowel-final stems contract the attached article (`á -> ána`, `ló -> lóna`, `kví -> kvína`, `há -> hána`, `spá -> spána`) and contract Dat Pl (`trú -> trúm`).
   - Many feminine `ō`- and `i`-stems list optional or obligatory `-u` in Dat Sg (`mold -> moldu`, `ull -> ull/ullu`, `sól -> sól/sólu`, `borg -> borgu`, `hurð -> hurðu`).
   - `noun.o2.f` also holds `alin -> alnar` (syncope) and `jǫrð -> jarðar` (breaking alternation).
   - `noun.i.f` also holds `kind -> kindir/kindr`, `ær -> á`, `hvǫnn -> hvannar`, and `verǫld -> veraldar`.
   - `noun.a.m` (30 `gen_err`) holds consonant-final masculine lemmas without `-r` after `-rl`, `-rs`, `-ls`, `-fn`, `-gn`, `-x` (`jarl`, `karl`, `ars`, `hals`, `lax`, `fugl`).
6. **Weak feminine `on`-/`jon`-stems (`noun.on.f` 40 diff, 3,062/3,232 = 94.74%; `noun.jon.f` 14 diff, 548/576 = 95.14%)**:
   - In `noun.on.f`, 35 of 40 diffs are Gen Pl `-na`/`-a` lexical variation (`sina`, `opna`, `stjarna`, `duna`, `þoka`), `sunna` (`sunnna` typo in Wiktionary), `trúa` (`trú`/`trúu`), and suppletive `kona -> kvenna`.
   - In `noun.jon.f`, all 14 diffs are Gen Pl `-na` after velars (`fylgja -> fylgna`, `hringja -> hringna`, `kirkja -> kirkna`, `hyggja -> hyggna`, `bylgja -> bylgna`, `bryggja -> bryggna`, `drykkja -> drykkna`).
7. **Syncope and stem-vowel alternations in `noun.a-ll.m` (21 diff, 600/800 = 75.00%), `noun.a-nn.m` (6 diff, 300/352 = 85.23%), and `noun.a-ss.m` (2 diff, 88/112 = 78.57%)**:
   - `non.syncope-il*` and `non.syncope-in*` fix regular `-ill` and `-inn` disyllables while preserving Acc Def Sg `-ilinn`/`-ininn`. Remaining diffs are `-ull`/`-unn`/`-ann`/`-all` (`bagall -> bagli`, `vingull -> vingli`, `rǫðull -> rǫðli`, `djǫfull -> djǫfli`, `jǫtunn -> jǫtni`, `aptann -> aptni`, `þjóðann -> þjóðni`), `ketill` (`katli`), `arinn` (`ǫrnum`), `lykill` (`lukli`/`lykli`), and `trefill` (Wiktionary suffix-only cell `um`).
   - `noun.a-ss.m`'s 2 diffs are `rass` and `sess` keeping geminate `-ss` in Acc Sg (`rass`/`sess`, not `ras`/`ses`).
8. **Masculine `a`-/`i`-/`ja`-/`wa`-stem and neuter `a`-/`an`-/`ja`-stem variants**:
   - `noun.a.m` (76 diff, 30 `gen_err`, 5,551/6,112 = 90.82%): vowel-final Dat Sg optional `-i` (`mór -> mó/mói`, `hár -> há/hái`), root i-umlaut in Dat Sg (`dagr -> degi`), and syncope. (On Zoëga's `(-s, -ar), m.` subset excluding `-ll`/`-nn`/`-ss`, accuracy is 1,226/1,248 = 98.24%.)
   - `noun.a.n` (45 diff, 3,722/3,968 = 93.80%): Gen Sg `-z` dental doublets (`beits`/`beiz`, `vatns`/`vaz`), `-x` stems (`ax`, `fax`, `sax`), vowel-final Dat Sg (`tré`, `tá`), and Wiktionary macron spelling (`līk`).
   - `noun.an.m` (46 diff, 2 `gen_err`, 2,580/2,848 = 90.59%): polysyllabic unstressed `a` before `u` (`keisari -> keisarum`), lexical plurals (`gumi -> gumnar`, `uxi -> yxn`), `-j-` retention (`vili -> vilja`, `íkorni -> íkornium`), and contracted `ái`/`pái`.
   - `noun.an.n` (2 diff, 152/160 = 95.00%): `síma -> síma` (Gen Pl) and unexpanded Wiktionary template `kvernarauga -> {{{2}}}u`.
   - `noun.i1.m` (18 diff, 3 `gen_err`, 362/432 = 83.80%), `noun.i2.m` (29 diff, 1 `gen_err`, 612/752 = 81.38%), `noun.i3.m` (10 diff, 121/160 = 75.62%): unpredictable velar/labial `-j-` before `a`/`u` (`drengr -> drengja`, `elgr -> elgja`, `serkr -> serkja`, `drykkr -> drykkjar`, `hryggr -> hryggjar`, `leggr -> leggjar`, `vefr -> vefjar`, `bǿr -> bǿjar`/`bjár`), Gen Sg `-ar`/`-s` doublets (`sauðr`, `tírr`, `strengr`, `bekkr`, `veggr`, `belgr`, `hlekkr`), unassimilated Nom Sg (`alr`, `valr`, `vinr`), and vowel-final contraction (`hár -> hánum`).
   - `noun.ja.m` (12 diff, 4 `gen_err`, 448/544 = 82.35%): `eyrir` and its compounds keep plural `aurar` (not `eyrar`); `gen_err` covers `herr`, `niðr`, and compounds.
   - `noun.ja.n` (14 diff, 846/912 = 92.76%): 13 velar stems insert `-j-` in Dat/Gen Pl (`ríki -> ríkja`, `yrki -> yrkja`, `merki -> merkja`, `fylki -> fylkja`, `stykki -> stykkja`, `gengi -> gengja`, `byrgi -> byrgja`); 1 is Wiktionary spelling `abbindi`/`afbindi`.
   - `noun.jo-short.f` (11 diff, 161/208 = 77.40%) and `noun.jo.f` (7 diff, 274/336 = 81.55%): optional `-ju` Dat Sg doublets (`fit`, `il`, `vin`, `fles`, `skel`, `dys`), `ey -> eyna`, `mær`/`mey`, `brúðr`/`hildr`/`unnr` Pl `-ir`, `gýgr`/`ylgr` `-j-` Gen Sg, and `guðr -> gunni`.
   - `noun.wa.m` (8 diff, 201/240 = 83.75%): `-v-` retention in `sjóvar`/`snjóvar`/`sævar`, `már -> máum`, `hjǫrr`/`spǫrr` Gen Sg doublets, and `týr`/`ýr` Def Gen Sg without `-in-`.
   - `noun.in.f` (2 diff, 134/144 = 93.06%): `fiski -> fiskjar` (Gen Sg) and `gørsemi` (Def Pl `gørsemarnar`).
   - `noun.i-an.f` (6 diff, 499/528 = 94.51%): 3 entries with u-umlauted Nom/Acc/Dat Sg in Wiktionary (`tapan -> tǫpun`, `þjónan -> þjónun`, `þarfnan -> þǫrfnun`), `bǫlvan -> bǫlunum`, `þjónkan -> þjónkanum`, and Wiktionary typo `vantemprununm`.
   - `noun.o-ing.f` (1 diff, 430/432 = 99.54%): Wiktionary typo `yfirdróttning` putting definite `yfirdróttningunni` in the indefinite dative singular cell.
9. **Strong verbs (`verb.st`, 113 diff + 1 defect, 6,924/7,920 = 87.42%)**:
   - Past-subjunctive i-umlaut (`~i`) cut `SlotDiffs` from `2,208` to `1,116` and raised exact matches from `3` to `21` of `135`.
   - **Remaining diffs are primarily two groups**: (a) **present indicative singular i-umlaut** (`gala -> gel`, `aka -> ek`, `fara -> fer`, `baka -> bek`; 77-78 entries affected in 2sg/3sg, 70 in 1sg), and (b) **2sg past indicative dental assimilation** (`eta -> ázt`, `geta -> gazt`, `meta -> mazt`, `brenna -> brant`; 68 entries affected in mediopassive).
   - **Status with `wurda-lexicon` overrides**: `wurda-lexicon-builder` emits per-entry overrides for Wiktionary `non-conj-table` `1i` (present indicative singular i-umlaut), `3i` (past subjunctive i-umlaut, covering any exceptions beyond Morphology's `~i` rule), and `2t`/`2s` (2sg past dental assimilation), and additionally stores exact Wiktionary table cells in built packs. Standalone Morphology generation without overrides retains these gaps because `PrincipalParts` holds 4 wire-compatible stems.
10. **Short weak class 1 verbs (`verb.wk.1.short`, 73 diff, 4,470/4,649 = 96.15%)**:
    - Past-subjunctive i-umlaut (`~i`) cut `SlotDiffs` from `1,565` to `750` and raised exact matches from `1` to `14` of `87`.
    - **Remaining diffs**: (a) **mediopassive past participle** (73/73 entries) where Wiktionary prints `fluzk`, `berzk`, `sezk`, `spyrzk` vs Morphology `flutzk`, `barzk`, `setzk`, `spurzk` (reflecting root-vowel alternation / dental cluster simplification `-tzk -> -zk`), (b) **active past participle doublets** (47/87 entries) where Wiktionary lists `-inn`/`-iðr` alongside `-ðr`/`-dr`/`-tr` (`leggja -> laginn, lagiðr, lagðr`, `skilja -> skildr, skilinn, skiliðr`, `vekja -> vakinn, vakiðr, vaktr`), and (c) **23 entries** with past-subjunctive i-umlaut or stem alternations beyond the generic `~i` rule. **Covered in built packs** by `non-conj-table` overrides and Wiktionary-table-leads; standalone Morphology remains a known gap.
11. **Long weak class 1 verbs (`verb.wk.1.long` 44 diff, 6,880/7,020 = 98.01%; `verb.wk.1.long.j` 7 diff, 2,093/2,100 = 99.67%; `verb.wk.1.long.v` 4 diff, 295/300 = 98.33%)**:
    - Splitting palatal `-j-` and labial `-v-` stems cut `verb.wk.1.long` `SlotDiffs` from `817` to `200`, and all three classes now pass the 98% cell accuracy gate.
    - Remaining diffs are concentrated in **mediopassive past participle** (`32` in `long`, `6` in `long.j`, `2` in `long.v`: geminate simplification `hitzk`/`hittzk`, `kyszk`/`kysszk`, `greizk`/`greiðzk`, `feszk`/`festzk`, `bygzk`/`byggzk`, `trygzk`/`tryggzk`, `sótzk`/`sǿkzk`, `orzk`/`yrkzk`, `þrøngsk`/`þrøngzk`) and **2sg imperative mediopassive** (`28` in `long`, `1` in `long.j`, `3` in `long.v`: `brennsk`/`brensk`, `kennsk`/`kensk`, `hryggsk`/`hrygsk`), plus `gera` (`gerða` vs `gørða`).
12. **Weak class 2 verbs (`verb.wk.2` 12 diff, 6 `gen_err`, 7,878/7,980 = 98.72%; `verb.wk.2.j` 2 diff, 420/420 = 100.00%)**:
    - Almost all diffs (`11` of `12` in `verb.wk.2` and `2` of `2` in `verb.wk.2.j`) are active-only verbs where Wiktionary omits mediopassive (`-sk`) cells (for example `meina`, `mygla`, `blána`, `stétta`, `byrja`, `þefja`).
    - The 1 lexical diff is `signa`/`segna`.
    - The 6 `gen_err` entries in `verb.wk.2` are contracted `-á` verbs (`fá`, `þrá`, `spá`, and compounds).
13. **Adjective subclasses (`non-decl-cell` and `form-of` audits)**:
    - **`adj.a (-ligr)`**: 28 of 30 `non-decl-cell` entries match 100.00%; the remaining 2 (`144/2,160` cells) are Wiktionary source typos (`karlmannligr -> karlmaðrligr`, `varligr -> varligrr`). `form-of`: 11/11 (100.00%).
    - **`adj.al (-all)`**: `non-decl-cell` matches `504/504` (100.00%); the 5 `form-of` misses (`58/63 = 92.06%`) are suppletive comparative/superlative forms of `gamall` (`ellri`, `ellztr`, `ellra`, `ellrum`).
    - **`adj.a (-ðr/-dr/-tr)`**: `non-decl-cell` matches `6,841/7,128` (95.97%), `form-of` `339/362` (93.65%). Dental `-t` assimilation resolves `kaldr -> kalt`, `harðr -> hart`, `dauðr -> dautt`, `góðr -> gótt`. Remaining diffs include irregular `saðr` (inflects like `sannr`: `sǫnn`, `sannan`, `sannir`), `ja`-stem `miðr` (`miðja`), `góðr` doublet `gott`, and syncopating `vitr` (`vitrum`).
    - **`adj.ad (-aðr)`**: `non-decl-cell` matches `967/1,008` (95.93%), `form-of` `8/8` (100.00%). Remaining 41 cells come from `-vaðr` `v`-loss before rounded `u` (e.g. `ǫlvaðr -> ǫluð`, `ǫluðum` instead of `ǫlvuð`, `ǫlvuðum`).
    - **`adj.a (long vowel)`** (`non-decl-cell` `210/1,368 = 15.35%`, `form-of` `62/150 = 41.33%`): these adjectives are predominantly `wa`-stems (`hár -> hávan/háva/hávum/hárri`, `frær -> fræva`) or contracted vowel-final stems (`fár -> fæstan`, `hám`) that retain `-v-` or geminate `-rr-` where plain `adj.a` drops them. **Known gap**: Wiktionary-table-leads supplies these exact forms in built packs; no bare generated table is emitted for this group without a Wiktionary table.
    - **`adj.a (plain)`** (`non-decl-cell` `9,295/10,944 = 84.93%`, `form-of` `592/838 = 70.64%`): mixes geminate `-rr` stems (`þurr -> þurran/þurr`, not `þuran/þur`), `-r`-less consonant clusters (`argr -> art`, `margr -> mart`), disyllabic syncope (`heilagr -> helga`, `annarr -> annan/aðrar`), suppletive comparatives (`margr -> fleiri`), and `gg`/`g` dental assimilation (`tryggr -> trygt`). **Known gap**: no bare generated table is emitted without a Wiktionary table.
    - **`adj.ig (-igr)`** (`non-decl-cell` `220/432 = 50.93%`, `form-of` `8/16 = 50.00%`): the `non-report` classifier routes monosyllabic `-igr` stems with diphthong `ei` (notably `feigr`, `deigr`) into `adj.ig`, stripping the vowel (`feigr -> fegan` instead of `feigan`, `deigr -> degan`), which drives the apparent 50.93% score. Even for true disyllabic `-igr` adjectives, syncope vs non-syncope varies across entries, so `adj.ig` is **not** enabled without a Wiktionary table.
    - **`adj.in (-inn)`** (`non-decl-cell` `1,784/2,232 = 79.93%`, `form-of` `50/105 = 47.62%`): the `non-report` classifier routes monosyllabic `-inn` / `-einn` stems (`einn -> eina/einum/eitt`, `meinn -> meina`) into `adj.in`, stripping `i` (`einn -> ena/enum/eit`), and true disyllabic `-inn` words vary between syncopated and unsyncopated forms. Disabled without a Wiktionary table.
    - **`adj.ug (-ugr)`** (`non-decl-cell` `834/1,152 = 72.40%`, `form-of` `32/32 = 100.00%`): Wiktionary keeps `-u-` unsyncopated in several `-ugr` adjectives (`ferðugr -> ferðugan/ferðuga/ferðugum`, not `ferðgan`), so `adj.ug` is disabled without a Wiktionary table.
