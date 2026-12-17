//! Junction rewrite rule model and structured context grammar.

use std::borrow::Cow;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use unicode_normalization::char::is_combining_mark;
use unicode_normalization::is_nfc;

/// Whether a junction rule replaces a form or adds a variant alongside it.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RuleMode {
    /// Replace the matched form with the rewritten result.
    Replace,
    /// Keep the original form and emit the rewritten form as an additional variant.
    Variant,
}

/// Rewrite action performed by a junction rule.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RuleAction {
    /// Replace the matched substring with `replace`.
    Replace {
        /// Replacement text applied when the rule fires.
        replace: String,
    },
}

/// Repetition quantifier for a structured context atom.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Quantifier {
    /// Match exactly once.
    One,
    /// Match zero or one time (`?`).
    ZeroOrOne,
    /// Match zero or more times (`*`).
    ZeroOrMore,
}

/// Parsed atom in a structured left/right junction context.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ContextAtom {
    /// Word start or end boundary (`#`).
    WordBoundary,
    /// Stem-ending junction boundary (`+`).
    JunctionBoundary,
    /// Named letter class from `[classes]` (`@Name`, `@Name?`, `@Name*`).
    Class {
        /// Declared class name.
        name: String,
        /// Repetition quantifier.
        quantifier: Quantifier,
    },
    /// Inline set of characters (`[iīj]`, `[iīj]?`, `[iīj]*`).
    Set {
        /// Characters belonging to the set.
        chars: Vec<char>,
        /// Repetition quantifier.
        quantifier: Quantifier,
    },
    /// Literal character sequence.
    Literal(String),
}

/// Parses and validates a structured junction context string.
///
/// Grammar (whitespace-separated atoms; empty string means no context constraint):
/// - `#` word boundary
/// - `+` stem-ending junction boundary
/// - `@Name`, `@Name?`, `@Name*` reference to a class in `classes`
/// - `[abc]`, `[abc]?`, `[abc]*` inline character set
/// - literal notation letters without `#`, `@`, `+`, `[`, `]`, `*`, `?`
pub fn parse_context(
    input: &str,
    classes: &BTreeMap<String, Vec<String>>,
) -> Result<Vec<ContextAtom>, String> {
    if input.is_empty() {
        return Ok(Vec::new());
    }
    if !is_nfc(input) {
        return Err(format!("context '{input}' must be Unicode NFC"));
    }

    let mut atoms = Vec::new();
    for token in input.split_whitespace() {
        if token == "#" {
            atoms.push(ContextAtom::WordBoundary);
        } else if token == "+" {
            atoms.push(ContextAtom::JunctionBoundary);
        } else if let Some(rest) = token.strip_prefix('@') {
            let (name, quantifier) = split_quantifier(rest);
            if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                return Err(format!("invalid class reference '{token}'"));
            }
            if !classes.contains_key(name) {
                return Err(format!("unknown letter class '@{name}' in context"));
            }
            atoms.push(ContextAtom::Class {
                name: name.to_string(),
                quantifier,
            });
        } else if let Some(rest) = token.strip_prefix('[') {
            let (inner, quantifier) = split_quantifier(rest);
            let Some(body) = inner.strip_suffix(']') else {
                return Err(format!("unclosed inline letter set '{token}'"));
            };
            if body.is_empty() {
                return Err(format!("empty inline letter set '{token}'"));
            }
            if body.chars().any(is_combining_mark) {
                return Err(format!(
                    "inline letter set '{token}' must not contain combining marks; use a named [classes] entry for multi-code-point letters"
                ));
            }
            let chars: Vec<char> = body.chars().collect();
            atoms.push(ContextAtom::Set { chars, quantifier });
        } else {
            if token
                .chars()
                .any(|c| matches!(c, '#' | '+' | '@' | '[' | ']' | '*' | '?'))
            {
                return Err(format!(
                    "unexpected metacharacter in literal token '{token}'"
                ));
            }
            atoms.push(ContextAtom::Literal(token.to_string()));
        }
    }
    Ok(atoms)
}

fn split_quantifier(s: &str) -> (&str, Quantifier) {
    if let Some(stem) = s.strip_suffix('*') {
        (stem, Quantifier::ZeroOrMore)
    } else if let Some(stem) = s.strip_suffix('?') {
        (stem, Quantifier::ZeroOrOne)
    } else {
        (s, Quantifier::One)
    }
}

/// Validates declared letter classes used by junction rule contexts.
pub fn validate_rule_classes(
    prefix: &str,
    classes: &BTreeMap<String, Vec<String>>,
) -> Result<(), (String, String)> {
    for (name, letters) in classes {
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return Err((
                format!("{prefix}.{name}"),
                "rule class name must be non-empty ASCII identifier".to_string(),
            ));
        }
        if letters.is_empty() {
            return Err((
                format!("{prefix}.{name}"),
                "rule class must contain at least one letter".to_string(),
            ));
        }
        for (li, letter) in letters.iter().enumerate() {
            if letter.is_empty() || !is_nfc(letter) {
                return Err((
                    format!("{prefix}.{name}[{li}]"),
                    "rule class entry must be non-empty and Unicode NFC".to_string(),
                ));
            }
        }
    }
    Ok(())
}

/// Ordered rewrite rule applied where stem meets ending.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct JunctionRule {
    /// Stable rule identifier (for example `gem.raise-e`).
    pub id: String,
    /// Optional plain-English summary of the rule.
    pub description: Option<String>,
    /// Literal substring matched by the rule.
    pub match_pattern: String,
    /// Structured left context pattern.
    pub left_context: String,
    /// Structured right context pattern.
    pub right_context: String,
    /// Rewrite action to perform when the rule matches.
    pub action: RuleAction,
    /// Whether the rule replaces the form or emits an additional variant.
    pub mode: RuleMode,
    /// Linguistic sources supporting this rule.
    pub sources: Vec<String>,
    /// At least one attested or Wiktionary form explained by this rule.
    pub examples: Vec<String>,
}

impl JunctionRule {
    /// Validates rule invariants and structured contexts, naming the offending field on failure.
    pub fn validate(
        &self,
        prefix: &str,
        classes: &BTreeMap<String, Vec<String>>,
    ) -> Result<(), (String, String)> {
        if self.id.is_empty() || !is_nfc(&self.id) {
            return Err((
                format!("{prefix}.id"),
                "rule id must be non-empty and Unicode NFC".to_string(),
            ));
        }
        if self.match_pattern.is_empty() || !is_nfc(&self.match_pattern) {
            return Err((
                format!("{prefix}.match"),
                "rule match pattern must be non-empty and Unicode NFC".to_string(),
            ));
        }
        if let Err(msg) = parse_context(&self.left_context, classes) {
            return Err((format!("{prefix}.left_context"), msg));
        }
        if let Err(msg) = parse_context(&self.right_context, classes) {
            return Err((format!("{prefix}.right_context"), msg));
        }
        let RuleAction::Replace { replace } = &self.action;
        if !is_nfc(replace) {
            return Err((
                format!("{prefix}.action.replace"),
                "rule replacement text must be Unicode NFC".to_string(),
            ));
        }
        if self.sources.is_empty() || self.sources.iter().any(String::is_empty) {
            return Err((
                format!("{prefix}.sources"),
                "rule must cite at least one non-empty source".to_string(),
            ));
        }
        if self.examples.is_empty() || self.examples.iter().any(|e| e.is_empty() || !is_nfc(e)) {
            return Err((
                format!("{prefix}.examples"),
                "rule must include at least one non-empty NFC Wiktionary example".to_string(),
            ));
        }
        Ok(())
    }

    pub(crate) fn compile(
        &self,
        classes: &BTreeMap<String, Vec<String>>,
    ) -> Result<CompiledRule, String> {
        let left_atoms = parse_context(&self.left_context, classes)?;
        let right_atoms = parse_context(&self.right_context, classes)?;
        let RuleAction::Replace { replace } = &self.action;
        Ok(CompiledRule {
            id: self.id.clone(),
            match_pattern: self.match_pattern.clone(),
            left_has_junction: left_atoms.contains(&ContextAtom::JunctionBoundary),
            right_has_junction: right_atoms.contains(&ContextAtom::JunctionBoundary),
            left_atoms,
            right_atoms,
            replace: replace.clone(),
            mode: self.mode,
        })
    }
}

/// Pre-parsed junction rule for fast allocation-free matching during generation.
#[derive(Clone, Debug)]
pub(crate) struct CompiledRule {
    pub(crate) id: String,
    pub(crate) match_pattern: String,
    left_atoms: Vec<ContextAtom>,
    right_atoms: Vec<ContextAtom>,
    left_has_junction: bool,
    right_has_junction: bool,
    pub(crate) replace: String,
    pub(crate) mode: RuleMode,
}

impl CompiledRule {
    /// Scans `joined` (`"stem+ending"`) left-to-right and applies every non-overlapping match
    /// whose contexts hold without re-matching replacement text.
    pub(crate) fn apply(
        &self,
        joined: &str,
        classes: &BTreeMap<String, Vec<String>>,
    ) -> Option<String> {
        let mut search_from = 0;
        let mut out: Option<String> = None;
        let mut last_copied = 0;

        while search_from < joined.len() {
            let Some(rel) = joined[search_from..].find(&self.match_pattern) else {
                break;
            };
            let pos = search_from + rel;
            let end = pos + self.match_pattern.len();
            let left_raw = &joined[..pos];
            let right_raw = &joined[end..];
            if right_raw.chars().next().is_some_and(is_combining_mark) {
                let step = joined[pos..].chars().next().map_or(1, char::len_utf8);
                search_from = pos + step;
                continue;
            }
            let left_slice = normalize_context_slice(left_raw, self.left_has_junction);
            let right_slice = normalize_context_slice(right_raw, self.right_has_junction);
            if matches_left(&self.left_atoms, left_slice.as_ref(), classes)
                && matches_right(&self.right_atoms, right_slice.as_ref(), classes)
            {
                let buf = out.get_or_insert_with(|| String::with_capacity(joined.len()));
                buf.push_str(&joined[last_copied..pos]);
                buf.push_str(&self.replace);
                last_copied = end;
                search_from = end;
            } else {
                let step = joined[pos..].chars().next().map_or(1, char::len_utf8);
                search_from = pos + step;
            }
        }

        out.map(|mut buf| {
            buf.push_str(&joined[last_copied..]);
            buf
        })
    }
}

fn normalize_context_slice<'a>(slice: &'a str, has_junction: bool) -> Cow<'a, str> {
    if has_junction || !slice.contains('+') {
        Cow::Borrowed(slice)
    } else {
        Cow::Owned(slice.replace('+', ""))
    }
}

fn strip_grapheme_prefix<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    let tail = s.strip_prefix(prefix)?;
    (!tail.chars().next().is_some_and(is_combining_mark)).then_some(tail)
}

fn matches_right(atoms: &[ContextAtom], s: &str, classes: &BTreeMap<String, Vec<String>>) -> bool {
    let Some((first, rest)) = atoms.split_first() else {
        return true;
    };
    match first {
        ContextAtom::WordBoundary => s.is_empty() && matches_right(rest, s, classes),
        ContextAtom::JunctionBoundary => s
            .strip_prefix('+')
            .is_some_and(|tail| matches_right(rest, tail, classes)),
        ContextAtom::Literal(lit) => strip_grapheme_prefix(s, lit.as_str())
            .is_some_and(|tail| matches_right(rest, tail, classes)),
        ContextAtom::Set { chars, quantifier } => {
            match_quantified_right(rest, s, classes, *quantifier, |input| {
                let ch = input.chars().next()?;
                if !chars.contains(&ch) {
                    return None;
                }
                let tail = &input[ch.len_utf8()..];
                (!tail.chars().next().is_some_and(is_combining_mark)).then_some(tail)
            })
        }
        ContextAtom::Class { name, quantifier } => {
            let Some(letters) = classes.get(name) else {
                return false;
            };
            match quantifier {
                Quantifier::One => letters
                    .iter()
                    .filter_map(|l| strip_grapheme_prefix(s, l.as_str()))
                    .any(|tail| matches_right(rest, tail, classes)),
                Quantifier::ZeroOrOne => {
                    letters
                        .iter()
                        .filter_map(|l| strip_grapheme_prefix(s, l.as_str()))
                        .any(|tail| matches_right(rest, tail, classes))
                        || matches_right(rest, s, classes)
                }
                Quantifier::ZeroOrMore => {
                    if matches_right(rest, s, classes) {
                        return true;
                    }
                    letters
                        .iter()
                        .filter_map(|l| strip_grapheme_prefix(s, l.as_str()))
                        .any(|tail| matches_right(atoms, tail, classes))
                }
            }
        }
    }
}

fn match_quantified_right<'a, F>(
    rest: &[ContextAtom],
    s: &'a str,
    classes: &BTreeMap<String, Vec<String>>,
    quantifier: Quantifier,
    step: F,
) -> bool
where
    F: Fn(&'a str) -> Option<&'a str>,
{
    match quantifier {
        Quantifier::One => step(s).is_some_and(|tail| matches_right(rest, tail, classes)),
        Quantifier::ZeroOrOne => {
            step(s).is_some_and(|tail| matches_right(rest, tail, classes))
                || matches_right(rest, s, classes)
        }
        Quantifier::ZeroOrMore => {
            let mut cur = s;
            loop {
                if matches_right(rest, cur, classes) {
                    return true;
                }
                let Some(next) = step(cur) else {
                    return false;
                };
                cur = next;
            }
        }
    }
}

fn matches_left(atoms: &[ContextAtom], s: &str, classes: &BTreeMap<String, Vec<String>>) -> bool {
    let Some((last, init)) = atoms.split_last() else {
        return true;
    };
    match last {
        ContextAtom::WordBoundary => s.is_empty() && matches_left(init, s, classes),
        ContextAtom::JunctionBoundary => s
            .strip_suffix('+')
            .is_some_and(|head| matches_left(init, head, classes)),
        ContextAtom::Literal(lit) => s
            .strip_suffix(lit.as_str())
            .is_some_and(|head| matches_left(init, head, classes)),
        ContextAtom::Set { chars, quantifier } => {
            match_quantified_left(init, s, classes, *quantifier, |input| {
                let ch = input.chars().next_back()?;
                chars
                    .contains(&ch)
                    .then(|| &input[..input.len() - ch.len_utf8()])
            })
        }
        ContextAtom::Class { name, quantifier } => {
            let Some(letters) = classes.get(name) else {
                return false;
            };
            match quantifier {
                Quantifier::One => letters
                    .iter()
                    .filter_map(|l| s.strip_suffix(l.as_str()))
                    .any(|head| matches_left(init, head, classes)),
                Quantifier::ZeroOrOne => {
                    letters
                        .iter()
                        .filter_map(|l| s.strip_suffix(l.as_str()))
                        .any(|head| matches_left(init, head, classes))
                        || matches_left(init, s, classes)
                }
                Quantifier::ZeroOrMore => {
                    if matches_left(init, s, classes) {
                        return true;
                    }
                    letters
                        .iter()
                        .filter_map(|l| s.strip_suffix(l.as_str()))
                        .any(|head| matches_left(atoms, head, classes))
                }
            }
        }
    }
}

fn match_quantified_left<'a, F>(
    init: &[ContextAtom],
    s: &'a str,
    classes: &BTreeMap<String, Vec<String>>,
    quantifier: Quantifier,
    step: F,
) -> bool
where
    F: Fn(&'a str) -> Option<&'a str>,
{
    match quantifier {
        Quantifier::One => step(s).is_some_and(|head| matches_left(init, head, classes)),
        Quantifier::ZeroOrOne => {
            step(s).is_some_and(|head| matches_left(init, head, classes))
                || matches_left(init, s, classes)
        }
        Quantifier::ZeroOrMore => {
            let mut cur = s;
            loop {
                if matches_left(init, cur, classes) {
                    return true;
                }
                let Some(next) = step(cur) else {
                    return false;
                };
                cur = next;
            }
        }
    }
}
