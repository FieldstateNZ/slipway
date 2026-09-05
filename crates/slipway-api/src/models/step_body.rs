//! The markdown detail under a step's title.

use crate::models::bounded_text::bounded_text;
use crate::models::value_error::ValueError;

/// Longest body a step may carry, in characters.
///
/// Generous — a step body holds commands, caveats, and the occasional code
/// block — but finite, so a single row cannot grow without limit. Requests are
/// also capped as a whole by the server's body limit; this bound is the one that
/// produces a field-specific message instead of a flat rejection.
pub const MAX_LENGTH: usize = 50_000;

/// A validated, non-blank markdown body.
///
/// Blank is rejected rather than coerced: a caller that means "this step has no
/// detail" sends `null`, and having exactly one representation of that keeps
/// `body == null` a reliable test on the way back out.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, sqlx::Type)]
#[serde(try_from = "String", into = "String")]
#[sqlx(transparent)]
pub struct StepBody(String);

impl StepBody {
    /// Parses a markdown body, trimming surrounding whitespace first.
    ///
    /// # Errors
    ///
    /// A [`ValueError`] when the value is blank or longer than 50 000
    /// characters.
    pub fn parse(raw: &str) -> Result<Self, ValueError> {
        bounded_text("body", MAX_LENGTH, raw).map(Self)
    }

    /// Borrows the markdown for SQL binds and response mapping.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for StepBody {
    type Error = ValueError;

    fn try_from(raw: String) -> Result<Self, Self::Error> {
        Self::parse(&raw)
    }
}

impl From<StepBody> for String {
    fn from(body: StepBody) -> Self {
        body.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_markdown_structure_intact() {
        let markdown = "Run:\n\n```sh\nnpm publish --access public\n```";
        assert_eq!(StepBody::parse(markdown).unwrap().as_str(), markdown);
    }

    #[test]
    fn rejects_blank_bodies_so_null_stays_the_only_way_to_say_none() {
        assert!(StepBody::parse("").is_err());
        assert!(StepBody::parse("\n\n").is_err());
    }

    #[test]
    fn enforces_the_length_bound() {
        assert!(StepBody::parse(&"a".repeat(MAX_LENGTH)).is_ok());
        assert!(StepBody::parse(&"a".repeat(MAX_LENGTH + 1)).is_err());
    }
}
