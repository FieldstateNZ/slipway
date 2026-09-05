//! Every path this service serves, in one place.

use axum::routing::{get, patch, post};
use axum::Router;
use tower_http::trace::TraceLayer;

use crate::handlers;
use crate::registration::ApiState;

/// Builds the router for the whole API.
///
/// Paths are written out in full rather than assembled with `nest("/v1", …)`. Nesting
/// would split each path across two files, and the `#[utoipa::path]` attribute on each
/// handler has to spell out the full path anyway — writing them the same way in both
/// places means a mismatch is visible by grepping for the path, and
/// [`crate::openapi`]'s test asserts every documented path appears here.
///
/// Note the `{id}` syntax: axum 0.8 replaced the older `:id` form, and the old one
/// fails at run time rather than at compile time.
pub fn api_routes(state: ApiState) -> Router {
    Router::new()
        // The document a gateway reads to learn this API. Not enveloped: it must be a
        // valid OpenAPI document, not a payload wrapped in one of ours.
        .route("/v1/openapi.json", get(handlers::get_openapi::get_openapi))
        .route(
            "/v1/workspaces",
            get(handlers::list_workspaces::list_workspaces)
                .post(handlers::create_workspace::create_workspace),
        )
        .route(
            "/v1/workspaces/{id}",
            patch(handlers::update_workspace::update_workspace)
                .delete(handlers::delete_workspace::delete_workspace),
        )
        .route(
            "/v1/items",
            get(handlers::list_items::list_items).post(handlers::create_item::create_item),
        )
        // Registered before the `{id}` route reads as though order mattered; it does
        // not. axum matches static segments ahead of dynamic ones, so `reorder` is
        // never mistaken for an item id.
        .route(
            "/v1/items/reorder",
            post(handlers::reorder_items::reorder_items),
        )
        .route(
            "/v1/items/{id}",
            get(handlers::get_item::get_item)
                .patch(handlers::update_item::update_item)
                .delete(handlers::delete_item::delete_item),
        )
        .route(
            "/v1/items/{id}/complete",
            post(handlers::complete_item::complete_item),
        )
        .route(
            "/v1/items/{id}/steps",
            post(handlers::create_steps::create_steps),
        )
        .route(
            "/v1/items/{id}/steps/reorder",
            post(handlers::reorder_steps::reorder_steps),
        )
        .route(
            "/v1/steps/{id}",
            patch(handlers::update_step::update_step).delete(handlers::delete_step::delete_step),
        )
        .route(
            "/v1/steps/{id}/complete",
            post(handlers::complete_step::complete_step),
        )
        .route("/v1/next", get(handlers::get_next::get_next))
        // Cross-cutting concerns belong here, once, rather than in eighteen handlers.
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
