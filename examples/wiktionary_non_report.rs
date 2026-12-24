//! Compares the compiled Old Norse morphology tables against a Wiktextract JSONL extract.

#[cfg(not(feature = "authoring"))]
fn main() {
    eprintln!("enable --all-features (or --features authoring) to run wiktionary_non_report");
    std::process::exit(1);
}

#[cfg(feature = "authoring")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::collections::{BTreeMap, BTreeSet};

    use serde_json::Value;
    use unicode_normalization::UnicodeNormalization;
    use wurda_morphology::Morphology;
    use wurda_morphology::compare::DifferenceKind;
    use wurda_morphology::generate::GenerateRequest;
    use wurda_morphology::tables::PrincipalParts;
    use wurda_morphology::tags::Gender;

    let path = std::env::args()
        .nth(1)
        .or_else(|| std::env::var("WURDA_NON_EXTRACT_PATH").ok())
        .ok_or("pass extract path as argv[1] or WURDA_NON_EXTRACT_PATH")?;
    let jsonl = std::fs::read_to_string(path)?;
    let morph = Morphology::builtin();

    #[derive(Default)]
    struct ClassStats {
        total: usize,
        exact: usize,
        diff_entries: usize,
        gen_errors: usize,
        skipped_defect: usize,
        skipped_override: usize,
        diff_by_kind: BTreeMap<DifferenceKind, usize>,
        slot_diffs: BTreeMap<String, usize>,
        examples: Vec<String>,
    }

    let mut stats: BTreeMap<String, ClassStats> = BTreeMap::new();
    let mut skipped: BTreeMap<String, usize> = BTreeMap::new();
    let mut total_lines = 0usize;
    let mut adj_form_of_records = 0usize;
    let mut adj_form_of_matched = 0usize;
    let mut adj_form_of_unmatched = 0usize;
    let mut adj_lemmas: BTreeSet<String> = BTreeSet::new();
    let mut adj_form_of_examples: Vec<String> = Vec::new();
    let mut adj_form_of_pending: Vec<(String, String, Vec<String>)> = Vec::new();

    for line in jsonl.lines() {
        if line.trim().is_empty() {
            continue;
        }
        total_lines += 1;
        let e: Value = serde_json::from_str(line)?;
        let pos = e["pos"].as_str().unwrap_or("");
        let lemma: String = e["word"].as_str().unwrap_or("").nfc().collect();
        if lemma.is_empty() {
            continue;
        }

        if pos == "adj" {
            let senses = e["senses"].as_array().map(Vec::as_slice).unwrap_or(&[]);
            let is_form_of = senses.iter().any(|s| {
                s["tags"]
                    .as_array()
                    .is_some_and(|ts| ts.iter().any(|x| x == "form-of"))
            });
            if !is_form_of {
                adj_lemmas.insert(lemma);
            } else {
                adj_form_of_records += 1;
                for s in senses {
                    let tags: Vec<String> = s["tags"]
                        .as_array()
                        .map(|a| {
                            a.iter()
                                .filter_map(Value::as_str)
                                .map(str::to_string)
                                .collect()
                        })
                        .unwrap_or_default();
                    if !tags.iter().any(|t| t == "form-of") {
                        continue;
                    }
                    if let Some(fo) = s["form_of"].as_array().and_then(|a| a.first())
                        && let Some(base) = fo["word"].as_str()
                    {
                        let base_nfc: String = base.nfc().collect();
                        adj_form_of_pending.push((lemma.clone(), base_nfc, tags));
                    }
                }
            }
            continue;
        }

        let itpls: Vec<&Value> = e["inflection_templates"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter(|t| {
                        let n = t["name"].as_str().unwrap_or("");
                        n.starts_with("non-decl-m-")
                            || n.starts_with("non-decl-n-")
                            || n.starts_with("non-decl-f-")
                            || n.starts_with("non-conj-weak")
                            || n.starts_with("non-conj-strong")
                    })
                    .collect()
            })
            .unwrap_or_default();

        if pos == "noun" {
            if itpls.is_empty() {
                *skipped.entry("noun: no decl template".into()).or_default() += 1;
                continue;
            }
            if itpls.len() != 1 {
                *skipped
                    .entry("noun: multiple templates".into())
                    .or_default() += 1;
                continue;
            }
            let tpl = itpls[0];
            let tname = tpl["name"].as_str().unwrap_or("");
            let args = tpl["args"].as_object();
            let form_arg = args
                .and_then(|a| a.get("form"))
                .and_then(Value::as_str)
                .unwrap_or("full");

            let (class_id, gender, is_override) = match tname {
                "non-decl-m-a" => {
                    if lemma.ends_with("nn") {
                        ("noun.a-nn.m", Some(Gender::Masc), false)
                    } else if lemma.ends_with("ll") {
                        ("noun.a-ll.m", Some(Gender::Masc), false)
                    } else if lemma.ends_with("ss") {
                        ("noun.a-ss.m", Some(Gender::Masc), false)
                    } else {
                        ("noun.a.m", Some(Gender::Masc), false)
                    }
                }
                "non-decl-n-a" => ("noun.a.n", Some(Gender::Neut), false),
                "non-decl-m-ja" => ("noun.ja.m", Some(Gender::Masc), false),
                "non-decl-n-ja" => {
                    if lemma.ends_with('i') {
                        ("noun.ja.n", Some(Gender::Neut), false)
                    } else {
                        ("noun.ja-short.n", Some(Gender::Neut), false)
                    }
                }
                "non-decl-m-wa" => ("noun.wa.m", Some(Gender::Masc), false),
                "non-decl-n-wa" => ("noun.wa.n", Some(Gender::Neut), false),
                "non-decl-f-o" => ("noun.o.f", Some(Gender::Fem), false),
                "non-decl-f-o2" => ("noun.o2.f", Some(Gender::Fem), false),
                "non-decl-f-jo" => {
                    if lemma.ends_with('r') {
                        ("noun.jo.f", Some(Gender::Fem), false)
                    } else {
                        ("noun.jo-short.f", Some(Gender::Fem), false)
                    }
                }
                "non-decl-f-wo" => ("noun.wo.f", Some(Gender::Fem), false),
                "non-decl-m-i1" => ("noun.i1.m", Some(Gender::Masc), false),
                "non-decl-m-i2" => ("noun.i2.m", Some(Gender::Masc), false),
                "non-decl-m-i3" => ("noun.i3.m", Some(Gender::Masc), false),
                "non-decl-f-i" => ("noun.i.f", Some(Gender::Fem), false),
                "non-decl-m-u" => ("noun.u.m", Some(Gender::Masc), false),
                "non-decl-m-an" => ("noun.an.m", Some(Gender::Masc), false),
                "non-decl-n-an" => ("noun.an.n", Some(Gender::Neut), false),
                "non-decl-f-on" => ("noun.on.f", Some(Gender::Fem), false),
                "non-decl-f-jon" => ("noun.jon.f", Some(Gender::Fem), false),
                "non-decl-f-won" => ("noun.won.f", Some(Gender::Fem), false),
                "non-decl-f-in" => ("noun.in.f", Some(Gender::Fem), false),
                "non-decl-f-c" => ("noun.c.f", Some(Gender::Fem), false),
                "non-decl-m-c1" => ("noun.c1.m", Some(Gender::Masc), true),
                "non-decl-m-c2" => ("noun.c2.m", Some(Gender::Masc), true),
                "non-decl-m-nd" => ("noun.nd.m", Some(Gender::Masc), false),
                "non-decl-m-r" => ("noun.r.m", Some(Gender::Masc), true),
                "non-decl-f-r" => ("noun.r.f", Some(Gender::Fem), true),
                other => {
                    *skipped
                        .entry(format!("noun: unmapped template {other}"))
                        .or_default() += 1;
                    continue;
                }
            };

            let st = stats.entry(class_id.to_string()).or_default();
            st.total += 1;
            if is_override {
                st.skipped_override += 1;
                continue;
            }
            if matches!(form_arg, "sing" | "plur" | "sing-indef" | "plur-indef") {
                st.skipped_defect += 1;
                continue;
            }

            let reference =
                extract_non_noun_reference(e["forms"].as_array().map(Vec::as_slice).unwrap_or(&[]));
            let req = GenerateRequest {
                language: "non",
                lemma: &lemma,
                class: class_id,
                gender,
                stems: None,
                overrides: &[],
            };
            let paradigm = match morph.generate(&req) {
                Ok(p) => p,
                Err(_) => {
                    st.gen_errors += 1;
                    if st.examples.len() < 8 {
                        st.examples.push(format!("GEN_ERR {lemma}"));
                    }
                    continue;
                }
            };
            let diffs = morph.compare(&paradigm, &reference);
            if diffs.is_empty() {
                st.exact += 1;
            } else {
                st.diff_entries += 1;
                for d in &diffs {
                    *st.diff_by_kind.entry(d.kind).or_default() += 1;
                    *st.slot_diffs.entry(d.slot.to_string()).or_default() += 1;
                }
                if st.examples.len() < 8 {
                    let first = &diffs[0];
                    st.examples.push(format!(
                        "{lemma} [{}]: wurda={:?} wikt={:?}",
                        first.slot, first.wurda_forms, first.wiktionary_forms
                    ));
                }
            }
        } else if pos == "verb" {
            if itpls.is_empty() {
                *skipped.entry("verb: no conj template".into()).or_default() += 1;
                continue;
            }
            if itpls.len() != 1 {
                *skipped
                    .entry("verb: multiple templates".into())
                    .or_default() += 1;
                continue;
            }
            let tpl = itpls[0];
            let tname = tpl["name"].as_str().unwrap_or("");
            let args = tpl["args"].as_object();
            let get_arg = |k: &str| {
                args.and_then(|a| a.get(k))
                    .and_then(Value::as_str)
                    .map(|s| s.nfc().collect::<String>())
            };
            let (class_id, pp) = match tname {
                "non-conj-weak2" => ("verb.wk.2", None),
                "non-conj-weak2-j" => ("verb.wk.2.j", None),
                "non-conj-weak1-long" => {
                    let (Some(s1), Some(s2)) = (get_arg("1"), get_arg("2")) else {
                        *skipped
                            .entry("verb: wk1-long missing args".into())
                            .or_default() += 1;
                        continue;
                    };
                    (
                        "verb.wk.1.long",
                        Some(PrincipalParts {
                            present: s1,
                            past_sing: s2.clone(),
                            past_plur: s2.clone(),
                            past_participle: s2,
                        }),
                    )
                }
                "non-conj-weak1-short" => {
                    let (Some(s1), Some(s2)) = (get_arg("1"), get_arg("2")) else {
                        *skipped
                            .entry("verb: wk1-short missing args".into())
                            .or_default() += 1;
                        continue;
                    };
                    (
                        "verb.wk.1.short",
                        Some(PrincipalParts {
                            present: s1,
                            past_sing: s2.clone(),
                            past_plur: s2.clone(),
                            past_participle: s2,
                        }),
                    )
                }
                "non-conj-strong" => {
                    let (Some(s1), Some(s2), Some(s3), Some(s4)) =
                        (get_arg("1"), get_arg("2"), get_arg("3"), get_arg("4"))
                    else {
                        *skipped
                            .entry("verb: strong missing args".into())
                            .or_default() += 1;
                        continue;
                    };
                    (
                        "verb.st",
                        Some(PrincipalParts {
                            present: s1,
                            past_sing: s2,
                            past_plur: s3,
                            past_participle: s4,
                        }),
                    )
                }
                other => {
                    *skipped
                        .entry(format!("verb: unmapped template {other}"))
                        .or_default() += 1;
                    continue;
                }
            };

            let st = stats.entry(class_id.to_string()).or_default();
            st.total += 1;
            let voice_active_only = get_arg("voice").as_deref() == Some("active");
            let personal_no = get_arg("personal").as_deref() == Some("no");
            if personal_no {
                st.skipped_defect += 1;
                continue;
            }
            let reference = extract_non_verb_reference(
                e["forms"].as_array().map(Vec::as_slice).unwrap_or(&[]),
                voice_active_only,
            );
            let req = GenerateRequest {
                language: "non",
                lemma: &lemma,
                class: class_id,
                gender: None,
                stems: pp.as_ref(),
                overrides: &[],
            };
            let paradigm = match morph.generate(&req) {
                Ok(p) => p,
                Err(_) => {
                    st.gen_errors += 1;
                    if st.examples.len() < 8 {
                        st.examples.push(format!("GEN_ERR {lemma}"));
                    }
                    continue;
                }
            };
            let diffs = morph.compare(&paradigm, &reference);
            if diffs.is_empty() {
                st.exact += 1;
            } else {
                st.diff_entries += 1;
                for d in &diffs {
                    *st.diff_by_kind.entry(d.kind).or_default() += 1;
                    *st.slot_diffs.entry(d.slot.to_string()).or_default() += 1;
                }
                if st.examples.len() < 8 {
                    let first = &diffs[0];
                    st.examples.push(format!(
                        "{lemma} [{}]: wurda={:?} wikt={:?}",
                        first.slot, first.wurda_forms, first.wiktionary_forms
                    ));
                }
            }
        }
    }

    // Audit adjective form-of records against adj.a for regular -r adjectives.
    let mut adj_checked = 0usize;
    let mut adj_skipped_non_r = 0usize;
    for (form, base, _tags) in &adj_form_of_pending {
        if !base.ends_with('r') || !adj_lemmas.contains(base) {
            adj_skipped_non_r += 1;
            continue;
        }
        if let Ok(paradigm) = morph.generate(&GenerateRequest {
            language: "non",
            lemma: base,
            class: "adj.a",
            gender: None,
            stems: None,
            overrides: &[],
        }) {
            adj_checked += 1;
            let found = paradigm
                .rows
                .iter()
                .flat_map(|r| &r.forms)
                .any(|f| f.text == *form);
            if found {
                adj_form_of_matched += 1;
            } else {
                adj_form_of_unmatched += 1;
                if adj_form_of_examples.len() < 15 {
                    adj_form_of_examples.push(format!("{form} -> {base}"));
                }
            }
        }
    }

    println!("# Old Norse Wiktionary Comparison\n");
    println!("- Total lines: {total_lines}");
    println!("- Table pack version: {}", morph.table_pack_version());
    println!("\n## By Class\n");
    println!("| Class | Total | Exact | Diff | GenErr | Defect | Override | SlotDiffs |");
    println!("|---|---:|---:|---:|---:|---:|---:|---:|");
    for (cls, st) in &stats {
        let total_sd: usize = st.diff_by_kind.values().sum();
        println!(
            "| `{cls}` | {} | {} | {} | {} | {} | {} | {} |",
            st.total,
            st.exact,
            st.diff_entries,
            st.gen_errors,
            st.skipped_defect,
            st.skipped_override,
            total_sd
        );
    }

    println!("\n## Top Mismatched Slots & Examples\n");
    for (cls, st) in &stats {
        if st.diff_entries == 0 && st.gen_errors == 0 {
            continue;
        }
        println!(
            "### `{cls}` (diff={}, gen_err={})",
            st.diff_entries, st.gen_errors
        );
        let mut svec: Vec<(&String, &usize)> = st.slot_diffs.iter().collect();
        svec.sort_by(|a, b| b.1.cmp(a.1));
        for (slot, cnt) in svec.into_iter().take(6) {
            println!("- {cnt:4} `{slot}`");
        }
        for ex in &st.examples {
            println!("  - {ex}");
        }
        println!();
    }

    println!("## Adjective Form-Of Audit");
    println!("- Form-of records: {adj_form_of_records}");
    println!(
        "- Form-of pairs checked vs `adj.a` (-r lemma in extract): {adj_checked} (skipped non-r/missing lemma: {adj_skipped_non_r})"
    );
    println!("- Matched generated form: {adj_form_of_matched}");
    println!("- Unmatched: {adj_form_of_unmatched}");
    for ex in &adj_form_of_examples {
        println!("  - {ex}");
    }

    println!("\n## Skipped");
    for (k, v) in &skipped {
        println!("- {v:4} {k}");
    }
    Ok(())
}

#[cfg(feature = "authoring")]
fn extract_non_noun_reference(
    forms: &[serde_json::Value],
) -> Vec<wurda_morphology::compare::ReferenceForm> {
    use std::collections::BTreeMap;
    use unicode_normalization::UnicodeNormalization;
    use wurda_morphology::compare::ReferenceForm;
    use wurda_morphology::tags::Slot;

    let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for fm in forms {
        let Some(text) = fm["form"].as_str() else {
            continue;
        };
        let tags: Vec<&str> = fm["tags"]
            .as_array()
            .map(|a| a.iter().filter_map(serde_json::Value::as_str).collect())
            .unwrap_or_default();
        if tags.iter().any(|t| {
            matches!(
                *t,
                "table-tags" | "inflection-template" | "class" | "alternative" | "canonical"
            )
        }) {
            continue;
        }
        let case = if tags.contains(&"nominative") {
            "Nom"
        } else if tags.contains(&"accusative") {
            "Acc"
        } else if tags.contains(&"genitive") {
            "Gen"
        } else if tags.contains(&"dative") {
            "Dat"
        } else {
            continue;
        };
        let def = if tags.contains(&"definite") {
            "Def"
        } else if tags.contains(&"indefinite") {
            "Ind"
        } else {
            continue;
        };
        let num = if tags.contains(&"singular") {
            "Sing"
        } else if tags.contains(&"plural") {
            "Plur"
        } else {
            continue;
        };
        let slot = format!("Case={case}|Definite={def}|Number={num}");
        let nfc: String = text.trim().nfc().collect();
        if nfc.is_empty() || nfc == "—" || nfc == "-" {
            continue;
        }
        let entry = map.entry(slot).or_default();
        if !entry.contains(&nfc) {
            entry.push(nfc);
        }
    }
    map.into_iter()
        .filter_map(|(k, forms)| {
            Slot::parse(&k)
                .ok()
                .map(|slot| ReferenceForm { slot, forms })
        })
        .collect()
}

#[cfg(feature = "authoring")]
fn extract_non_verb_reference(
    forms: &[serde_json::Value],
    active_only: bool,
) -> Vec<wurda_morphology::compare::ReferenceForm> {
    use std::collections::BTreeMap;
    use unicode_normalization::UnicodeNormalization;
    use wurda_morphology::compare::ReferenceForm;
    use wurda_morphology::tags::Slot;

    let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut table_idx = 0usize;
    let mut in_table = false;
    for fm in forms {
        let tags: Vec<&str> = fm["tags"]
            .as_array()
            .map(|a| a.iter().filter_map(serde_json::Value::as_str).collect())
            .unwrap_or_default();
        if tags.contains(&"table-tags") {
            table_idx += 1;
            in_table = true;
            continue;
        }
        if !in_table {
            continue;
        }
        if tags.contains(&"inflection-template") || tags.contains(&"class") {
            continue;
        }
        let is_mid = table_idx >= 2;
        if active_only && is_mid {
            continue;
        }
        let Some(text) = fm["form"].as_str() else {
            continue;
        };
        let nfc: String = text.trim().nfc().collect();
        if nfc.is_empty() || nfc == "—" || nfc == "-" {
            continue;
        }

        let slot_opt = if tags.contains(&"infinitive") {
            Some(if is_mid {
                "VerbForm=Inf|Voice=Mid"
            } else {
                "VerbForm=Inf"
            })
        } else if tags.contains(&"participle") {
            if tags.contains(&"present") {
                Some(if is_mid {
                    "Tense=Pres|VerbForm=Part|Voice=Mid"
                } else {
                    "Tense=Pres|VerbForm=Part"
                })
            } else if tags.contains(&"past") {
                Some(if is_mid {
                    "Tense=Past|VerbForm=Part|Voice=Mid"
                } else {
                    "Tense=Past|VerbForm=Part"
                })
            } else {
                None
            }
        } else {
            let mood = if tags.contains(&"indicative") {
                "Ind"
            } else if tags.contains(&"subjunctive") {
                "Sub"
            } else {
                "Imp"
            };
            let tense = if tags.contains(&"past") {
                "Past"
            } else {
                "Pres"
            };
            let num = if tags.contains(&"plural") {
                "Plur"
            } else if tags.contains(&"singular") {
                "Sing"
            } else {
                continue;
            };
            let person = if tags.contains(&"first-person") {
                "1"
            } else if tags.contains(&"second-person") {
                "2"
            } else if tags.contains(&"third-person") {
                "3"
            } else {
                continue;
            };
            let voice = if is_mid { "Mid" } else { "Act" };
            let s = format!(
                "Mood={mood}|Number={num}|Person={person}|Tense={tense}|VerbForm=Fin|Voice={voice}"
            );
            let entry = map.entry(s).or_default();
            if !entry.contains(&nfc) {
                entry.push(nfc);
            }
            continue;
        };

        if let Some(s) = slot_opt {
            let entry = map.entry(s.to_string()).or_default();
            if !entry.contains(&nfc) {
                entry.push(nfc);
            }
        }
    }

    map.into_iter()
        .filter_map(|(k, forms)| {
            Slot::parse(&k)
                .ok()
                .map(|slot| ReferenceForm { slot, forms })
        })
        .collect()
}
