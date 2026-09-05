//! The `{ "data": … }` success envelope.

/// Wraps every successful response body.
///
/// The envelope exists so that success and failure are distinguishable by
/// shape alone — `data` present means it worked, `error` present means it did
/// not — without a caller having to know which HTTP statuses this service uses
/// for what. `204 No Content` responses carry no body at all, so they are the
/// one exception.
///
/// Generic over the payload rather than being written out per endpoint, so the
/// wrapper can never drift between operations.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub struct Data<T> {
    /// The payload. Its shape is per-operation; see each response schema.
    pub data: T,
}

impl<T> Data<T> {
    /// Wraps a payload.
    #[must_use]
    pub const fn new(data: T) -> Self {
        Self { data }
    }
}

impl<T> From<T> for Data<T> {
    fn from(data: T) -> Self {
        Self::new(data)
    }
}
