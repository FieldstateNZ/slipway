//! The display name of a workspace.

use crate::models::bounded_text::bounded_text;
use crate::models::value_error::ValueError;

/// Longest name the `workspace.name` column accepts.
pub const MAX_LENGTH: usize = 200;

/// A validated workspace display name, e.g. `Karo Data Management`.
///
/// Separate from [`WorkspaceId`](crate::models::workspace_id::WorkspaceId)
/// because the two have opposite jobs: the id is a machine-safe slug and is
/// immutable, the name is free text a human reads and may rename at will.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, sqlx::Type)]
#[serde(try_from = "String", into = "String")]
#[sqlx(transparent)]
pub struct WorkspaceName(String);

impl WorkspaceName {
    /// Parses a display name, trimming surrounding whitespace first.
    ///
    /// # Errors
    ///
    /// A [`ValueError`] when the value is blank or longer than 200 characters.
    pub fn parse(raw: &str) -> Result<Self, ValueError> {
        bounded_text("name", MAX_LENGTH, raw).map(Self)
    }

    /// Borrows the name for SQL binds and response mapping.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for WorkspaceName {
    type Error = ValueError;

    fn try_from(raw: String) -> Result<Self, Self::Error> {
        Self::parse(&raw)
    }
}

impl From<WorkspaceName> for String {
    fn from(name: WorkspaceName) -> Self {
        name.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_free_text_with_spaces_and_case() {
        assert_eq!(
            WorkspaceName::parse("Karo Data Management")
                .unwrap()
                .as_str(),
            "Karo Data Management"
        );
    }

    #[test]
    fn rejects_blank_names() {
        assert!(WorkspaceName::parse("\t").is_err());
    }
}
