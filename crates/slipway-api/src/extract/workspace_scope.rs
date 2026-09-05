//! Deciding which workspace a request means.

use crate::errors::ApiError;
use crate::models::workspace_id::WorkspaceId;

/// Picks the workspace from the three places a request may state it.
///
/// Precedence is **body, then query, then header** — most specific to least. The
/// header is the convenient default a client sets once per connection; the query
/// parameter is for callers that cannot set headers; the body field is for a caller
/// stating outright which workspace this particular write belongs to. A body that
/// names a workspace is the least ambiguous of the three, so it wins.
///
/// Existence is *not* checked here — this function only reads the request. Whether
/// the named workspace exists is checked inside the service, against the same
/// transaction as the work, by
/// [`ensure_workspace`](crate::services::support::workspace_guard::ensure_workspace).
///
/// # Errors
///
/// [`ApiError::MissingWorkspace`] when none of the three is present. Its message
/// names all three ways, because a caller hitting this error does not yet know which
/// one it was supposed to use.
pub fn resolve(
    body: Option<&WorkspaceId>,
    query: Option<&WorkspaceId>,
    header: Option<&WorkspaceId>,
) -> Result<WorkspaceId, ApiError> {
    body.or(query)
        .or(header)
        .cloned()
        .ok_or(ApiError::MissingWorkspace)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn workspace(id: &str) -> WorkspaceId {
        WorkspaceId::parse(id).unwrap()
    }

    #[test]
    fn the_body_wins_over_everything() {
        let resolved = resolve(
            Some(&workspace("body")),
            Some(&workspace("query")),
            Some(&workspace("header")),
        )
        .unwrap();

        assert_eq!(resolved, workspace("body"));
    }

    #[test]
    fn the_query_wins_over_the_header() {
        let resolved =
            resolve(None, Some(&workspace("query")), Some(&workspace("header"))).unwrap();

        assert_eq!(resolved, workspace("query"));
    }

    #[test]
    fn the_header_is_the_fallback() {
        let resolved = resolve(None, None, Some(&workspace("header"))).unwrap();

        assert_eq!(resolved, workspace("header"));
    }

    #[test]
    fn naming_no_workspace_at_all_is_an_error() {
        let error = resolve(None, None, None).unwrap_err();

        assert!(matches!(error, ApiError::MissingWorkspace));
        // The message has to teach all three, since the caller used none of them.
        let message = error.to_string();
        assert!(message.contains("X-Slipway-Workspace"));
        assert!(message.contains("workspace"));
    }
}
