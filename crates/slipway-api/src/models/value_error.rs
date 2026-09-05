//! The single validation failure raised by every value newtype.

/// Why a value could not become a domain newtype.
///
/// The message is handed to the caller verbatim inside the `bad_request`
/// envelope, so it always names the offending field and what was expected. A
/// gateway — or the AI caller behind one — has to be able to repair the
/// payload from this string alone, without reading the source.
///
/// The inner text is deliberately private: construct one through the named
/// constructors so the wording stays consistent across fields.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct ValueError(String);

impl ValueError {
    /// The value was empty, or contained only whitespace.
    #[must_use]
    pub fn blank(field: &str) -> Self {
        Self(format!("{field} must not be blank"))
    }

    /// The value was longer than the field allows, measured in characters
    /// (not bytes — a 200-character limit means 200 user-visible characters).
    #[must_use]
    pub fn too_long(field: &str, max: usize, actual: usize) -> Self {
        Self(format!(
            "{field} must be at most {max} characters, got {actual}"
        ))
    }

    /// The value did not have the shape the field requires.
    #[must_use]
    pub fn malformed(field: &str, expected: &str) -> Self {
        Self(format!("{field} must {expected}"))
    }

    /// A number was `NaN` or infinite, either of which would make SQL
    /// ordering meaningless.
    #[must_use]
    pub fn not_finite(field: &str) -> Self {
        Self(format!("{field} must be a finite number"))
    }

    /// A collection carried more entries than the endpoint accepts.
    #[must_use]
    pub fn too_many(field: &str, max: usize, actual: usize) -> Self {
        Self(format!(
            "{field} must contain at most {max} entries, got {actual}"
        ))
    }

    /// A collection that must be a set contained the same id twice.
    #[must_use]
    pub fn duplicate(field: &str, value: &str) -> Self {
        Self(format!("{field} contains {value} more than once"))
    }
}
