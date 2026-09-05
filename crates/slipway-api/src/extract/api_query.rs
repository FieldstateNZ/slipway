//! A query-string extractor that rejects in this API's error shape.

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use serde::de::DeserializeOwned;

use crate::errors::ApiError;
use crate::models::requests::validate::Validate;

/// Deserialises the query string, then validates it.
///
/// The query models deny unknown fields, which makes `?statuss=done` a `400` rather
/// than a request that silently returns the default `pending` list. For a caller
/// that cannot see the source, a rejected typo is worth far more than a plausible
/// wrong answer.
#[derive(Debug, Clone, Copy, Default)]
pub struct ApiQuery<T>(
    /// The validated query.
    pub T,
);

impl<T, S> FromRequestParts<S> for ApiQuery<T>
where
    T: DeserializeOwned + Validate,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let axum::extract::Query(query) =
            axum::extract::Query::<T>::from_request_parts(parts, state)
                .await
                .map_err(|rejection| ApiError::BadRequest(rejection.body_text()))?;

        query.validate()?;

        Ok(Self(query))
    }
}
