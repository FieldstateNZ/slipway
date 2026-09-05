//! The one error type the whole surface maps through, and its HTTP shape.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;

use crate::models::item_id::ItemId;
use crate::models::step_id::StepId;
use crate::models::value_error::ValueError;
use crate::models::workspace_id::WorkspaceId;

/// The `code` in an error body.
///
/// A closed set of four, and the HTTP status always mirrors it — so a caller
/// can branch on either one and get the same answer. This is what the enum in
/// the OpenAPI document describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    /// The request was malformed, failed validation, or named a workspace that
    /// does not exist. HTTP 400.
    BadRequest,
    /// The addressed resource does not exist in the request's workspace.
    /// HTTP 404.
    NotFound,
    /// The write collided with something that already exists. HTTP 409.
    Conflict,
    /// The service failed. HTTP 500.
    Internal,
}

impl ErrorCode {
    /// The status this code always travels with.
    #[must_use]
    pub const fn status(self) -> StatusCode {
        match self {
            Self::BadRequest => StatusCode::BAD_REQUEST,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::Conflict => StatusCode::CONFLICT,
            Self::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

/// The body of an error response: `{ "code": …, "message": … }`.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub struct ErrorBody {
    /// Machine-readable code. The HTTP status mirrors it.
    pub code: ErrorCode,
    /// Human- and machine-readable explanation. Names the offending field
    /// where there is one, so a caller can repair the request from this alone.
    #[schema(example = "item not found")]
    pub message: String,
}

/// The error envelope every non-2xx response uses.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
#[schema(title = "ErrorResponse")]
pub struct ErrorEnvelope {
    /// The failure. Present on every error response; never present alongside
    /// `data`.
    pub error: ErrorBody,
}

/// Everything the API can fail with.
///
/// Variants are the outcomes a caller may reasonably branch on. Two of them are
/// worth reading twice:
///
/// * [`ApiError::UnknownWorkspace`] is a **400**, not a 404. On a scoped
///   request the workspace is part of *how the request is addressed*, like a
///   missing header — naming one that does not exist is a malformed request,
///   not a missing resource. The spec says so explicitly.
/// * [`ApiError::WorkspaceNotFound`] is the 404, and applies only to the
///   workspace endpoints themselves, where the workspace *is* the resource.
#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    /// A value failed validation.
    #[error(transparent)]
    Invalid(#[from] ValueError),

    /// The request was structurally wrong — unparseable JSON, an unknown
    /// field, a bad query string, an id that does not belong to the workspace.
    #[error("{0}")]
    BadRequest(String),

    /// No workspace was supplied on a scoped request.
    #[error(
        "workspace is required: send the X-Slipway-Workspace header, \
         a ?workspace= query parameter, or a workspace field in the body"
    )]
    MissingWorkspace,

    /// The scoped request named a workspace that does not exist.
    #[error("unknown workspace: {0}")]
    UnknownWorkspace(WorkspaceId),

    /// A workspace endpoint addressed a workspace that does not exist.
    #[error("workspace not found: {0}")]
    WorkspaceNotFound(WorkspaceId),

    /// `POST /v1/workspaces` was given an id that is already taken.
    #[error("workspace already exists: {0}")]
    WorkspaceExists(WorkspaceId),

    /// No such item in this workspace. Indistinguishable from "exists in
    /// another workspace" on purpose: the partition does not leak.
    #[error("item not found: {0}")]
    ItemNotFound(ItemId),

    /// No such step in this workspace, for the same reason.
    #[error("step not found: {0}")]
    StepNotFound(StepId),

    /// The datastore failed. The cause is logged and never sent to the caller.
    #[error("database failure")]
    Database(#[from] sqlx::Error),
}

impl ApiError {
    /// The code — and therefore the status — this failure maps to.
    #[must_use]
    pub const fn code(&self) -> ErrorCode {
        match self {
            Self::Invalid(_)
            | Self::BadRequest(_)
            | Self::MissingWorkspace
            | Self::UnknownWorkspace(_) => ErrorCode::BadRequest,
            Self::WorkspaceNotFound(_) | Self::ItemNotFound(_) | Self::StepNotFound(_) => {
                ErrorCode::NotFound
            }
            Self::WorkspaceExists(_) => ErrorCode::Conflict,
            Self::Database(_) => ErrorCode::Internal,
        }
    }
}

impl IntoResponse for ApiError {
    /// Renders the failure as `{ "error": { "code", "message" } }`.
    ///
    /// A 500 logs its cause and returns a fixed message: a database error can
    /// carry table names, SQL fragments, and occasionally row values, none of
    /// which belong in a client response.
    fn into_response(self) -> Response {
        let code = self.code();

        let message = if code == ErrorCode::Internal {
            tracing::error!(
                event = "request.failed",
                error = %self,
                cause = ?std::error::Error::source(&self),
                "request failed with an internal error"
            );
            "internal error".to_owned()
        } else {
            self.to_string()
        };

        let body = ErrorEnvelope {
            error: ErrorBody { code, message },
        };

        (code.status(), Json(body)).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_code_mirrors_its_http_status() {
        assert_eq!(ErrorCode::BadRequest.status(), StatusCode::BAD_REQUEST);
        assert_eq!(ErrorCode::NotFound.status(), StatusCode::NOT_FOUND);
        assert_eq!(ErrorCode::Conflict.status(), StatusCode::CONFLICT);
        assert_eq!(
            ErrorCode::Internal.status(),
            StatusCode::INTERNAL_SERVER_ERROR
        );
    }

    #[test]
    fn an_unknown_workspace_is_a_bad_request_not_a_not_found() {
        let workspace = WorkspaceId::parse("nope").unwrap();
        assert_eq!(
            ApiError::UnknownWorkspace(workspace).code(),
            ErrorCode::BadRequest
        );
    }

    #[test]
    fn a_missing_workspace_resource_is_a_not_found() {
        let workspace = WorkspaceId::parse("nope").unwrap();
        assert_eq!(
            ApiError::WorkspaceNotFound(workspace).code(),
            ErrorCode::NotFound
        );
    }

    #[test]
    fn a_duplicate_workspace_is_a_conflict() {
        let workspace = WorkspaceId::parse("karo").unwrap();
        assert_eq!(
            ApiError::WorkspaceExists(workspace).code(),
            ErrorCode::Conflict
        );
    }

    #[test]
    fn validation_messages_survive_to_the_caller() {
        let error = ApiError::Invalid(ValueError::blank("title"));
        assert_eq!(error.to_string(), "title must not be blank");
        assert_eq!(error.code(), ErrorCode::BadRequest);
    }

    #[test]
    fn database_failures_are_internal_and_say_nothing() {
        let error = ApiError::Database(sqlx::Error::RowNotFound);
        assert_eq!(error.code(), ErrorCode::Internal);
        assert_eq!(error.to_string(), "database failure");
    }
}
