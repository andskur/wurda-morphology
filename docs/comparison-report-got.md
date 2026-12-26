# Gothic Wiktionary Comparison Report

This report compares the `got` tables in `data/got/` with the English Wiktionary extract `kaikki.org-dictionary-Gothic-2026-10-30.jsonl.gz` (dump of 2026-10-01). It is written from the report of a `wurda-lexicon-build` run, where the setting `table_classes` gives each entry the first class that generates its whole Wiktionary table.

Table pack version: `2026.12.10`. `data/got/accepted.toml` is empty until a reviewer signs off single entries.

## Result

- 3,151 entries have a Wiktionary table or single listed forms. 2,960 of them have a class.
- Those classes generate 93,699 of 93,811 table cells exactly (99.88%). A noun or adjective class must match every cell. A strong or preterite-present verb may differ in two cells at most.
- 191 entries have no class. Their Wiktionary forms are kept as they are.

The endings were taken from these same tables, so agreement shows that the classes are regular and assigned well. It is not an independent check of Wiktionary.

## Cells where a class and Wiktionary differ (112)

Wiktionary's form is the one shown.

| Group | Example (class, Wiktionary) | Cells |
| --- | --- | ---: |
| Second person singular in -t: Wiktionary prints the stem consonant changed in some verbs and unchanged in others | *afstaiht*, *afstaigt*, *anadraght*, *anadrāht*, *anapaipraght*, *anapaipranht* | 71 |
| Imperative: Wiktionary keeps b or d at the end of the word | *afgif*, *afgib*, *anabiuþ*, *anabiud*, *beiþ*, *beid* | 18 |
| `iddja` and its compounds, a past tense of its own | *afariddjat*, *afariddjēs*, *afiddjat*, *afiddjēs*, *anaiddjat*, *anaiddjēs* | 17 |
| Past tense: Wiktionary keeps d at the end of the word | *gabaþ*, *gabad*, *gabaþ*, *gabad*, *usbaþ*, *usbad* | 4 |
| Single irregular forms | *(none)*, *ōgs*, *wai*, *wē* | 2 |

## Entries with a regular template but no class (70)

| Reason | Entries |
| --- | --- |
| The entry has another gender than the class | *aiwaggēli*, *akēt*, *galiugaguþ*, *gariudi*, *guþ*, *lausawaurdi* |
| Suffix entries with several tables | *-ands*, *-eis*, *-jan*, *-nds*, *-ubni*, *-ōnds* |
| Wiktionary keeps b or d at the end of the word in three cells | *afskaidan*, *bigraban*, *disskaidan*, *gaskaidan*, *graban*, *liudan*, *skaidan*, *ufgraban*, *usgraban* |
| The headword has ō or ē and the table o or e, or the other way round | *alēwabagms*, *auhjōdus*, *drōbjan*, *faurawēnjan*, *framaldrōza*, *garēhsns*, *siponeis*, *spēdists*, *spēdumists*, *ungahōbains*, *wōpjan* |
| The table has only a plural | *brōþrahans*, *bērusjōs*, *daurōns*, *gadaukans*, *hairþra*, *saliþwōs*, *sarwa*, *tōja*, *wadjabōkōs* |
| Two tables of two classes, both kept | *ahaks*, *badus*, *dal*, *fidurraginja*, *jiuht*, *luftus*, *mēkeis*, *plat*, *tweifl*, *wigadeinōm* |
| Single words with a table of their own | *ans*, *aqizi*, *daddjan*, *freis*, *gais*, *gasuljan*, *gawiss*, *iakōbus*, *laushandja*, *lustusama*, *nahts*, *niujis*, *stiur*, *sutis*, *swēs*, *taui*, *unsaltans*, *usstass*, *weitwōþs* |

*ans* has *an* in the accusative on Wiktionary, which looks like a mistake there. It is shown as Wiktionary prints it.

The other 121 entries without a class have a template of their own (*wisan*, *briggan*, *manna*, *haims*, pronouns and numerals), a table for a loanword that prints every form by hand (`got-decl-noun-loanword`), or only a comparative.

## Classes

| Class | Entries | Cells | Different cells |
| --- | ---: | ---: | ---: |
| `adj.a` | 265 | 12,720 | 0 |
| `adj.a-0` | 20 | 960 | 0 |
| `adj.a-0-st` | 6 | 144 | 0 |
| `adj.a-b` | 6 | 288 | 0 |
| `adj.a-d` | 35 | 1,680 | 0 |
| `adj.a-st` | 11 | 264 | 0 |
| `adj.a-uh` | 2 | 24 | 0 |
| `adj.i` | 22 | 1,056 | 0 |
| `adj.i-b` | 1 | 48 | 0 |
| `adj.i-d` | 1 | 48 | 0 |
| `adj.in` | 26 | 624 | 0 |
| `adj.ja` | 7 | 336 | 0 |
| `adj.ja-ei` | 20 | 960 | 0 |
| `adj.ja-st` | 3 | 72 | 0 |
| `adj.ja-uh` | 2 | 24 | 0 |
| `adj.n` | 24 | 576 | 0 |
| `adj.pp` | 17 | 408 | 0 |
| `adj.u` | 14 | 672 | 0 |
| `adj.wa` | 2 | 96 | 0 |
| `noun.a-0.m` | 6 | 55 | 0 |
| `noun.a-b.m` | 3 | 30 | 0 |
| `noun.a-b.n` | 1 | 10 | 0 |
| `noun.a-d.m` | 2 | 20 | 0 |
| `noun.a-d.n` | 6 | 55 | 0 |
| `noun.a-z.n` | 5 | 40 | 0 |
| `noun.a.m` | 88 | 870 | 0 |
| `noun.a.n` | 153 | 1,435 | 0 |
| `noun.an.f` | 4 | 25 | 0 |
| `noun.an.m` | 132 | 1,305 | 0 |
| `noun.an.n` | 8 | 80 | 0 |
| `noun.c-i.f` | 2 | 20 | 0 |
| `noun.c.f` | 6 | 55 | 0 |
| `noun.c.m` | 4 | 35 | 0 |
| `noun.i-0.f` | 14 | 140 | 0 |
| `noun.i-0.m` | 5 | 50 | 0 |
| `noun.i-b.m` | 1 | 10 | 0 |
| `noun.i-d.f` | 12 | 110 | 0 |
| `noun.i-d.m` | 11 | 110 | 0 |
| `noun.i-eins.f` | 92 | 915 | 0 |
| `noun.i-w.m` | 1 | 10 | 0 |
| `noun.i.f` | 110 | 1,080 | 0 |
| `noun.i.m` | 39 | 375 | 0 |
| `noun.in.f` | 116 | 1,015 | 0 |
| `noun.ja-ei.m` | 24 | 235 | 0 |
| `noun.ja-ei.n` | 10 | 85 | 0 |
| `noun.ja-w.n` | 2 | 15 | 0 |
| `noun.ja.m` | 4 | 40 | 0 |
| `noun.ja.n` | 59 | 565 | 0 |
| `noun.jo-w.f` | 2 | 20 | 0 |
| `noun.jo.f` | 23 | 230 | 0 |
| `noun.nd.m` | 13 | 130 | 0 |
| `noun.o.f` | 147 | 1,430 | 0 |
| `noun.on.f` | 70 | 690 | 0 |
| `noun.r.f` | 2 | 20 | 0 |
| `noun.r.m` | 3 | 30 | 0 |
| `noun.u.f` | 5 | 50 | 0 |
| `noun.u.m` | 91 | 825 | 0 |
| `noun.u.n` | 3 | 15 | 0 |
| `noun.wa.m` | 1 | 10 | 0 |
| `noun.wa.n` | 3 | 30 | 0 |
| `verb.pp` | 20 | 701 | 2 |
| `verb.st.1` | 66 | 3,372 | 19 |
| `verb.st.2` | 45 | 2,340 | 10 |
| `verb.st.3` | 87 | 4,476 | 27 |
| `verb.st.4` | 38 | 1,976 | 6 |
| `verb.st.5` | 68 | 3,536 | 12 |
| `verb.st.6` | 43 | 2,236 | 4 |
| `verb.st.7` | 84 | 4,176 | 28 |
| `verb.st.j-long` | 4 | 208 | 0 |
| `verb.st.j-short` | 15 | 780 | 4 |
| `verb.wk1-gkt` | 3 | 156 | 0 |
| `verb.wk1-gt` | 3 | 156 | 0 |
| `verb.wk1-kt` | 6 | 312 | 0 |
| `verb.wk1-long` | 341 | 17,732 | 0 |
| `verb.wk1-o` | 4 | 208 | 0 |
| `verb.wk1-short` | 106 | 5,512 | 0 |
| `verb.wk1-st` | 3 | 156 | 0 |
| `verb.wk1-ugkt` | 1 | 52 | 0 |
| `verb.wk1-w` | 11 | 572 | 0 |
| `verb.wk2` | 113 | 5,852 | 0 |
| `verb.wk3` | 68 | 3,536 | 0 |
| `verb.wk4` | 64 | 2,496 | 0 |
