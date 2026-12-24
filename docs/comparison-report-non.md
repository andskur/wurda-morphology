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
