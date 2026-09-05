//! A JSON body extractor that rejects in this API's error shape.

use axum::extract::{FromRequest, Request};
use serde::de::DeserializeOwned;

use crate::errors::ApiError;
use crate::models::requests::validate::Validate;

/// Deserialises a JSON body, then validates it.
///
/// Wraps [`axum::Json`] rather than reimplementing it: the parsing, the
/// content-type check, and the body limit are all axum's. What is added is the
/// rejection shape and the [`Validate`] pass.
///
/// Because unknown fields are denied by every request model, a misspelled field
/// arrives here as a deserialisation failure and leaves as a `400` naming it.
#[derive(Debug, Clone, Copy, Default)]
pub struct ApiJson<T>(
    /// The validated payload.
    pub T,
);

impl<T, S> FromRequest<S> for ApiJson<T>
where
    T: DeserializeOwned + Validate,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let axum::Json(payload) = axum::Json::<T>::from_request(request, state)
            .await
            // `body_text` is serde's message — which field, and what was expected.
            // Exactly what a caller needs, so it is passed through rather than
            // replaced with something vaguer.
            .map_err(|rejection| ApiError::BadRequest(rejection.body_text()))?;

        payload.validate()?;

        Ok(Self(payload))
    }
}
