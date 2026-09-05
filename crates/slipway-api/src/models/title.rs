//! The one-line label on an item or a step.

use crate::models::bounded_text::bounded_text;
use crate::models::value_error::ValueError;

/// Longest title the `item.title` and `step.title` columns accept.
pub const MAX_LENGTH: usize = 500;

/// A validated, non-blank title — used for both items and steps.
///
/// Items and steps share this type because they share the rule: one short
/// line, never empty. A step's *detail* lives in its markdown body, so there
/// is no reason for the two limits to diverge.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, sqlx::Type)]
#[serde(try_from = "String", into = "String")]
#[sqlx(transparent)]
pub struct Title(String);

impl Title {
    /// Parses a title, trimming surrounding whitespace first.
    ///
    /// # Errors
    ///
    /// A [`ValueError`] when the value is blank or longer than 500 characters.
    pub fn parse(raw: &str) -> Result<Self, ValueError> {
        bounded_text("title", MAX_LENGTH, raw).map(Self)
    }

    /// Borrows the title for SQL binds and response mapping.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Title {
    type Error = ValueError;

    fn try_from(raw: String) -> Result<Self, Self::Error> {
        Self::parse(&raw)
    }
}

impl From<Title> for String {
    fn from(title: Title) -> Self {
        title.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_and_keeps_inner_whitespace() {
        assert_eq!(
            Title::parse("  Publishing setup for 9 packages ")
                .unwrap()
                .as_str(),
            "Publishing setup for 9 packages"
        );
    }

    #[test]
    fn rejects_blank_titles() {
        assert!(Title::parse("").is_err());
        assert!(Title::parse("   ").is_err());
    }

    #[test]
    fn enforces_the_column_limit() {
        assert!(Title::parse(&"a".repeat(MAX_LENGTH)).is_ok());
        assert!(Title::parse(&"a".repeat(MAX_LENGTH + 1)).is_err());
    }
}
