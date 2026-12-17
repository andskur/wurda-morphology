# Proto-Germanic Wiktionary Comparison Report (`2026-10-01` Extract)

## Reproduction

- **Extract file**: `gem-pro-2026-10-01.jsonl` (`5764` JSONL entries)
- **SHA-256**: `6c077b266f5f9525e77803862c851be1493984c8f1e4d662a0ad767f9a42e236`
- **Table pack version**: `2026.12.7`
- **Command**:

```sh
WURDA_EXTRACT_PATH=/path/to/gem-pro-2026-10-01.jsonl \
  cargo test --release --all-features --test wiktionary_comparison_tests wiktionary_full_extract_comparison_audit -- --ignored --nocapture
```

- **CI coverage**: `wiktionary_committed_samples_verify_oracle_and_report` runs in every CI build on the committed 49-entry curated fixture [gem-pro-samples.jsonl](../tests/wiktionary/gem-pro-samples.jsonl), exercising all five `DifferenceKind` variants, Wiktextract metadata/hyphen/`-`/Verb `Tense` parsing, and deterministic Markdown report generation.

## Systematic Fixes Applied in `2026.12.7`

1. Added `gem.raise-eu` (`eu -> iu` before `@C* [iīj]`, verified 30/30 on `a`-stem nouns) to `noun.a.m`, `noun.a.n`, `noun.u.m`, `noun.u.f`, `noun.u.n`, `noun.an.m`, `noun.an.n`, `noun.r`, and `noun.z.n`, eliminating systematic `eu`/`iu` diffs such as `beudaz -> biudis`, `beuzą -> biuzis`, `keutaz -> kiutizō`, and `þeuhtēr -> þiuhtriz` (making `noun.r` 7/7 clean).
2. Added `gem.raise-e` and `gem.raise-eu` to `noun.o.f` (`swellijō -> swillijō`), `adj.u` (`kwerruz -> kwirrizô`), `adj.n` (`tehswô -> tihswiniz`, making `adj.n` 3/3 clean), and `adj.in` (`sehtô -> sihtį̄`).
3. Added `gem.raise-e-verb` to `verb.st.2` (`blewwaną -> bliwwizi`, `brewwaną`, `hnewwaną`, `hrewwaną`, `kewwaną`, `þrewwaną`).

## Summary Metrics

- **Entries compared cleanly**: `3,485` (`0` differences against Wiktionary)
- **Entries with remaining differences**: `948` (`4,410` slot differences total, `100%` accounted for below)
- **Generation errors**: `6` (`lunaz` `gender_mismatch`; `arniz`, `frēgiz`, `gafrēgiz`, `aþna-`, `glēzą` `lemma_class_mismatch`, all queued for `SF-436`)
- **Skipped / unmapped / other POS entries**: `1,325` (`affix` / `no forms` / `other POS` including `pron`/`det`/`name` / `SF-436` irregulars and dual-template entries)
- **Total**: `3,485 + 948 + 6 + 1,325 = 5,764` extract lines (`0` unaccounted entries)

## Per-Class Results (`42` Extract-Mapped Classes)

| Class | Entries | Clean | With diffs | Remaining diffs | Notes |
| --- | ---: | ---: | ---: | ---: | --- |
| `adj.a` | 562 | 0 | 562 | 2,318 | Bare `gem-adj` Cmp/Sup, legacy `-at`, plus lexical `i`-mutation / `-ōzô` |
| `adj.i` | 85 | 9 | 76 | 544 | Bare `gem-adj` Cmp/Sup plus light-stem Sievers `-j-` (`brukiz`) |
| `adj.in` | 25 | 20 | 5 | 49 | Explicit `Degree=Sup` (`aftumô`, `airizô`) and lexical stems |
| `adj.ja` | 62 | 0 | 62 | 222 | Bare `gem-adj` Cmp/Sup and legacy `-at` |
| `adj.n` | 3 | 3 | 0 | 0 | 100% clean |
| `adj.u` | 34 | 3 | 31 | 517 | Bare `gem-adj` Cmp/Sup, 5 labiovelar `w`-loss stems, 3 light Sievers stems |
| `noun.a.m` | 534 | 530 | 4 | 26 | `Auziwandilaz` (sg-only), `ehwaz` (`ehwis`), 2 lexical |
| `noun.a.n` | 428 | 419 | 9 | 55 | `blōþą`, `ferhwą`, `glasą`, etc. (`SF-436`) |
| `noun.an.m` | 278 | 260 | 18 | 145 | `Burgundijô` / `Ermunô` (sg-only) and stem alternations (`SF-436`) |
| `noun.an.n` | 13 | 10 | 3 | 28 | `hersô`, `namô` (`n`-syncope, `SF-436`) |
| `noun.i-jo.f` | 21 | 14 | 7 | 70 | Light Sievers `-j-` (`dilī`, `fuhsinī`, `mawī`, `sulī`, `warginī`, `þiwī`), `akwisī` |
| `noun.i.f` | 163 | 152 | 11 | 41 | Light Sievers `-jǫ̂` (`awiz`, `bakiz`, `buriz`) and `burþiz`/`fraburþiz` (`SF-436`) |
| `noun.i.m` | 108 | 61 | 47 | 50 | Light Sievers `-jǫ̂` (`winiz`, `akiz`, etc.) and `Alamanniz` (pl-only) |
| `noun.i.n` | 3 | 2 | 1 | 1 | `mari` (`marjǫ̂`) |
| `noun.in.f` | 53 | 53 | 0 | 0 | 100% clean |
| `noun.ja.m` | 37 | 36 | 1 | 2 | `bajaz` (`bai` / `bais`) |
| `noun.ja.n` | 97 | 95 | 2 | 2 | `ajją` (`ajis`), `mują` (`muis`) |
| `noun.o.f` | 348 | 346 | 2 | 12 | `fawiþō` (sg-only), 1 lexical |
| `noun.on.f` | 167 | 165 | 2 | 14 | `bijǭ`, `rīgǭ` (tagged `on-stem` with stem alternation, `SF-436`) |
| `noun.r` | 7 | 7 | 0 | 0 | 100% clean |
| `noun.root` | 15 | 14 | 1 | 11 | `asunz` (stem alternation `asn-`, `SF-436`) |
| `noun.root.s` | 33 | 28 | 5 | 30 | `metaþs`, `stuþs`, `tanþs`, `wrōts`, `ēbanþs` (Verner/ablaut, `SF-436`) |
| `noun.u.f` | 7 | 7 | 0 | 0 | 100% clean |
| `noun.u.m` | 104 | 102 | 2 | 12 | `grunduz`, `wintruz` (`SF-436`) |
| `noun.u.n` | 4 | 3 | 1 | 6 | `fehu` (sg-only, `SF-436`) |
| `noun.z.n` | 34 | 33 | 1 | 9 | `rekwaz` (`rekwiziz`, `SF-436`) |
| `verb.pp` | 15 | 15 | 0 | 0 | 100% clean |
| `verb.st-j.5` | 7 | 7 | 0 | 0 | 100% clean |
| `verb.st-j.6` | 18 | 18 | 0 | 0 | 100% clean |
| `verb.st-j.7` | 1 | 1 | 0 | 0 | 100% clean |
| `verb.st.1` | 100 | 98 | 2 | 8 | `uberlīþaną`, `uberstīganą` (`uber->ubir` prefix, `SF-436`) |
| `verb.st.2` | 88 | 81 | 7 | 32 | Optional `(w)` on `blau(w)` in template args (`SF-436`) |
| `verb.st.3` | 141 | 139 | 2 | 4 | `kwerraną` `(r)`, `bregdaną` (`brahst`, `SF-436`) |
| `verb.st.4` | 34 | 33 | 1 | 1 | `sweraną` (`s(w)uranaz`, `SF-436`) |
| `verb.st.5` | 51 | 50 | 1 | 34 | `fraetaną` (`frait-`/`fret-` alternating present, `SF-436`) |
| `verb.st.6` | 43 | 42 | 1 | 4 | `understandaną` (`under->undir` prefix, `SF-436`) |
| `verb.st.7` | 82 | 78 | 4 | 13 | `uberganganą` (`ubir-`), `(n)`/`(w)`/`(l)` in `bannaną`/`hawwaną`/`wallaną` |
| `verb.wk.1` | 642 | 640 | 2 | 72 | `blōdijaną` (`blōþij-`) + 1 lexical (`SF-436`) |
| `verb.wk.2` | 439 | 438 | 1 | 50 | `handulōną` (`handlō`, `SF-436`) |
| `verb.wk.3` | 78 | 77 | 1 | 28 | `sturnāną` (`sturr-` alt stem, `SF-436`) |
| `verb.wk.3-j` | 7 | 7 | 0 | 0 | 100% clean |
| `verb.wk.4` | 21 | 21 | 0 | 0 | 100% clean |

Note: The `5` classes omitted from extract comparison above are `noun.nd.m`, `noun.wa.m`, `noun.wa.n` (0 extract tags per `docs/class-census.md`), `adj.wa` (0 Wiktionary `wa-stem` tags), and `pron.full` (`Override::Full` paradigms audited separately in `tests/pronoun_tables_tests.rs`).

## Accounting of All Remaining `4,410` Differences

`data/gem-pro/accepted.toml` remains `accepted = []` until Andrew's human sign-off (`SF-426`). Every remaining difference is explicitly tracked under `SF-426` or `SF-436`:

| Category | Count | Linear Target | Resolution Path |
| --- | ---: | --- | --- |
| Bare `{{gem-adj}}` `Degree=Cmp` / `Degree=Sup` unattested in Wiktionary | 1,400 | `SF-426` | Decide whether comparator skips unattested `Degree` slots or emits `accepted.toml` / separate flag |
| Legacy `{{gem-decl-adj-a}}` lacking `-at` (`-atō` only) | 878 | `SF-426` | Decide single `adj.a`/`adj.ja`/`adj.wa` rule (`["ą", "at", "atō"]` vs `["ą", "atō"]`) |
| Sievers' Law `-j-` vs `-ij-` on light `i` / `i-jo` / `u` stems | 599 | `SF-426` | Decide light-stem rule / `hugiz` exception or `accepted.toml` / `SF-436` |
| `adj.in` `Degree=Sup` (`aftumô`, `airizô`) and lexical comparatives | 40 | `SF-426` / `SF-436` | `SF-436` headword overrides or `adj.in` superlative note |
| Per-entry stem alternations, optional parens `(w)`/`(r)`/`(n)`, defective sg/pl-only entries, `uber-`/`under-`, Verner/ablaut stems | 1,493 | `SF-436` | Populated as per-lemma `overrides.set` / `stems.set` YAML entries in `wurda-lexicon-data` |
| **Total accounted** | **4,410** | `SF-426` + `SF-436` | **0 unexplained** |
