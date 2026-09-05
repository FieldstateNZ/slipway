//! The identity an item belongs to.

use crate::models::bounded_text::bounded_text;
use crate::models::value_error::ValueError;

/// Longest subject the `item.subject` column accepts.
pub const MAX_LENGTH: usize = 200;

/// A validated subject string, e.g. `sub:xyz`.
///
/// The subject records *whose* item this is. v0.1 has no authentication, so it
/// is supplied by the caller and recorded as given — it is never treated as a
/// permission. Filtering by it is honest ("show me this identity's items"),
/// trusting it for access control would not be.
///
/// The format is deliberately unconstrained beyond length: callers already have
/// identity strings in their own shapes (`sub:` claims, emails, opaque ids) and
/// a service that cannot authenticate has no business dictating their syntax.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, sqlx::Type)]
#[serde(try_from = "String", into = "String")]
#[sqlx(transparent)]
pub struct Subject(String);

impl Subject {
    /// Parses a subject, trimming surrounding whitespace first.
    ///
    /// # Errors
    ///
    /// A [`ValueError`] when the value is blank or longer than 200 characters.
    pub fn parse(raw: &str) -> Result<Self, ValueError> {
        bounded_text("subject", MAX_LENGTH, raw).map(Self)
    }

    /// Borrows the subject for SQL binds and response mapping.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Subject {
    type Error = ValueError;

    fn try_from(raw: String) -> Result<Self, Self::Error> {
        Self::parse(&raw)
    }
}

impl From<Subject> for String {
    fn from(subject: Subject) -> Self {
        subject.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_the_prefixed_form_the_spec_uses() {
        assert_eq!(Subject::parse("sub:xyz").unwrap().as_str(), "sub:xyz");
    }

    #[test]
    fn accepts_other_identity_shapes() {
        assert!(Subject::parse("brett@pukekos.co.nz").is_ok());
        assert!(Subject::parse("auth0|6f3c").is_ok());
    }

    #[test]
    fn rejects_blank_subjects() {
        assert!(Subject::parse(" ").is_err());
    }
}
