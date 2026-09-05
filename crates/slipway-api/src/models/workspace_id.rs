//! The workspace slug — the hard partition every item read and write sits in.

use crate::models::value_error::ValueError;

/// Longest slug the `workspace.id` column accepts.
const MAX_LENGTH: usize = 64;

/// Human-readable shape, reused in the error message and the OpenAPI pattern.
const SHAPE: &str = "be 1–64 characters of lowercase a–z, 0–9, '-' or '_', \
                     and start with a letter or digit";

/// A validated workspace identifier, e.g. `fieldstate`.
///
/// Constructing one proves the value is a slug, which is what lets it travel
/// through a URL path, an `X-Slipway-Workspace` header, and a log line without
/// escaping. Every item- and step-scoped query takes one of these rather than
/// a `String`, so no query can forget the partition: there is no way to name a
/// workspace without having parsed it first.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, sqlx::Type)]
#[serde(try_from = "String", into = "String")]
#[sqlx(transparent)]
pub struct WorkspaceId(String);

impl WorkspaceId {
    /// Parses a slug, trimming surrounding whitespace first.
    ///
    /// # Errors
    ///
    /// A [`ValueError`] when the value is blank, longer than 64 characters, or
    /// contains anything outside `[a-z0-9_-]` (or starts with `-`/`_`).
    pub fn parse(raw: &str) -> Result<Self, ValueError> {
        let trimmed = raw.trim();

        if trimmed.is_empty() {
            return Err(ValueError::blank("workspace id"));
        }

        let length = trimmed.chars().count();
        if length > MAX_LENGTH {
            return Err(ValueError::too_long("workspace id", MAX_LENGTH, length));
        }

        let mut characters = trimmed.chars();
        let starts_well = characters
            .next()
            .is_some_and(|first| first.is_ascii_lowercase() || first.is_ascii_digit());
        let rest_is_well_formed = characters
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_');

        if !starts_well || !rest_is_well_formed {
            return Err(ValueError::malformed("workspace id", SHAPE));
        }

        Ok(Self(trimmed.to_owned()))
    }

    /// Borrows the slug for use in SQL binds, headers, and log fields.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for WorkspaceId {
    type Error = ValueError;

    fn try_from(raw: String) -> Result<Self, Self::Error> {
        Self::parse(&raw)
    }
}

impl From<WorkspaceId> for String {
    fn from(id: WorkspaceId) -> Self {
        id.0
    }
}

impl std::fmt::Display for WorkspaceId {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_a_plain_slug() {
        assert_eq!(
            WorkspaceId::parse("fieldstate").unwrap().as_str(),
            "fieldstate"
        );
    }

    #[test]
    fn accepts_digits_hyphens_and_underscores_after_the_first_character() {
        assert!(WorkspaceId::parse("karo-2_data").is_ok());
        assert!(WorkspaceId::parse("9lives").is_ok());
    }

    #[test]
    fn rejects_uppercase_so_ids_are_unambiguous() {
        assert!(WorkspaceId::parse("Fieldstate").is_err());
    }

    #[test]
    fn rejects_a_leading_separator() {
        assert!(WorkspaceId::parse("-fieldstate").is_err());
        assert!(WorkspaceId::parse("_fieldstate").is_err());
    }

    #[test]
    fn rejects_path_and_whitespace_characters() {
        for raw in ["field/state", "field state", "field.state", "field:state"] {
            assert!(WorkspaceId::parse(raw).is_err(), "{raw} should be rejected");
        }
    }

    #[test]
    fn rejects_blank_and_overlong_values() {
        assert!(WorkspaceId::parse("   ").is_err());
        assert!(WorkspaceId::parse(&"a".repeat(MAX_LENGTH + 1)).is_err());
        assert!(WorkspaceId::parse(&"a".repeat(MAX_LENGTH)).is_ok());
    }
}
