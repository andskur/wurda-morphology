# Old Norse Wiktionary Comparison Report

This report compares the compiled `non` morphology tables in `data/non/` against the pinned English Wiktionary Old Norse extract (`kaikki.org-dictionary-OldNorse-2026-10-30.jsonl.gz`, SHA-256 `ac9074feab199424c751c42ad6fa7725fff513d1e6deafa67fb8f91fd0b959ea`, 11,403 JSONL records).

Reproduce with:

```sh
cargo run --all-features --example wiktionary_non_report -- <path-to-uncompressed-extract.jsonl>
```

Table pack version: `2026.12.7` (wire format `WURDATP\0` 1.2; `minor == 0` and `minor == 1` packs remain readable with `runic_text: None`). `data/non/accepted.toml` stays empty until a human reviewer signs off on individual entries; every remaining difference group is documented below.

## Summary By Class

| Class | Total | Exact | Diff | GenErr | Defect | Override | SlotDiffs |
|---|---:|---:|---:|---:|---:|---:|---:|
| `noun.a-ll.m` | 50 | 29 | 21 | 0 | 0 | 0 | 200 |
| `noun.a-nn.m` | 22 | 16 | 6 | 0 | 0 | 0 | 52 |
| `noun.a-ss.m` | 7 | 5 | 2 | 0 | 0 | 0 | 24 |
| `noun.a.m` | 427 | 306 | 76 | 30 | 15 | 0 | 561 |
| `noun.a.n` | 272 | 203 | 45 | 0 | 24 | 0 | 264 |
| `noun.an.m` | 194 | 132 | 46 | 2 | 14 | 0 | 268 |
| `noun.an.n` | 11 | 8 | 2 | 0 | 1 | 0 | 8 |
| `noun.c.f` | 34 | 3 | 27 | 0 | 4 | 0 | 205 |
| `noun.c1.m` | 29 | 0 | 0 | 0 | 0 | 29 | 0 |
| `noun.c2.m` | 5 | 0 | 0 | 0 | 0 | 5 | 0 |
| `noun.i.f` | 130 | 63 | 65 | 0 | 2 | 0 | 323 |
| `noun.i1.m` | 36 | 9 | 18 | 3 | 6 | 0 | 70 |
| `noun.i2.m` | 48 | 18 | 29 | 1 | 0 | 0 | 140 |
| `noun.i3.m` | 12 | 0 | 10 | 0 | 2 | 0 | 39 |
| `noun.in.f` | 19 | 15 | 2 | 0 | 2 | 0 | 10 |
| `noun.ja-short.n` | 23 | 22 | 0 | 0 | 1 | 0 | 0 |
| `noun.ja.m` | 50 | 22 | 12 | 4 | 12 | 0 | 96 |
| `noun.ja.n` | 67 | 43 | 14 | 0 | 10 | 0 | 66 |
| `noun.jo-short.f` | 13 | 2 | 11 | 0 | 0 | 0 | 47 |
| `noun.jo.f` | 22 | 14 | 7 | 0 | 1 | 0 | 62 |
| `noun.jon.f` | 37 | 22 | 14 | 0 | 1 | 0 | 28 |
| `noun.nd.m` | 20 | 4 | 15 | 0 | 1 | 0 | 34 |
| `noun.o.f` | 87 | 26 | 60 | 0 | 1 | 0 | 302 |
| `noun.o2.f` | 39 | 8 | 31 | 0 | 0 | 0 | 226 |
| `noun.on.f` | 212 | 162 | 40 | 0 | 10 | 0 | 170 |
| `noun.r.f` | 6 | 0 | 0 | 0 | 0 | 6 | 0 |
| `noun.r.m` | 2 | 0 | 0 | 0 | 0 | 2 | 0 |
| `noun.u.m` | 92 | 17 | 65 | 6 | 4 | 0 | 447 |
| `noun.wa.m` | 15 | 7 | 8 | 0 | 0 | 0 | 42 |
| `noun.wa.n` | 11 | 9 | 2 | 0 | 0 | 0 | 4 |
| `noun.wo.f` | 5 | 5 | 0 | 0 | 0 | 0 | 0 |
| `noun.won.f` | 2 | 2 | 0 | 0 | 0 | 0 | 0 |
| `verb.st` | 135 | 3 | 131 | 0 | 1 | 0 | 2208 |
| `verb.wk.1.long` | 162 | 62 | 96 | 0 | 4 | 0 | 817 |
| `verb.wk.1.short` | 87 | 1 | 86 | 0 | 0 | 0 | 1565 |
| `verb.wk.2` | 152 | 124 | 13 | 6 | 9 | 0 | 356 |
| `verb.wk.2.j` | 10 | 6 | 2 | 0 | 2 | 0 | 60 |

Skipped entries outside single-template comparison:
- 27 nouns with multiple declension templates
- 3,220 noun records with no declension template (mostly form-of records)
- 18 verbs with multiple conjugation templates
- 2,504 verb records with no conjugation template (mostly form-of records)
- 16 strong verbs missing one or more of the 4 principal part args
- 4 single-entry edge templates (`non-conj-strong/ala`, `non-conj-weak1-short-i`, `non-decl-f-i`, `non-decl-f-on` on verb POS)

## Adjective Form-Of Audit

- Total adjective `form-of` records in extract: `1,094`
- Pairs checked against `adj.a` (base lemma ends in `-r` and appears as a headword): `1,417` (skipped non-`-r` or missing base lemma: `580`)
- Matched generated `adj.a` form: `1,009`
- Unmatched: `408`

Unmatched adjective forms fall into well-known stem-rule subclasses that are not yet generated from bare `adj.a` (known gap pending curated/Wiktionary overrides in `wurda-lexicon-builder`):
- Neuter singular `-t` assimilation after `-ð`/`-d`/`-g` (`harðr -> hart`, `kaldr -> kalt`, `gildr -> gilt`, `argr -> art`, `margr -> mart`, `miðr -> mitt`, `vindr -> vint`).
- `ja`-stem adjectives inserting `-j-` before `a`/`u` (`miðr -> miðja`).
- Vowel syncope in disyllabic adjectives (`gamall -> gamla`, `heilagr -> helga`) and doubled `-n`/`-l`/`-r` assimilation.

## Difference Groups Explained

Every remaining mismatch group below is left visible rather than silenced in `accepted.toml`.

1. **Irregular and umlauted noun stems (`noun.c1.m`, `noun.c2.m`, `noun.r.m`, `noun.r.f`)**: 42 entries (`maðr`, `fótr`, `bróðir`, `dóttir`, etc.) are declared `full_override` and require complete per-entry paradigms from curated lexicon overrides or future Wiktionary override import. Until `wurda-lexicon-builder` supplies those overrides, these classes cannot generate forms on their own.
2. **Feminine consonant stems (`noun.c.f`, 27 diff)**: root-vowel i-umlaut in Nom/Acc plural and sometimes Gen singular (`bók -> bǿkr`, `hnot -> hnetr`, `nótt -> nætr`, `rót -> rœtr`, `lús -> lýss`), plus hiatus contraction on vowel-final monosyllables (`á`, `ló`, `tá`, `kýr`). **Known gap**: `wurda-lexicon-builder` does not yet emit per-entry overrides from Wiktionary's stem arguments (`1`, `2`, `3`); this is tracked for follow-up work in the lexicon builder.
3. **Masculine `u`-stems (`noun.u.m`, 65 diff, 6 gen_err)**: require three distinct stems (unumlauted `a` in Gen Sg `vallar`/`fjarðar`, i-umlaut in Dat Sg and Nom Pl `bǿgi`/`þræði`/`syni`, u-umlaut in Nom/Acc Sg and Acc Pl `vǫllr`/`fjǫrðr`). **Known gap**: `wurda-lexicon-builder` does not yet emit per-entry overrides from Wiktionary's stem arguments or explicit forms; this is tracked for follow-up work in the lexicon builder.
4. **Masculine `nd`-stems (`noun.nd.m`, 15 diff)**: `non.i-umlaut-*` handles Nom/Acc Pl (`gangendr`, `bǿndr`), leaving Dat Pl `-ǫndum`/`-undum` (`gǫngundum`, `búǫndum`, `dómǫndum`, `fǫrundum`) because `a -> ǫ`/`u` occurs inside the `-and-` suffix rather than across the root junction.
5. **Vowel-final stems and optional `-u` dative in `noun.o.f`, `noun.o2.f`, `noun.i.f`**:
   - Monosyllabic vowel-final stems contract the attached article (`á + ina -> ána`, `ló + ina -> lóna`, `kví + ina -> kvína`, `spá + ina -> spána`).
   - Many feminine `ō`- and `i`-stems list optional `-u` in Dat Sg (`mold/moldu`, `ull/ullu`, `sól/sólu`, `borg/borgu`, `hurð/hurðu`).
   - `noun.a.m` (30 gen_err) holds consonant-final masculine lemmas without `-r` after `-rl`, `-rs`, `-ls`, `-fn`, `-gn`, `-x` (`jarl`, `karl`, `ars`, `hals`, `lax`, `fugl`).
6. **Weak feminine `on`-/`jon`-stems (`noun.on.f` 40 diff, `noun.jon.f` 14 diff)**:
   - `non.nn-na-gen-pl` handles `nn+na -> nna` (`kvinna`, `brenna`, `kanna`). Remaining Gen Pl diffs are single-`n` stems (`sina/sinna`, `duna/dunna`, `opna`) where Wiktionary varies between `-a` and `-na`, plus `jon`-stems after velars (`fylgja -> fylgna`, `kirkja -> kirkna`).
   - `kona` has suppletive Gen Pl `kvenna`.
7. **Syncope and stem-vowel alternations in `noun.a-ll.m` (21 diff) and `noun.a-nn.m` (6 diff)**:
   - `non.syncope-il*` and `non.syncope-in*` fix regular `-ill` and `-inn` disyllables while preserving Acc Def Sg `-ilinn`/`-ininn`. Remaining diffs are `-ull`/`-unn`/`-ann` (`jǫtunn -> jǫtni`, `aptann -> aptni`) and `ketill` (`katli`/`kǫtlum`). **Known gap**: per-entry overrides from Wiktionary's stem arguments are not yet implemented in `wurda-lexicon-builder`.
8. **Masculine `a`-stem / `i`-stem / `wa`-stem variants**:
   - `noun.a.m` (76 diff): vowel-final Dat Sg optional `-i` (`mó`/`mói`, `há`/`hái`), root i-umlaut in Dat Sg (`dagr -> degi`), and syncope.
   - `noun.i1.m` / `noun.i2.m` / `noun.i3.m`: velar stems with `-j-` before `a`/`u` (`drengr -> drengja`, `drykkr -> drykkjar`), `sauðr`/`tírr` Gen Sg `-ar`/`-s` doublets, and `vinr`/`alr`/`valr` unassimilated Nom Sg.
   - `noun.wa.m` (8 diff) / `noun.wa.n` (2 diff): `-v-` retention in `sjóvar`/`snjóvar`/`sævar`/`frævum`/`hrævum`.
9. **Polysyllabic unstressed `a` before `u`**: `non.u-umlaut-a` currently rounds short `a` before `@C* + @C* u` (needed for `lǫndum`, `ǫrmum`, `sǫgu`, `kǫllum`). In polysyllabic loans/derivatives such as `keisari` (`keisarum`) and `skipan` (`skipunum`), Wiktionary keeps `a` or raises to `u` rather than `ǫ`.
10. **Strong verbs (`verb.st`, 131 diff) and short weak class 1 verbs (`verb.wk.1.short`, 86 diff)**:
    - Keeping `PrincipalParts` at 4 stems (wire-compatible with existing crates) means past subjunctive i-umlaut (`bæra`, `ræka`, `flytta`, `berða`, `legða`, `spyrða`, `vekða`, `venda`) and present indicative singular i-umlaut (`ek`, `fer`, `gel`, `bek`) are not derived automatically from the 4 stems alone. **Known gap**: `wurda-lexicon-builder` does not yet emit per-entry overrides from Wiktionary's `1i`/`3i` template arguments; this is tracked for follow-up work in the lexicon builder.
    - 1sg past indicative mediopassive (`bǫ́rumk`, `tǫldumk`) already uses `past_plur` directly.
    - Dental assimilation in 2sg past (`eta -> ázt`, `geta -> gazt`, `meta -> mazt`) is also a **known gap**: `wurda-lexicon-builder` does not yet emit per-entry overrides from Wiktionary's `2t`/`2s` template arguments.
11. **Long weak class 1 verbs (`verb.wk.1.long`, 96 diff)**:
    - 41 of 96 diffs are palatal/velar verbs (`byggja`, `fylgja`, `hringja`) that retain `-j-` before `a`/`u`.
    - Remaining diffs include `hitta` (`hittzk` vs `hitzk`) and `gera` (`gørða` vs `gerða`).
12. **Weak class 2 verbs (`verb.wk.2` 13 diff, `verb.wk.2.j` 2 diff)**:
    - `verb.wk.2` matches `124` of `137` non-defective comparable entries exactly.
    - All 13 `verb.wk.2` and 2 `verb.wk.2.j` diffs are active-only verbs where Wiktionary omits mediopassive (`-sk`) forms (for example `meina`, `mygla`, `blána`, `byrja`).
    - The 6 `gen_err` entries in `verb.wk.2` are contracted `-á` verbs (`fá`, `þrá`, `spá`).
