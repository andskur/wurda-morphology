# Wurda: Morphology engine specification

- Source: https://app.notion.com/p/439a0a73ae6181d6b59ec6da7314989a
- Last edited in Notion: `2026-12-17T01:19:19.506Z`

---

Wurda Morphology engine. Specification, draft, 17 December 2026. Epic [SF-358](https://linear.app/felag/issue/SF-358), spec task [SF-344](https://linear.app/felag/issue/SF-344), name builder epic [SF-396](https://linear.app/felag/issue/SF-396). Parent: <mention url="https://app.notion.com/p/439a0a73ae618167bab3c21f86bd39cc">Wurda: high-level architecture, 17 December 2026</mention>.

# Summary

The Morphology engine inflects words, finds the entry behind an inflected form and joins name elements into names. It works from paradigm tables: for each inflection class, the endings for every slot (case and number, or person, number, tense, mood and voice) and the sound rules that apply where stem meets ending. The class, the gender and, for strong verbs, the principal parts arrive as input from the lexicon, so the engine never guesses a class from a lemma's ending, which was the weak point of the old app. Irregular words carry overrides in the lexicon data. Tags follow Universal Dependencies features, with one local feature for strong and weak adjectives. Forms are stored in the pack by the Lexicon builder; the engine still runs at run time for names and for words the pack does not hold. Every release compares the generated forms with Wiktionary's own tables, and every difference is either fixed or accepted with a written reason. v0.1 covers Proto-Germanic nouns, adjectives, verbs and pronouns. Tables are written in TOML, checked against JSON Schemas and compiled into a binary table pack inside the crate. The engine has no I/O, depends on no other Wurda crate and is deterministic. Items marked *proposed* are not yet agreed.

# Requirements

## Functional

- Generate the full paradigm of a lemma from its language, class, gender, principal parts and overrides: every slot with its tags, one or more forms per slot, empty slots marked as defective.
- Mark each form as generated or overridden, and list the junction rules that changed it.
- Analyse an inflected form into candidate lemma, class and tags, ranked, with the rules that had to be undone.
- Join two name elements into a name: compounding form of the first, class and gender from the second, nominative and full paradigm out.
- List languages, classes, slots and table versions.
- Cover every Proto-Germanic class Wiktionary uses for nouns, adjectives and verbs, plus pronouns as full tables.
- Report every difference from Wiktionary's tables, slot by slot, for the Lexicon builder.
- Add a language with tables only, no engine change.

## Non-functional

- No I/O, network, clock or randomness; no unsafe code (*proposed*); builds for `wasm32-unknown-unknown`.
- Deterministic: same input and table pack version, same output, byte for byte as JSON, on every platform.
- A paradigm under 100 µs and an analysis under 1 ms on a laptop (*proposed*).
- Engine plus built-in table pack under 150 KB gzipped as wasm (*proposed*).

# Architecture

```mermaid
flowchart LR
  subgraph Data
    TG[Tag set]
    CL[Class tables]
    JR[Junction rules]
  end
  TP[Table pack]
  TG --> TP
  CL --> TP
  JR --> TP
  subgraph Engine
    GEN[Generator]
    ANA[Analyser]
    NAM[Name compounding]
  end
  TP --> GEN
  TP --> ANA
  TP --> NAM
  LEX[Lemma, class, gender, stems, overrides from the lexicon] --> GEN
  GEN --> PAR[Paradigm]
  FORM[Inflected form] --> ANA
  ANA --> CAN[Candidate analyses]
  EL[Two name elements] --> NAM
  NAM --> GEN
```

- Data: the tag set, one table file per part of speech and language, the junction rules, the list of accepted differences from Wiktionary. Compiled into a table pack.
- Code: the table pack loader, the generator, the analyser, name compounding and the Wiktionary comparison used by the builder.
- Authoring code (TOML, schemas, compiler, comparison report writer) sits behind the `authoring` feature.

## Tag set

Universal Dependencies features, written in UD order and style, for example `Case=Dat|Number=Plur`. Wiktionary's tags in the kaikki extract map one to one.

| Feature | Values | Wiktionary tags |
| --- | --- | --- |
| Case | Nom, Voc, Acc, Gen, Dat, Ins | nominative, vocative, accusative, genitive, dative, instrumental |
| Number | Sing, Dual, Plur | singular, dual, plural |
| Gender | Masc, Fem, Neut | masculine, feminine, neuter |
| Person | 1, 2, 3 | first-person, second-person, third-person |
| Mood | Ind, Sub, Imp | indicative, subjunctive, imperative |
| Tense | Pres, Past | present, past (a finite verb form with no tense tag is present, to confirm in SF-372) |
| Voice | Act, Pass | active, passive |
| VerbForm | Fin, Inf, Part | finite forms, infinitive, participle |
| Degree | Pos, Cmp, Sup | positive, comparative, superlative |
| Strength | Strong, Weak | strong, weak; a Wurda feature, since UD has none for Germanic adjective declension |

A slot is a set of features. Slots are listed in a fixed order per part of speech, and that order is the display order everywhere.

## Classes

A class has an ID, a part of speech, the lemma ending it expects, how to get the stem from the lemma, the endings for every slot, and the junction rules it uses. Class IDs are Wurda's own; the Lexicon builder maps Wiktionary's class labels and templates to them.

| Wurda class | Wiktionary source in the extract | Stem from lemma |
| --- | --- | --- |
| `noun.a.m`, `noun.a.n` | `gem-decl-noun`, class tag a-stem, gender from `gem-noun` | strip -az (m) or -ą (n) |
| `noun.ja.m`, `noun.ja.n` | class tag ja-stem | strip -az or -ą, keep j |
| `noun.wa.m`, `noun.wa.n` | class tag wa-stem, if present | strip -az or -ą, keep w |
| `noun.o.f` | class tag ō-stem | strip -ō |
| `noun.jo.f`, `noun.i-jo.f` | class tags jō-stem, ī/jō-stem | strip -ō or -ī |
| `noun.i.m`, `noun.i.f`, `noun.i.n` | class tag i-stem | strip -iz or -i |
| `noun.u.m`, `noun.u.f`, `noun.u.n` | class tag u-stem | strip -uz or -u |
| `noun.an.m`, `noun.an.n` | class tag an-stem | strip -ô or -ō |
| `noun.on.f` | class tag ōn-stem | strip -ǭ |
| `noun.in.f` | class tag īn-stem | strip -į̄ |
| `noun.r` | class tag r-stem | strip -ēr |
| `noun.nd.m` | class tag nd-stem, if present | strip -z |
| `noun.z.n` | class tag z-stem or s-stem | strip -az |
| `noun.root` | class tag consonant-stem or root-stem | strip -z or -s |
| `adj.a`, `adj.ja`, `adj.wa` | `gem-decl-adj-a` | strip -az or -jaz |
| `adj.i`, `adj.u` | `gem-decl-adj-i`, `gem-decl-adj-u` | strip -iz or -uz |
| `adj.n`, `adj.in` | `gem-decl-adj-n`, `gem-decl-adj-in` | weak only, strip -ô |
| `verb.st.1` to `verb.st.7` | `gem-conj-st`, `class` argument (7a to 7e kept as subclass) | principal parts required |
| `verb.st-j.N` | `gem-conj-st-j`, `class` argument | principal parts required |
| `verb.wk.1` to `verb.wk.4` | `gem-conj-wk1` to `gem-conj-wk4` | strip -janą, -ōną, -ēną or -ną |
| `verb.pp` | `gem-conj-pp` | the template's three stems |
| `verb.irreg` | `gem-conj-irreg` | full override |
| `pron.full` | pronouns and determiners | full override |

The exact list of class labels and template names comes from counting them in the pinned extract (SF-369). The rows marked "if present" are kept only if the extract has them. The old app's endings are the starting point for each table; Wiktionary's tables are the check.

## Paradigm tables

One file per part of speech and language: `data/gem-pro/nouns.toml`, `adjectives.toml`, `verbs.toml`. A class lists its slots in order, each with one or more endings. More than one ending means variant forms, in a fixed order, the first one shown first.

Worked from the two Wiktionary tables already checked for this spec: the a-stem neuter (\*swerdą) and the i-stem feminine (\*hildiz).

| Slot | a-stem neuter | Example | i-stem feminine | Example |
| --- | --- | --- | --- | --- |
| Nom Sing | -ą | swerdą | -iz | hildiz |
| Nom Plur | -ō | swerdō | -īz | hildīz |
| Voc Sing | -ą | swerdą | -i | hildi |
| Voc Plur | -ō | swerdō | -īz | hildīz |
| Acc Sing | -ą | swerdą | -į | hildį |
| Acc Plur | -ō | swerdō | -inz | hildinz |
| Gen Sing | -as, -is | swerdas, swirdis | -īz | hildīz |
| Gen Plur | -ǫ̂ | swerdǫ̂ | -ijǫ̂ | hildijǫ̂ |
| Dat Sing | -ai | swerdai | -ī | hildī |
| Dat Plur | -amaz | swerdamaz | -imaz | hildimaz |
| Ins Sing | -ō | swerdō | -ī | hildī |
| Ins Plur | -amiz (old app; to check) | swerdamiz | -imiz | hildimiz |

The second genitive singular, swirdis, shows why junction rules exist: the ending -is raises the stem vowel e to i.

```toml
# data/gem-pro/nouns.toml
format_version = 1
language = "gem-pro"

[[class]]
id = "noun.a.n"
pos = "NOUN"
gender = "Neut"
lemma_ending = "ą"
stem = { strip = "ą" }
rules = ["gem.raise-e"]
source = "wiktionary:gem-decl-noun"

[class.slots]
"Case=Nom|Number=Sing" = ["ą"]
"Case=Nom|Number=Plur" = ["ō"]
"Case=Gen|Number=Sing" = ["as", "is"]
"Case=Gen|Number=Plur" = ["ǫ̂"]
"Case=Dat|Number=Plur" = ["amaz"]
# every other slot listed the same way
```

## Stems and principal parts

- Nouns, adjectives and weak verbs take the stem from the lemma by the class's `stem` rule. If the lemma does not end as the class expects, generation fails with `lemma_class_mismatch`, and the builder reports it.
- Strong verbs take four principal parts from the lexicon: present stem, past singular stem, past plural stem and past participle stem. The Lexicon builder copies them from the arguments of Wiktionary's `gem-conj-st` template (for \*beraną: ber, bar, bēr, bur). The old app guessed them from ablaut patterns; that guess is dropped.
- Preterite-present verbs take the three stems of `gem-conj-pp`.
- An entry with no class, or a class the tables lack, gets no generated forms; the builder lists it.

## Junction rules

Ordered rewrite rules applied where stem meets ending, in the same rule model as the Alphabet engine (match, left and right context, action, mode, sources), but on notation letters instead of sounds. The code is not shared, so the two crates stay independent; the model is the same so authors learn it once.

| ID | Rule | Seen in |
| --- | --- | --- |
| `gem.raise-e` | e in the stem becomes i when the next syllable has i, ī or j | swirdis beside swerdas; birizi, biridi from \*beraną |

The full list is built while porting the tables (SF-370 to SF-372); each rule needs a source and at least one Wiktionary form it explains. A rule may produce a variant instead of replacing the form, which is how swerdas and swirdis both appear.

## Overrides

Irregular words carry overrides in the lexicon data, never in the tables:

- `forms`: replace the forms of named slots.
- `add`: add a variant form to a slot.
- `defective`: mark slots as having no form, which Wiktionary writes as "-".
- `stems`: principal parts, for strong and preterite-present verbs.
- `full`: the whole paradigm, for pronouns, determiners and irregular verbs (`verb.irreg`, `pron.full`).

Every override carries its source and review status, like any other fact in the curated layer.

## Generator

For a request with language, lemma, class, gender, principal parts and overrides:

1. Check the lemma against the class's lemma ending.
2. Derive the stem, or take the principal parts.
3. For each slot in order, join stem and each ending.
4. Apply the class's junction rules, keeping the rule IDs per form.
5. Apply overrides: replace, add, mark defective, or use the full table.
6. Return the paradigm with the table pack version.

## Analyser

For an inflected form:

1. Fold nothing: the analyser works on the notation as given, after Unicode NFC. Folded matching is the Lexicon's job.
2. Find every ending, in every class of the language, that the form ends with. A reversed-suffix index is built when the table pack loads.
3. For each match, cut the ending, undo junction rules where they could have applied (i back to e), and rebuild candidate lemmas from the class's lemma ending.
4. Drop candidates with an empty or one-letter stem.
5. Rank: longer ending first, then fewer undone rules, then class order. Cap at 20.

The analyser alone guesses. The SDK first looks the form up in the pack's form index, which is exact, and uses the analyser for forms the pack does not hold, keeping only candidates whose lemma exists in the dictionary and labelling the rest as guesses.

Example: swerdamaz. The pack's form index answers directly: \*swerdą, `Case=Dat|Number=Plur`. Without the pack, the analyser finds -amaz in the a-stem classes and returns swerdą (neuter) and swerdaz (masculine), both `Case=Dat|Number=Plur`.

## Name compounding

Arrives with the name builder in MS2 (SF-406); the interface is fixed now.

- Input: a first element (lemma and its compounding stem) and a second element (lemma, class and gender).
- In v1 the compounding stem must come from the lexicon's name element data, with a source, usually the inscription where the element occurs. Deriving compounding stems by class is left for later, because it needs an expert.
- The name is the compounding stem plus the second element's lemma. Class and gender come from the second element, and the generator builds the full paradigm on the joined stem.
- Example: hlewa- (Gallehus horn) and \*gastiz (i-stem masculine) give Hlewagastiz, an i-stem masculine.
- Capitals are for display; the engine works in lower case.

## Comparison with Wiktionary

Used by the Lexicon builder on every release.

- For each entry with a Wiktionary table, compare the generated paradigm with Wiktionary's forms slot by slot, as sets of forms, after Unicode NFC.
- Wiktionary rows that are metadata (`table-tags`, `inflection-template`, `class`) are skipped; "-" means defective.
- Each difference is one of: missing in Wurda, extra in Wurda, different form, Wurda defective, Wiktionary defective.
- `data/gem-pro/accepted.toml` lists accepted differences with entry ID, slot, both forms, the reason, the reviewer and the date.
- The report groups differences by class and kind, with counts and examples. A release needs zero unexplained differences; during development the builder only warns.

# Interfaces

## Rust API

```rs
pub struct Morphology { /* immutable, Send + Sync */ }

impl Morphology {
    pub fn builtin() -> &'static Morphology;
    pub fn from_table_pack(bytes: &[u8]) -> Result<Morphology, MorphError>;
    pub fn table_pack_version(&self) -> &str;
    pub fn languages(&self) -> &[LanguageInfo];
    pub fn classes(&self, language: &str) -> Result<&[ClassInfo], MorphError>;
    pub fn generate(&self, req: &GenerateRequest) -> Result<Paradigm, MorphError>;
    pub fn analyse(&self, req: &AnalyseRequest) -> Result<Vec<Analysis>, MorphError>;
    pub fn compound_name(&self, req: &NameRequest) -> Result<NameResult, MorphError>;
    pub fn compare(&self, generated: &Paradigm, reference: &[ReferenceForm]) -> Vec<Difference>;
}

pub struct GenerateRequest<'a> {
    pub language: &'a str,                // "gem-pro"
    pub lemma: &'a str,                   // "swerdą", no asterisk
    pub class: &'a str,                   // "noun.a.n"
    pub gender: Option<Gender>,
    pub stems: Option<&'a PrincipalParts>,
    pub overrides: &'a [Override],
}

pub struct Paradigm {
    pub lemma: String,
    pub class: String,
    pub table_version: String,
    pub rows: Vec<Row>,                   // fixed slot order
}
pub struct Row { pub slot: Slot, pub forms: Vec<Form> }   // empty forms: defective
pub struct Form { pub text: String, pub origin: Origin, pub rules: Vec<String> }
pub enum Origin { Generated, Override }
pub struct Slot { pub features: Vec<(Feature, Value)> }    // displayed as "Case=Dat|Number=Plur"

pub struct AnalyseRequest<'a> { pub language: &'a str, pub form: &'a str, pub max: u8 }
pub struct Analysis { pub lemma: String, pub class: String, pub slot: Slot, pub score: u32, pub undone_rules: Vec<String> }

pub struct NameRequest<'a> { pub language: &'a str, pub first: FirstElement<'a>, pub second: SecondElement<'a> }
pub struct NameResult { pub nominative: String, pub class: String, pub gender: Gender, pub paradigm: Paradigm }

pub enum Override {
    Forms { slot: Slot, forms: Vec<String> },
    Add { slot: Slot, form: String },
    Defective { slot: Slot },
    Full { rows: Vec<Row> },
}
pub struct PrincipalParts { pub present: String, pub past_sing: String, pub past_plur: String, pub past_participle: String }
```

## File formats

- `tags.toml`: features, values, display order and the Wiktionary tag mapping.
- `data/<language>/nouns.toml`, `adjectives.toml`, `verbs.toml`: classes as above.
- `data/<language>/rules.toml`: junction rules.
- `data/<language>/accepted.toml`: accepted differences from Wiktionary.
- Each kind has a JSON Schema in `schemas/` and `format_version = 1`.
- The table pack: magic `WURDATP\0`, format major and minor, content version, SHA-256 of the payload, postcard payload (*proposed*), the same layout as the Alphabet rule pack.

## Errors

| Code | When | Data |
| --- | --- | --- |
| `unknown_language` | no tables for the language | id |
| `unknown_class` | class not in the tables | id |
| `lemma_class_mismatch` | the lemma does not end as the class expects | lemma, class, expected ending |
| `missing_stems` | strong or preterite-present verb without principal parts | lemma, class |
| `bad_override` | an override names a slot the class does not have | slot |
| `input_too_long` | over a limit below | field, limit |
| `table_pack` | bad magic, unsupported major, hash mismatch, decode failure | detail |

## Limits

| Limit | Value |
| --- | --- |
| Lemma or form | 48 characters |
| Analyses returned | default 10, at most 20 |
| Overrides per entry | 256 |

# Flows

## Forms for a data release

```mermaid
sequenceDiagram
  autonumber
  participant B as Lexicon builder
  participant M as Morphology
  participant A as Alphabet
  B->>M: generate for each entry with a class
  M-->>B: Paradigm or error
  B->>M: compare with Wiktionary forms
  M-->>B: Differences
  B->>B: Drop accepted differences, collect the rest
  B->>A: Spell every form for rune keys
  A-->>B: Renderings
  B->>B: Write forms and keys to the pack, differences to the report
```

1. The builder asks for the paradigm of every entry with a class.
2. A paradigm comes back, or an error such as `lemma_class_mismatch`, which goes to the report.
3. The builder compares each paradigm with Wiktionary's forms.
4. The differences come back.
5. Accepted differences are dropped; the rest go to the report.
6. Alphabet spells every form.
7. The renderings come back.
8. Forms and rune keys go into the pack.

## Analyse a form the pack does not hold

```mermaid
sequenceDiagram
  autonumber
  participant C as SDK
  participant L as Lexicon reader
  participant M as Morphology
  C->>L: Form index lookup
  L-->>C: No hit
  C->>M: analyse
  M-->>C: Candidate lemmas, classes, slots
  C->>L: Do these lemmas exist?
  L-->>C: Entries for some
  C->>C: Keep known ones, label the rest as guesses
```

1. The SDK looks the form up in the pack's form index.
2. Nothing is found.
3. It asks the analyser.
4. Candidates come back.
5. The SDK asks the reader which candidate lemmas exist.
6. Entries come back for some of them.
7. Known candidates are shown with their entries; the others are marked as guesses.

# Infrastructure

## Repository

```txt
wurda-morphology/
  Cargo.toml
  build.rs                    compiles data/ into the table pack
  src/
    lib.rs  tags.rs  tables.rs  rules.rs  generate.rs  analyse.rs  names.rs  compare.rs  tablepack.rs
    authoring/                TOML, schemas, compiler, report (feature "authoring")
  data/
    tags.toml
    gem-pro/nouns.toml  adjectives.toml  verbs.toml  rules.toml  accepted.toml
  schemas/
  tests/vectors/
  tests/wiktionary/           sample entries from the extract for unit tests
  benches/
```

## Delivery

- Crate `wurda-morphology` on [crates.io](http://crates.io); Andrew publishes.
- Table pack as a signed release asset from MS3, for updates without an app release.
- Dependencies: serde, postcard, unicode-normalization; toml and a JSON Schema validator only under `authoring`.

# Security

- Table packs are data; rules match letters with context and cannot run code.
- Limits are checked before work starts; the analyser's candidate count is capped.
- Fuzzing of the analyser and the table pack decoder (*proposed*).

# Testing and acceptance

| Component | Accepted when |
| --- | --- |
| Tables | Every class in the extract has a table; every file validates |
| Generator | Every Proto-Germanic entry with a class generates without error, or is listed in the report with a reason |
| Comparison | Zero unexplained differences from Wiktionary on the release extract |
| Analyser | Every generated form analyses back to its lemma, class and slot among the candidates (property test) |
| Overrides | Each override kind has unit tests, including a full pronoun table |
| Name compounding | Hlewagastiz from hlewa- and \*gastiz; every attested two-element name in the corpus rebuilt (MS2) |
| Determinism | Conformance vectors identical on Linux, macOS, Windows and wasm32 in Node |
| Budgets | Size and speed budgets hold in CI |

# Timeline

Tasks under SF-358, in order, then the name builder in MS2.

| Task | Scope | Gate |
| --- | --- | --- |
| [SF-369](https://linear.app/felag/issue/SF-369) | Tag set, table format, schemas, table pack, class census of the extract | Every class label in the extract mapped or listed |
| [SF-370](https://linear.app/felag/issue/SF-370) | Noun tables, ported from the old app | Nouns pass the comparison or have accepted differences |
| [SF-371](https://linear.app/felag/issue/SF-371) | Adjective tables, strong, weak and comparison | Same gate for adjectives |
| [SF-372](https://linear.app/felag/issue/SF-372) | Verb tables with principal parts | Same gate for verbs |
| [SF-373](https://linear.app/felag/issue/SF-373) | Pronouns and determiners as full tables in the curated layer | All pronouns from the old app present with sources |
| [SF-374](https://linear.app/felag/issue/SF-374) | Generator with overrides and junction rules | Unit tests for every override kind and rule |
| [SF-375](https://linear.app/felag/issue/SF-375) | Analyser | Property test passes |
| [SF-376](https://linear.app/felag/issue/SF-376) | Comparison with Wiktionary and the report | Report runs in CI on the extract |
| [SF-406](https://linear.app/felag/issue/SF-406) | Name compounding (MS2) | Hlewagastiz test passes |

# Sources

- Wiktionary, Proto-Germanic reconstruction pages and their inflection tables, through the [kaikki.org](http://kaikki.org) extract of the 2026-10-01 dump (pinned in the data repo).
- The ProtoGermanicDictionary app ([github.com/andskur/ProtoGermanicDictionary](http://github.com/andskur/ProtoGermanicDictionary)), `Services/Inflections`, as the starting point for the tables.
- Universal Dependencies, morphological features.
- Gallehus horn (hlewagastiz), for the name example.
- For the expert check: Ringe, From Proto-Indo-European to Proto-Germanic (2nd edition, 2017); Kroonen, Etymological Dictionary of Proto-Germanic (2013).

# Open points

- Whether Wiktionary's own forms should be stored for entries Wurda cannot generate yet, marked as imported.
- Ending variants beyond Wiktionary's, such as forms only one handbook gives.
- Deriving compounding stems by class for elements without an attested stem.
- postcard as the table pack encoding.
