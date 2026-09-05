//! The hook for rules a field's own type cannot express.

use crate::models::value_error::ValueError;

/// Whole-payload rules, checked after deserialisation and before the handler.
///
/// Field-level rules belong in the field's type — [`Title`](crate::models::Title)
/// cannot hold a blank string, so nothing needs to check for one. What is left
/// over is *relationships*: a list must not be empty, its ids must be unique,
/// its length must be bounded. Those are what this trait carries.
///
/// The default implementation accepts everything, so a request with nothing
/// beyond its field types to check writes `impl Validate for T {}` and moves on.
pub trait Validate {
    /// Checks the payload's cross-field rules.
    ///
    /// # Errors
    ///
    /// A [`ValueError`] naming the offending field. The message reaches the
    /// caller verbatim.
    fn validate(&self) -> Result<(), ValueError> {
        Ok(())
    }
}
