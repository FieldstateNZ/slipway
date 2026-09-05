//! Workspaces, and the partition they enforce.

// Test code asserts against known-good values, so a panic on an unexpected shape *is*
// the failure being reported. The workspace lints deny these in library code, and
// clippy's `allow-unwrap-in-tests` family only reaches `#[cfg(test)]` modules — not
// files under `tests/`, which it treats as ordinary code.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

mod support;

use axum::http::{Method, StatusCode};
use serde_json::json;
use support::{id_of, Scope, TestApi};

#[tokio::test]
async fn creating_a_workspace_returns_it_and_lists_it() {
    let api = TestApi::start().await;

    let listed = api.get_unscoped("/v1/workspaces").await;

    assert_eq!(listed.status, StatusCode::OK);
    let ids: Vec<&str> = listed.data()["workspaces"]
        .as_array()
        .unwrap()
        .iter()
        .map(|workspace| workspace["id"].as_str().unwrap())
        .collect();

    // Containment, not equality: the binary's other tests have their own workspaces.
    assert!(ids.contains(&api.workspace()));
}

#[tokio::test]
async fn a_duplicate_workspace_id_is_a_conflict() {
    let api = TestApi::start().await;

    let again = api
        .post_unscoped(
            "/v1/workspaces",
            json!({ "id": api.workspace(), "name": "Taken" }),
        )
        .await;

    again.assert_error(StatusCode::CONFLICT, "conflict");
}

#[tokio::test]
async fn a_workspace_id_that_is_not_a_slug_is_rejected() {
    let api = TestApi::start().await;

    let rejected = api
        .post_unscoped(
            "/v1/workspaces",
            json!({ "id": "Not A Slug", "name": "No" }),
        )
        .await;

    rejected.assert_error(StatusCode::BAD_REQUEST, "bad_request");
    assert!(rejected.error_message().contains("workspace id"));
}

#[tokio::test]
async fn renaming_a_workspace_keeps_its_id() {
    let api = TestApi::start().await;

    let renamed = api
        .patch_unscoped(
            &format!("/v1/workspaces/{}", api.workspace()),
            json!({ "name": "Renamed" }),
        )
        .await;

    assert_eq!(renamed.status, StatusCode::OK);
    assert_eq!(renamed.data()["workspace"]["name"], "Renamed");
    assert_eq!(renamed.data()["workspace"]["id"], api.workspace());
}

#[tokio::test]
async fn renaming_a_workspace_that_does_not_exist_is_a_not_found() {
    let api = TestApi::start().await;

    let missing = api
        .patch_unscoped("/v1/workspaces/nosuchworkspace", json!({ "name": "No" }))
        .await;

    missing.assert_error(StatusCode::NOT_FOUND, "not_found");
}

#[tokio::test]
async fn an_unknown_field_in_a_body_is_rejected_rather_than_ignored() {
    let api = TestApi::start().await;

    let rejected = api
        .post_unscoped(
            "/v1/workspaces",
            json!({ "id": "typoed", "name": "Fine", "nmae": "typo" }),
        )
        .await;

    rejected.assert_error(StatusCode::BAD_REQUEST, "bad_request");
}

#[tokio::test]
async fn deleting_a_workspace_cascades_to_its_items_and_steps() {
    let api = TestApi::start().await;
    let item = api
        .create_item("Goes away", &["step one", "step two"])
        .await;
    let item_id = id_of(&item);

    let deleted = api
        .delete_unscoped(&format!("/v1/workspaces/{}", api.workspace()))
        .await;

    assert_eq!(deleted.status, StatusCode::NO_CONTENT);

    // The workspace is gone, so a scoped read is now a 400 rather than a 404: the
    // request no longer names anywhere real.
    let orphaned = api.get(&format!("/v1/items/{item_id}")).await;
    orphaned.assert_error(StatusCode::BAD_REQUEST, "bad_request");
}

#[tokio::test]
async fn a_scoped_request_without_a_workspace_is_a_bad_request() {
    let api = TestApi::start().await;

    let unscoped = api
        .request(Method::GET, "/v1/items", Scope::Omitted, None)
        .await;

    unscoped.assert_error(StatusCode::BAD_REQUEST, "bad_request");
    // The message has to teach all three ways of naming a workspace.
    assert!(unscoped.error_message().contains("X-Slipway-Workspace"));
}

#[tokio::test]
async fn naming_a_workspace_that_does_not_exist_is_a_bad_request_not_a_not_found() {
    let api = TestApi::start().await;

    let unknown = api
        .request(
            Method::GET,
            "/v1/items",
            Scope::Named("nosuchworkspace"),
            None,
        )
        .await;

    unknown.assert_error(StatusCode::BAD_REQUEST, "bad_request");
    assert!(unknown.error_message().contains("unknown workspace"));
}

#[tokio::test]
async fn the_query_parameter_overrides_the_header() {
    let api = TestApi::start().await;
    api.create_item("Only in the header workspace", &[]).await;

    // Header says this test's workspace; the query says one that does not exist. The
    // query has to win, which shows up as the unknown-workspace error.
    let overridden = api
        .request(
            Method::GET,
            "/v1/items?workspace=nosuchworkspace",
            Scope::Own,
            None,
        )
        .await;

    overridden.assert_error(StatusCode::BAD_REQUEST, "bad_request");
    assert!(overridden.error_message().contains("nosuchworkspace"));
}

#[tokio::test]
async fn the_body_field_overrides_the_query_parameter() {
    let api = TestApi::start().await;

    // Header and query both name real-but-different things; the body names a workspace
    // that does not exist, and it must be the one that decides.
    let created = api
        .request(
            Method::POST,
            &format!("/v1/items?workspace={}", api.workspace()),
            Scope::Own,
            Some(json!({
                "workspace": "nosuchworkspace",
                "subject": "sub:test",
                "title": "Should not land",
            })),
        )
        .await;

    created.assert_error(StatusCode::BAD_REQUEST, "bad_request");
    assert!(created.error_message().contains("nosuchworkspace"));
}

#[tokio::test]
async fn an_item_from_another_workspace_is_not_found_not_forbidden() {
    let owner = TestApi::start().await;
    let stranger = TestApi::start().await;

    let item = owner.create_item("Private to its workspace", &[]).await;
    let item_id = id_of(&item);

    let peeked = stranger.get(&format!("/v1/items/{item_id}")).await;

    // 404, and phrased identically to a nonexistent id: whether an item exists
    // elsewhere must not be observable from another workspace.
    peeked.assert_error(StatusCode::NOT_FOUND, "not_found");
}

#[tokio::test]
async fn a_step_from_another_workspace_is_not_found() {
    let owner = TestApi::start().await;
    let stranger = TestApi::start().await;

    let item = owner.create_item("Has a step", &["only step"]).await;
    let step_id = id_of(&item["steps"][0]);

    // Steps are addressed globally, with no workspace or item in the path. This is the
    // check that a global address is not a way around the partition.
    let peeked = stranger
        .patch(
            &format!("/v1/steps/{step_id}"),
            json!({ "title": "hijacked" }),
        )
        .await;

    peeked.assert_error(StatusCode::NOT_FOUND, "not_found");

    // And the step really was left alone.
    let untouched = owner.get(&format!("/v1/items/{}", id_of(&item))).await;
    assert_eq!(untouched.data()["item"]["steps"][0]["title"], "only step");
}

#[tokio::test]
async fn a_malformed_uuid_in_the_path_is_a_bad_request() {
    let api = TestApi::start().await;

    let malformed = api.get("/v1/items/not-a-uuid").await;

    malformed.assert_error(StatusCode::BAD_REQUEST, "bad_request");
}

#[tokio::test]
async fn a_malformed_workspace_header_is_a_bad_request() {
    let api = TestApi::start().await;

    let malformed = api
        .request(Method::GET, "/v1/items", Scope::Named("Not A Slug"), None)
        .await;

    malformed.assert_error(StatusCode::BAD_REQUEST, "bad_request");
}
