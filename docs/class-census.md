# Proto-Germanic Class Census (2026-10-01 Extract)

Summary of inflection templates and class tags observed in the pinned 2026-10-01 Kaikki Proto-Germanic extract, mapped to Wurda class IDs per `docs/spec.md`.

## Inflection templates

| Wiktionary template | Count | POS breakdown | Wurda class mapping |
| --- | --- | --- | --- |
| `gem-decl-noun` | 2667 | noun 2539, name 104, suffix 23, adj 1 | `noun.*` |
| `gem-conj-wk1` | 646 | verb 643, suffix 2, noun 1 | `verb.wk.1` |
| `gem-conj-st` | 557 | verb 557 | `verb.st.1` .. `verb.st.7e` |
| `gem-conj-wk2` | 444 | verb 443, suffix 1 | `verb.wk.2` |
| `gem-decl-adj` | 325 | adj 302, det 13, suffix 8, num 2 | `adj.*` |
| `gem-conj-wk3` | 80 | verb 80 | `verb.wk.3` |
| `gem-conj-wk1-j` | 30 | verb 28, suffix 2 | `verb.wk.1-j` |
| `gem-conj-st-j` | 27 | verb 27 | `verb.st-j.5`, `verb.st-j.6`, `verb.st-j.7` |
| `gem-conj-wk4` | 23 | verb 23 | `verb.wk.4` |
| `gem-conj-pp` | 16 | verb 16 | `verb.pp` |
| `gem-conj-wk3-j` | 9 | verb 7, suffix 2 | `verb.wk.3-j` |
| `gem-conj-irreg` | 8 | verb 8 | `verb.irreg` |
| `gem-conj-wk-nosuff` | 3 | verb 3 | `verb.wk.nosuff` |
| `gem-decl-pron-hwaz` | 1 | pron 1 | `pron.full` |
| `gem-decl-num-pron` | 1 | pron 1 | `pron.full` |

## Class tag findings

- **Nouns**: `a-stem` (982 noun), `ō-stem` (350 noun), `an-stem` (296 noun), `i-stem` (280 noun), `ōn-stem` (170 noun) plus un-macroned `on-stem` (2 noun), `ja-stem` (141 noun), `u-stem` (124 noun), `īn-stem` (54 noun), `z-stem` (35 noun), `ī/jō-stem` (22 noun), `r-stem` (7 noun), and 73 nouns using `gem-decl-noun` without a `class` tag (including 14 in the consonant stem noun category, mapped to `noun.root`).
- **Conditional noun classes omitted**: `wa-stem` and `nd-stem` do not appear as class tags or stem categories in the extract (0 occurrences), so `noun.wa.m`, `noun.wa.n`, and `noun.nd.m` are omitted per `docs/spec.md`.
- **Adjectives**: `a-stem` (574), `i-stem` (86), `ja-stem` (63), `u-stem` (34), `an/īn-stem` (27), and weak-only `n-stem` (3).
- **Verbs**: strong classes `1` (749), `2` (537), `3` (222), `4` (57), `5` (57), `6` (44), `7a` (12), `7b` (7), `7c` (25), `7d` (24), `7e` (14), `7` (1); j-present subclasses `1 j-present` (30), `3 j-present` (9), `5 j-present` (7), `6 j-present` (18), `7 j-present` (2); plus 2 participial forms under `verb` POS tagged `a-stem`.
- **Data anomalies noted**: 1 noun entry (`kambijaną`) uses `gem-conj-wk1` with class tag `1`, and 2 verb entries are participles tagged `a-stem`.
