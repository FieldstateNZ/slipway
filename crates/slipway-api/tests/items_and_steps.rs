//! Items, steps, and the focus read.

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

use axum::http::StatusCode;
use serde_json::json;
use support::{id_of, ids_of, titles_of, TestApi};

#[tokio::test]
async fn creating_an_item_with_steps_returns_the_whole_walkthrough_in_order() {
    let api = TestApi::start().await;

    let created = api
        .post(
            "/v1/items",
            json!({
                "subject": "sub:xyz",
                "project": "workspec",
                "title": "Publishing setup for 9 packages",
                "steps": [
                    { "title": "Create the npm org", "body": "Run `npm org create`." },
                    { "title": "Add the publish workflow" },
                ],
            }),
        )
        .await;

    assert_eq!(created.status, StatusCode::CREATED);

    let item = &created.data()["item"];
    assert_eq!(item["title"], "Publishing setup for 9 packages");
    assert_eq!(item["project"], "workspec");
    assert_eq!(item["subject"], "sub:xyz");
    assert_eq!(item["status"], "pending");
    assert_eq!(item["order"], 1.0);
    assert_eq!(item["step_count"], 2);
    assert_eq!(item["steps_done"], 0);

    assert_eq!(
        titles_of(&item["steps"]),
        vec!["Create the npm org", "Add the publish workflow"]
    );
    // Steps take their order from their position in the array.
    assert_eq!(item["steps"][0]["order"], 1.0);
    assert_eq!(item["steps"][1]["order"], 2.0);
    assert_eq!(item["steps"][0]["body"], "Run `npm org create`.");
    assert_eq!(item["steps"][1]["body"], serde_json::Value::Null);
}

#[tokio::test]
async fn an_item_can_be_a_bare_line_with_no_steps() {
    let api = TestApi::start().await;

    let created = api
        .post(
            "/v1/items",
            json!({ "subject": "sub:xyz", "title": "Just do the thing" }),
        )
        .await;

    let item = &created.data()["item"];
    assert_eq!(item["step_count"], 0);
    assert!(item["steps"].as_array().unwrap().is_empty());
    assert_eq!(item["project"], serde_json::Value::Null);
}

#[tokio::test]
async fn an_invalid_step_creates_no_item_at_all() {
    let api = TestApi::start().await;

    let rejected = api
        .post(
            "/v1/items",
            json!({
                "subject": "sub:xyz",
                "title": "Should not land",
                "steps": [{ "title": "fine" }, { "title": "   " }],
            }),
        )
        .await;

    rejected.assert_error(StatusCode::BAD_REQUEST, "bad_request");

    // The property that matters to a caller: nothing was half-created. (The mechanism is
    // that the blank title fails in the extractor, before any SQL runs — so there is not
    // even a transaction to roll back.)
    let listed = api.get("/v1/items").await;
    assert!(listed.data()["items"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn subject_is_required_on_create() {
    let api = TestApi::start().await;

    let rejected = api
        .post("/v1/items", json!({ "title": "No subject given" }))
        .await;

    rejected.assert_error(StatusCode::BAD_REQUEST, "bad_request");
    assert!(rejected.error_message().contains("subject"));
}

#[tokio::test]
async fn reading_an_item_returns_its_steps_whatever_their_status() {
    let api = TestApi::start().await;
    let item = api.create_item("Two steps", &["first", "second"]).await;
    let step_id = id_of(&item["steps"][0]);

    api.post_empty(&format!("/v1/steps/{step_id}/complete"))
        .await;

    let read = api.get(&format!("/v1/items/{}", id_of(&item))).await;

    // The finished step is still there — a walkthrough that hid it would read as though
    // it started in the middle.
    assert_eq!(
        titles_of(&read.data()["item"]["steps"]),
        vec!["first", "second"]
    );
    assert_eq!(read.data()["item"]["steps"][0]["status"], "done");
    assert_eq!(read.data()["item"]["steps"][1]["status"], "pending");
    assert_eq!(read.data()["item"]["steps_done"], 1);
}

#[tokio::test]
async fn listing_excludes_done_items_unless_asked() {
    let api = TestApi::start().await;
    let finished = api.create_item("Finished", &[]).await;
    api.create_item("Outstanding", &[]).await;

    api.post_empty(&format!("/v1/items/{}/complete", id_of(&finished)))
        .await;

    let default = api.get("/v1/items").await;
    assert_eq!(titles_of(&default.data()["items"]), vec!["Outstanding"]);

    let done = api.get("/v1/items?status=done").await;
    assert_eq!(titles_of(&done.data()["items"]), vec!["Finished"]);

    let all = api.get("/v1/items?status=all").await;
    assert_eq!(
        titles_of(&all.data()["items"]),
        vec!["Finished", "Outstanding"]
    );
}

#[tokio::test]
async fn an_unknown_status_value_is_rejected() {
    let api = TestApi::start().await;

    let rejected = api.get("/v1/items?status=in_progress").await;

    rejected.assert_error(StatusCode::BAD_REQUEST, "bad_request");
}

#[tokio::test]
async fn a_misspelled_query_parameter_is_rejected_rather_than_ignored() {
    let api = TestApi::start().await;

    // The dangerous alternative is returning the default pending list and looking like
    // it worked.
    let rejected = api.get("/v1/items?statuss=done").await;

    rejected.assert_error(StatusCode::BAD_REQUEST, "bad_request");
}

#[tokio::test]
async fn listing_filters_by_project_and_subject() {
    let api = TestApi::start().await;

    api.post(
        "/v1/items",
        json!({ "subject": "sub:one", "project": "alpha", "title": "A" }),
    )
    .await;
    api.post(
        "/v1/items",
        json!({ "subject": "sub:two", "project": "beta", "title": "B" }),
    )
    .await;
    api.post(
        "/v1/items",
        json!({ "subject": "sub:one", "project": "beta", "title": "C" }),
    )
    .await;

    let by_project = api.get("/v1/items?project=beta").await;
    assert_eq!(titles_of(&by_project.data()["items"]), vec!["B", "C"]);

    let by_subject = api.get("/v1/items?subject=sub:one").await;
    assert_eq!(titles_of(&by_subject.data()["items"]), vec!["A", "C"]);

    // Filters combine with AND.
    let both = api.get("/v1/items?project=beta&subject=sub:one").await;
    assert_eq!(titles_of(&both.data()["items"]), vec!["C"]);
}

#[tokio::test]
async fn items_are_appended_and_listed_in_order() {
    let api = TestApi::start().await;
    api.create_item("First", &[]).await;
    api.create_item("Second", &[]).await;
    api.create_item("Third", &[]).await;

    let listed = api.get("/v1/items").await;
    let items = listed.data()["items"].as_array().unwrap();

    assert_eq!(
        titles_of(&listed.data()["items"]),
        vec!["First", "Second", "Third"]
    );
    assert_eq!(items[0]["order"], 1.0);
    assert_eq!(items[1]["order"], 2.0);
    assert_eq!(items[2]["order"], 3.0);
}

#[tokio::test]
async fn an_explicit_midpoint_order_inserts_between_two_items() {
    let api = TestApi::start().await;
    api.create_item("First", &[]).await;
    let second = api.create_item("Second", &[]).await;
    api.create_item("Third", &[]).await;

    // The float order exists so a caller can insert without renumbering: the midpoint of
    // 3.0 and 1.0 puts this between the first and the old second.
    let moved = api
        .patch(
            &format!("/v1/items/{}", id_of(&second)),
            json!({ "order": 0.5 }),
        )
        .await;

    assert_eq!(moved.status, StatusCode::OK);

    let listed = api.get("/v1/items").await;
    assert_eq!(
        titles_of(&listed.data()["items"]),
        vec!["Second", "First", "Third"]
    );
}

#[tokio::test]
async fn a_patch_updates_only_what_it_names() {
    let api = TestApi::start().await;
    let item = api
        .post(
            "/v1/items",
            json!({ "subject": "sub:one", "project": "alpha", "title": "Original" }),
        )
        .await
        .data()["item"]
        .clone();

    let patched = api
        .patch(
            &format!("/v1/items/{}", id_of(&item)),
            json!({ "title": "Renamed" }),
        )
        .await;

    assert_eq!(patched.data()["item"]["title"], "Renamed");
    assert_eq!(patched.data()["item"]["project"], "alpha");
    assert_eq!(patched.data()["item"]["subject"], "sub:one");
}

#[tokio::test]
async fn a_null_project_clears_the_label() {
    let api = TestApi::start().await;
    let item = api
        .post(
            "/v1/items",
            json!({ "subject": "sub:one", "project": "alpha", "title": "Labelled" }),
        )
        .await
        .data()["item"]
        .clone();

    let cleared = api
        .patch(
            &format!("/v1/items/{}", id_of(&item)),
            json!({ "project": null }),
        )
        .await;

    // Absent would have meant "leave it alone"; an explicit null has to mean "remove it".
    assert_eq!(cleared.data()["item"]["project"], serde_json::Value::Null);
}

#[tokio::test]
async fn an_empty_patch_leaves_the_item_untouched() {
    let api = TestApi::start().await;
    let item = api.create_item("Unchanged", &[]).await;

    let patched = api
        .patch(&format!("/v1/items/{}", id_of(&item)), json!({}))
        .await;

    assert_eq!(patched.status, StatusCode::OK);
    assert_eq!(patched.data()["item"]["title"], "Unchanged");
    // No write happened, so the timestamp does not move.
    assert_eq!(patched.data()["item"]["updated_at"], item["updated_at"]);
}

#[tokio::test]
async fn deleting_an_item_takes_its_steps_with_it() {
    let api = TestApi::start().await;
    let item = api.create_item("Doomed", &["step one"]).await;
    let step_id = id_of(&item["steps"][0]);

    let deleted = api.delete(&format!("/v1/items/{}", id_of(&item))).await;
    assert_eq!(deleted.status, StatusCode::NO_CONTENT);

    api.get(&format!("/v1/items/{}", id_of(&item)))
        .await
        .assert_error(StatusCode::NOT_FOUND, "not_found");

    // The step went with the item, by cascade.
    api.patch(
        &format!("/v1/steps/{step_id}"),
        json!({ "title": "still here?" }),
    )
    .await
    .assert_error(StatusCode::NOT_FOUND, "not_found");
}

#[tokio::test]
async fn appending_steps_places_them_after_the_existing_ones() {
    let api = TestApi::start().await;
    let item = api.create_item("Growing", &["first", "second"]).await;

    let appended = api
        .post(
            &format!("/v1/items/{}/steps", id_of(&item)),
            json!({ "steps": [{ "title": "third" }, { "title": "fourth" }] }),
        )
        .await;

    assert_eq!(appended.status, StatusCode::CREATED);
    assert_eq!(
        titles_of(&appended.data()["steps"]),
        vec!["third", "fourth"]
    );
    assert_eq!(appended.data()["steps"][0]["order"], 3.0);
    assert_eq!(appended.data()["steps"][1]["order"], 4.0);
    assert_eq!(appended.data()["item"]["step_count"], 4);

    let read = api.get(&format!("/v1/items/{}", id_of(&item))).await;
    assert_eq!(
        titles_of(&read.data()["item"]["steps"]),
        vec!["first", "second", "third", "fourth"]
    );
}

#[tokio::test]
async fn appending_no_steps_is_rejected() {
    let api = TestApi::start().await;
    let item = api.create_item("Unchanged", &[]).await;

    let rejected = api
        .post(
            &format!("/v1/items/{}/steps", id_of(&item)),
            json!({ "steps": [] }),
        )
        .await;

    // Appending nothing is a mistake worth reporting, not a no-op worth accepting.
    rejected.assert_error(StatusCode::BAD_REQUEST, "bad_request");
}

#[tokio::test]
async fn a_step_body_can_be_set_and_cleared() {
    let api = TestApi::start().await;
    let item = api.create_item("Has a step", &["step"]).await;
    let step_id = id_of(&item["steps"][0]);

    let set = api
        .patch(
            &format!("/v1/steps/{step_id}"),
            json!({ "body": "## Detail\n\nSome markdown." }),
        )
        .await;
    assert_eq!(set.data()["step"]["body"], "## Detail\n\nSome markdown.");

    let cleared = api
        .patch(&format!("/v1/steps/{step_id}"), json!({ "body": null }))
        .await;
    assert_eq!(cleared.data()["step"]["body"], serde_json::Value::Null);
}

#[tokio::test]
async fn deleting_a_step_leaves_the_rest_of_the_walkthrough() {
    let api = TestApi::start().await;
    let item = api
        .create_item("Three steps", &["one", "two", "three"])
        .await;
    let middle = id_of(&item["steps"][1]);

    let deleted = api.delete(&format!("/v1/steps/{middle}")).await;
    assert_eq!(deleted.status, StatusCode::NO_CONTENT);

    let read = api.get(&format!("/v1/items/{}", id_of(&item))).await;
    assert_eq!(
        titles_of(&read.data()["item"]["steps"]),
        vec!["one", "three"]
    );
}

#[tokio::test]
async fn the_focus_read_returns_the_first_pending_item_and_its_first_pending_step() {
    let api = TestApi::start().await;
    let first = api
        .create_item("Do this first", &["step a", "step b"])
        .await;
    api.create_item("Then this", &["step c"]).await;

    let focus = api.get("/v1/next").await;

    assert_eq!(focus.data()["item"]["id"], item_id_value(&first));
    assert_eq!(focus.data()["next_step"]["title"], "step a");

    // Completing the first step moves the focus to the next one, same item.
    let step_a = id_of(&first["steps"][0]);
    api.post_empty(&format!("/v1/steps/{step_a}/complete"))
        .await;

    let moved = api.get("/v1/next").await;
    assert_eq!(moved.data()["item"]["id"], item_id_value(&first));
    assert_eq!(moved.data()["next_step"]["title"], "step b");
}

#[tokio::test]
async fn the_focus_read_returns_an_item_with_no_next_step_when_it_has_no_walkthrough() {
    let api = TestApi::start().await;
    api.create_item("Bare line", &[]).await;

    let focus = api.get("/v1/next").await;

    assert_eq!(focus.data()["item"]["title"], "Bare line");
    assert_eq!(focus.data()["next_step"], serde_json::Value::Null);
}

#[tokio::test]
async fn the_focus_read_returns_nulls_when_the_list_is_clear() {
    let api = TestApi::start().await;

    let empty = api.get("/v1/next").await;
    assert_eq!(empty.data()["item"], serde_json::Value::Null);
    assert_eq!(empty.data()["next_step"], serde_json::Value::Null);

    let item = api.create_item("The only thing", &[]).await;
    api.post_empty(&format!("/v1/items/{}/complete", id_of(&item)))
        .await;

    let cleared = api.get("/v1/next").await;
    assert_eq!(cleared.data()["item"], serde_json::Value::Null);
}

#[tokio::test]
async fn the_focus_read_honours_the_subject_filter() {
    let api = TestApi::start().await;

    api.post(
        "/v1/items",
        json!({ "subject": "sub:someone-else", "title": "Not mine" }),
    )
    .await;
    api.post("/v1/items", json!({ "subject": "sub:me", "title": "Mine" }))
        .await;

    let mine = api.get("/v1/next?subject=sub:me").await;
    assert_eq!(mine.data()["item"]["title"], "Mine");

    let unfiltered = api.get("/v1/next").await;
    assert_eq!(unfiltered.data()["item"]["title"], "Not mine");
}

/// The `id` of an item payload as a JSON value, for comparing against a response.
fn item_id_value(item: &serde_json::Value) -> serde_json::Value {
    item["id"].clone()
}

#[tokio::test]
async fn step_ids_are_stable_across_a_reread() {
    let api = TestApi::start().await;
    let item = api.create_item("Stable", &["one", "two"]).await;

    let read = api.get(&format!("/v1/items/{}", id_of(&item))).await;

    assert_eq!(
        ids_of(&read.data()["item"]["steps"]),
        ids_of(&item["steps"])
    );
}
