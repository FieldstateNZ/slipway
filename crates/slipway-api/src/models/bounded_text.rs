//! Shared length check behind the text newtypes.

use crate::models::value_error::ValueError;

/// Trims `raw`, then rejects it if it is blank or longer than `max`
/// characters.
///
/// Four newtypes (`Title`, `Subject`, `Project`, `WorkspaceName`) differ only
/// in their field name and their limit, so the check lives here once rather
/// than being copied into each `parse`. They stay distinct types because the
/// point of the newtypes is that a subject cannot be passed where a title is
/// expected — sharing the *validation* costs nothing, sharing the *type*
/// would give that guarantee away.
///
/// Length is counted in `char`s. Bytes would make the limit depend on the
/// caller's alphabet, which is not a rule anyone can predict.
///
/// # Errors
///
/// [`ValueError::blank`] when nothing survives trimming, or
/// [`ValueError::too_long`] when the trimmed value exceeds `max`.
pub(crate) fn bounded_text(field: &str, max: usize, raw: &str) -> Result<String, ValueError> {
    let trimmed = raw.trim();

    if trimmed.is_empty() {
        return Err(ValueError::blank(field));
    }

    let length = trimmed.chars().count();
    if length > max {
        return Err(ValueError::too_long(field, max, length));
    }

    Ok(trimmed.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_surrounding_whitespace() {
        assert_eq!(bounded_text("title", 10, "  hi  ").unwrap(), "hi");
    }

    #[test]
    fn rejects_whitespace_only_values() {
        assert_eq!(
            bounded_text("title", 10, " \t\n ").unwrap_err(),
            ValueError::blank("title")
        );
    }

    #[test]
    fn measures_length_after_trimming() {
        assert!(bounded_text("title", 2, "  ab  ").is_ok());
    }

    #[test]
    fn counts_characters_not_bytes() {
        // Four characters, twelve bytes. A byte-based limit would reject this.
        assert!(bounded_text("title", 4, "🌱🌱🌱🌱").is_ok());
    }

    #[test]
    fn reports_the_actual_length_when_too_long() {
        assert_eq!(
            bounded_text("title", 2, "abc").unwrap_err(),
            ValueError::too_long("title", 2, 3)
        );
    }
}
