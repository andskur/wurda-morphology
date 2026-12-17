use serde::{Deserialize, Serialize};

/// Whether a junction rule replaces a form or adds a variant alongside it.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RuleMode {
    Replace,
    Variant,
}

/// Rewrite action performed by a junction rule.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RuleAction {
    Replace { replace: String },
}

/// Ordered rewrite rule applied where stem meets ending.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct JunctionRule {
    pub id: String,
    pub description: Option<String>,
    pub match_pattern: String,
    pub left_context: String,
    pub right_context: String,
    pub action: RuleAction,
    pub mode: RuleMode,
    pub sources: Vec<String>,
    pub examples: Vec<String>,
}

impl JunctionRule {
    /// Validates rule invariants, naming the offending field on failure.
    pub fn validate(&self, prefix: &str) -> Result<(), (String, String)> {
        if self.id.is_empty() {
            return Err((
                format!("{prefix}.id"),
                "rule id must not be empty".to_string(),
            ));
        }
        if self.match_pattern.is_empty() {
            return Err((
                format!("{prefix}.match"),
                "rule match pattern must not be empty".to_string(),
            ));
        }
        if self.sources.is_empty() || self.sources.iter().any(String::is_empty) {
            return Err((
                format!("{prefix}.sources"),
                "rule must cite at least one non-empty source".to_string(),
            ));
        }
        if self.examples.is_empty() || self.examples.iter().any(String::is_empty) {
            return Err((
                format!("{prefix}.examples"),
                "rule must include at least one non-empty Wiktionary example".to_string(),
            ));
        }
        Ok(())
    }
}
