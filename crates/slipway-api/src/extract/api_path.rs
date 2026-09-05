//! A path-parameter extractor that rejects in this API's error shape.

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use serde::de::DeserializeOwned;

use crate::errors::ApiError;

/// Deserialises path parameters.
///
/// The only failure worth naming is a malformed uuid — `/v1/items/not-a-uuid` — and
/// it is a `400`, not a `404`: nothing was looked up, because there was nothing
/// well-formed to look up.
#[derive(Debug, Clone, Copy, Default)]
pub struct ApiPath<T>(
    /// The deserialised path parameters.
    pub T,
);

impl<T, S> FromRequestParts<S> for ApiPath<T>
where
    T: DeserializeOwned + Send,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let axum::extract::Path(parameters) =
            axum::extract::Path::<T>::from_request_parts(parts, state)
                .await
                .map_err(|rejection| ApiError::BadRequest(rejection.body_text()))?;

        Ok(Self(parameters))
    }
}
