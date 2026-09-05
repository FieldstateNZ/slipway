//! Telling "field absent" apart from "field set to null" in a PATCH body.

use serde::{Deserialize, Deserializer};

/// Deserialises a present field into `Some(value)`, where `value` may itself be
/// `None`.
///
/// A PATCH has three possible instructions for a nullable field, and a plain
/// `Option<T>` can only express two of them:
///
/// | Body                | `Option<Option<T>>` | Means            |
/// |---------------------|---------------------|------------------|
/// | `{}`                | `None`              | leave it alone   |
/// | `{"project": null}` | `Some(None)`        | clear it         |
/// | `{"project": "x"}`  | `Some(Some(x))`     | set it to `"x"`  |
///
/// Without this, clearing a project would be impossible — `null` and absent
/// would arrive identically, and the API would have no way to say "remove the
/// label". Use it with `#[serde(default, deserialize_with = "…")]`: `default`
/// supplies the absent case, this function supplies the other two.
///
/// # Errors
///
/// Whatever the inner type's `Deserialize` raises when the value is present but
/// the wrong shape.
pub fn deserialize_present<'de, T, D>(deserializer: D) -> Result<Option<T>, D::Error>
where
    T: Deserialize<'de>,
    D: Deserializer<'de>,
{
    T::deserialize(deserializer).map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Deserialize)]
    struct Patch {
        // The nesting is the point being tested — see the table above.
        #[allow(clippy::option_option)]
        #[serde(default, deserialize_with = "deserialize_present")]
        project: Option<Option<String>>,
    }

    #[test]
    fn an_absent_field_means_leave_it_alone() {
        let patch: Patch = serde_json::from_str("{}").unwrap();
        assert_eq!(patch.project, None);
    }

    #[test]
    fn an_explicit_null_means_clear_it() {
        let patch: Patch = serde_json::from_str(r#"{"project": null}"#).unwrap();
        assert_eq!(patch.project, Some(None));
    }

    #[test]
    fn a_value_means_set_it() {
        let patch: Patch = serde_json::from_str(r#"{"project": "workspec"}"#).unwrap();
        assert_eq!(patch.project, Some(Some("workspec".to_owned())));
    }
}
