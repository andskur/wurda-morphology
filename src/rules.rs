//! Junction rewrite rule model and structured context grammar.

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
}
