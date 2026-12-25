# Proto-Germanic Wiktionary Sample Fixture

`gem-pro-samples.jsonl` contains 49 Proto-Germanic entries sliced from the pinned Wiktextract extract (`gem-pro-2026-10-01.jsonl`, SHA-256 `6c077b266f5f9525e77803862c851be1493984c8f1e4d662a0ad767f9a42e236`). Each line preserves the extract fields used by the comparison oracle (`word`, `pos`, `original_title` / `etymology_number` when present, `head_templates`, `inflection_templates`, and `forms`) verbatim without modification, with unrelated or large prose fields (`senses`, `categories`, `etymology_text`, `descendants`, `sounds`) omitted to keep the repository test fixture compact.

`gem-pro-names.jsonl` contains the 72 verbatim Proto-Germanic given-name entries with two-element `compound`, `com`, or `af` etymologies sliced from the same pinned extract. `accepted-name-differences.toml` lists any accepted differences between generated paradigms and Wiktionary's declension tables.

`ofs-tables.jsonl` contains the 149 regular Old Frisian noun and verb tables of the Wiktextract extract of 2026-12-25 (SHA-256 of the JSONL file `296ff8058a71bbd10a86d84b34eed8865d72a9722b95825b6dfc6a144572ebff`), with every cell under its Universal Dependencies slot. Verb cells are read by their position in the table, because Wiktextract does not tag mood.

## Attribution and License

- **Source data**: English Wiktionary contributors via Wiktextract (`kaikki.org`), dump `2026-10-01` (Old Frisian: extract of 2026-12-25).
- **License**: Creative Commons Attribution-ShareAlike 4.0 International (`CC BY-SA 4.0`).
