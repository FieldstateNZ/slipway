//! The free-text grouping label inside a workspace.

use crate::models::bounded_text::bounded_text;
use crate::models::value_error::ValueError;

/// Longest project label the `item.project` column accepts.
pub const MAX_LENGTH: usize = 200;

/// A validated project label, e.g. `workspec`.
///
/// Deliberately *not* a first-class entity: there is no project table, no
/// creation step, and no referential integrity. An item either carries a label
/// or carries none, and the label list is whatever the items happen to say. So
/// this type exists only to stop a blank or absurdly long string being stored
/// where `NULL` is the correct way to say "no project".
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, sqlx::Type)]
#[serde(try_from = "String", into = "String")]
#[sqlx(transparent)]
pub struct Project(String);

impl Project {
    /// Parses a project label, trimming surrounding whitespace first.
    ///
    /// # Errors
    ///
    /// A [`ValueError`] when the value is blank or longer than 200 characters.
    /// A caller that means "no project" sends `null`, not `""`.
    pub fn parse(raw: &str) -> Result<Self, ValueError> {
        bounded_text("project", MAX_LENGTH, raw).map(Self)
    }

    /// Borrows the label for SQL binds and response mapping.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Project {
    type Error = ValueError;

    fn try_from(raw: String) -> Result<Self, Self::Error> {
        Self::parse(&raw)
    }
}

impl From<Project> for String {
    fn from(project: Project) -> Self {
        project.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_a_free_text_label() {
        assert_eq!(Project::parse(" workspec ").unwrap().as_str(), "workspec");
    }

    #[test]
    fn rejects_blank_labels_so_null_stays_the_only_way_to_say_none() {
        assert!(Project::parse("").is_err());
        assert!(Project::parse("  ").is_err());
    }
}
