# Proto-Germanic Wiktionary Sample Fixture

`gem-pro-samples.jsonl` contains 49 Proto-Germanic entries sliced from the pinned Wiktextract extract (`gem-pro-2026-10-01.jsonl`, SHA-256 `6c077b266f5f9525e77803862c851be1493984c8f1e4d662a0ad767f9a42e236`). Each line preserves the extract fields used by the comparison oracle (`word`, `pos`, `head_templates`, `inflection_templates`, `categories` when present, and `forms`) verbatim without modification, with unrelated prose fields (`senses`, `etymology_text`, `descendants`, `sounds`) omitted to keep the repository test fixture compact.

## Attribution and License

- **Source data**: English Wiktionary contributors via Wiktextract (`kaikki.org`), dump `2026-10-01`.
- **License**: Creative Commons Attribution-ShareAlike 4.0 International (`CC BY-SA 4.0`).
