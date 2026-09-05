//! The completion rules, and the reorder semantics.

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
use support::{id_of, titles_of, TestApi};

// ---------------------------------------------------------------------------
// Completion
// ---------------------------------------------------------------------------

#[tokio::test]
async fn completing_the_last_pending_step_completes_the_item() {
    let api = TestApi::start().await;
    let item = api.create_item("Two steps", &["one", "two"]).await;
    let first = id_of(&item["steps"][0]);
    let second = id_of(&item["steps"][1]);

    let after_first = api.post_empty(&format!("/v1/steps/{first}/complete")).await;

    assert_eq!(after_first.status, StatusCode::OK);
    assert_eq!(after_first.data()["step"]["status"], "done");
    assert_eq!(after_first.data()["next_step"]["title"], "two");
    assert_eq!(after_first.data()["item"]["status"], "pending");

    let after_second = api
        .post_empty(&format!("/v1/steps/{second}/complete"))
        .await;

    // `next_step` being null and the item being done are the same fact, read in the same
    // transaction as the write — they cannot disagree.
    assert_eq!(after_second.data()["next_step"], serde_json::Value::Null);
    assert_eq!(after_second.data()["item"]["status"], "done");
    assert_eq!(after_second.data()["item"]["steps_done"], 2);
}

#[tokio::test]
async fn completing_an_item_completes_its_pending_steps() {
    let api = TestApi::start().await;
    let item = api
        .create_item("Sweep them up", &["one", "two", "three"])
        .await;

    let completed = api
        .post_empty(&format!("/v1/items/{}/complete", id_of(&item)))
        .await;

    assert_eq!(completed.data()["item"]["status"], "done");
    assert_eq!(completed.data()["item"]["steps_done"], 3);
    for step in completed.data()["item"]["steps"].as_array().unwrap() {
        assert_eq!(step["status"], "done");
    }
}

#[tokio::test]
async fn an_item_with_no_steps_can_be_completed_directly() {
    let api = TestApi::start().await;
    let item = api.create_item("Bare line", &[]).await;

    let completed = api
        .post_empty(&format!("/v1/items/{}/complete", id_of(&item)))
        .await;

    assert_eq!(completed.data()["item"]["status"], "done");
    assert_eq!(completed.data()["item"]["step_count"], 0);
}

#[tokio::test]
async fn reopening_an_item_leaves_its_steps_done() {
    let api = TestApi::start().await;
    let item = api
        .create_item("Finished then reopened", &["one", "two"])
        .await;
    api.post_empty(&format!("/v1/items/{}/complete", id_of(&item)))
        .await;

    let reopened = api
        .patch(
            &format!("/v1/items/{}", id_of(&item)),
            json!({ "status": "pending" }),
        )
        .await;

    assert_eq!(reopened.data()["item"]["status"], "pending");
    // The steps record what was actually done; reopening the item does not undo any of it.
    assert_eq!(reopened.data()["item"]["steps_done"], 2);
    for step in reopened.data()["item"]["steps"].as_array().unwrap() {
        assert_eq!(step["status"], "done");
    }
}

#[tokio::test]
async fn patching_a_step_to_done_runs_the_same_auto_completion_rule() {
    let api = TestApi::start().await;
    let item = api.create_item("One step", &["only"]).await;
    let step_id = id_of(&item["steps"][0]);

    let patched = api
        .patch(&format!("/v1/steps/{step_id}"), json!({ "status": "done" }))
        .await;

    // Two ways to say the same thing must mean the same thing.
    assert_eq!(patched.data()["step"]["status"], "done");
    assert_eq!(patched.data()["item"]["status"], "done");
}

#[tokio::test]
async fn reopening_a_step_reopens_a_finished_item() {
    let api = TestApi::start().await;
    let item = api.create_item("One step", &["only"]).await;
    let step_id = id_of(&item["steps"][0]);

    api.post_empty(&format!("/v1/steps/{step_id}/complete"))
        .await;

    let reopened = api
        .patch(
            &format!("/v1/steps/{step_id}"),
            json!({ "status": "pending" }),
        )
        .await;

    // A done item with an outstanding step would contradict itself.
    assert_eq!(reopened.data()["step"]["status"], "pending");
    assert_eq!(reopened.data()["item"]["status"], "pending");
}

#[tokio::test]
async fn appending_a_step_to_a_finished_item_reopens_it() {
    let api = TestApi::start().await;
    let item = api.create_item("Thought it was done", &["one"]).await;
    api.post_empty(&format!("/v1/items/{}/complete", id_of(&item)))
        .await;

    let appended = api
        .post(
            &format!("/v1/items/{}/steps", id_of(&item)),
            json!({ "steps": [{ "title": "one more thing" }] }),
        )
        .await;

    // Adding a step says there is more to do, so the useful reading is "not done after
    // all" rather than a rejection.
    assert_eq!(appended.status, StatusCode::CREATED);
    assert_eq!(appended.data()["item"]["status"], "pending");
}

#[tokio::test]
async fn deleting_the_last_pending_step_does_not_complete_the_item() {
    let api = TestApi::start().await;
    let item = api
        .create_item("Two steps", &["done one", "to be deleted"])
        .await;
    let first = id_of(&item["steps"][0]);
    let second = id_of(&item["steps"][1]);

    api.post_empty(&format!("/v1/steps/{first}/complete")).await;
    api.delete(&format!("/v1/steps/{second}")).await;

    let read = api.get(&format!("/v1/items/{}", id_of(&item))).await;

    // Removing a step is not doing it, so there is nothing to conclude from it.
    assert_eq!(read.data()["item"]["status"], "pending");
    assert_eq!(read.data()["item"]["step_count"], 1);
    assert_eq!(read.data()["item"]["steps_done"], 1);
}

#[tokio::test]
async fn completing_an_already_finished_item_is_idempotent() {
    let api = TestApi::start().await;
    let item = api.create_item("Done twice", &["one"]).await;

    let first = api
        .post_empty(&format!("/v1/items/{}/complete", id_of(&item)))
        .await;
    let again = api
        .post_empty(&format!("/v1/items/{}/complete", id_of(&item)))
        .await;

    assert_eq!(again.status, StatusCode::OK);
    assert_eq!(again.data()["item"]["status"], "done");
    // Nothing changed, so nothing was written — including the timestamp.
    assert_eq!(
        again.data()["item"]["updated_at"],
        first.data()["item"]["updated_at"]
    );
}

#[tokio::test]
async fn completing_an_already_finished_step_does_not_reclose_a_reopened_item() {
    let api = TestApi::start().await;
    let item = api.create_item("Reopened", &["one", "two"]).await;
    let first = id_of(&item["steps"][0]);

    api.post_empty(&format!("/v1/items/{}/complete", id_of(&item)))
        .await;
    api.patch(
        &format!("/v1/items/{}", id_of(&item)),
        json!({ "status": "pending" }),
    )
    .await;

    // The step is already done, so this changes nothing — and must therefore not complete
    // the item. The rules are gated on an actual transition, not on what was asked for.
    let repeated = api.post_empty(&format!("/v1/steps/{first}/complete")).await;

    assert_eq!(repeated.status, StatusCode::OK);
    assert_eq!(repeated.data()["step"]["status"], "done");
    assert_eq!(repeated.data()["item"]["status"], "pending");
}

// ---------------------------------------------------------------------------
// Ordering
// ---------------------------------------------------------------------------

#[tokio::test]
async fn a_full_reorder_applies_the_supplied_sequence() {
    let api = TestApi::start().await;
    let first = api.create_item("First", &[]).await;
    let second = api.create_item("Second", &[]).await;
    let third = api.create_item("Third", &[]).await;

    let reordered = api
        .post(
            "/v1/items/reorder",
            json!({ "item_ids": [id_of(&third), id_of(&first), id_of(&second)] }),
        )
        .await;

    assert_eq!(reordered.status, StatusCode::OK);
    assert_eq!(
        titles_of(&reordered.data()["items"]),
        vec!["Third", "First", "Second"]
    );

    // Renumbered from one, which also clears any accumulated midpoint drift.
    let items = reordered.data()["items"].as_array().unwrap();
    assert_eq!(items[0]["order"], 1.0);
    assert_eq!(items[1]["order"], 2.0);
    assert_eq!(items[2]["order"], 3.0);
}

#[tokio::test]
async fn a_partial_reorder_puts_the_omitted_items_after_the_named_ones() {
    let api = TestApi::start().await;
    api.create_item("A", &[]).await;
    api.create_item("B", &[]).await;
    let third = api.create_item("C", &[]).await;
    api.create_item("D", &[]).await;

    // Naming one id is how a caller says "move this to the top".
    let reordered = api
        .post("/v1/items/reorder", json!({ "item_ids": [id_of(&third)] }))
        .await;

    // C leads; A, B, D keep their order relative to each other and follow.
    assert_eq!(
        titles_of(&reordered.data()["items"]),
        vec!["C", "A", "B", "D"]
    );
}

#[tokio::test]
async fn a_reorder_covers_done_items_too() {
    let api = TestApi::start().await;
    let first = api.create_item("Finished", &[]).await;
    let second = api.create_item("Outstanding", &[]).await;
    api.post_empty(&format!("/v1/items/{}/complete", id_of(&first)))
        .await;

    let reordered = api
        .post("/v1/items/reorder", json!({ "item_ids": [id_of(&second)] }))
        .await;

    // The order is a property of the workspace's whole list, not of the pending part of
    // it, so a reorder returns and renumbers both.
    assert_eq!(
        titles_of(&reordered.data()["items"]),
        vec!["Outstanding", "Finished"]
    );
}

#[tokio::test]
async fn a_reorder_naming_an_unknown_item_changes_nothing() {
    let api = TestApi::start().await;
    let first = api.create_item("First", &[]).await;
    api.create_item("Second", &[]).await;

    let rejected = api
        .post(
            "/v1/items/reorder",
            json!({
                "item_ids": [id_of(&first), "3b7d5f21-8e44-4c19-b2a6-0f5c8d3e7a92"],
            }),
        )
        .await;

    rejected.assert_error(StatusCode::BAD_REQUEST, "bad_request");
    assert!(rejected.error_message().contains("is not in workspace"));

    // The whole reorder failed, so the existing order is untouched.
    let listed = api.get("/v1/items").await;
    assert_eq!(titles_of(&listed.data()["items"]), vec!["First", "Second"]);
}

#[tokio::test]
async fn a_reorder_cannot_reach_an_item_in_another_workspace() {
    let owner = TestApi::start().await;
    let stranger = TestApi::start().await;

    let theirs = owner.create_item("Theirs", &[]).await;
    let mine = stranger.create_item("Mine", &[]).await;

    let rejected = stranger
        .post(
            "/v1/items/reorder",
            json!({ "item_ids": [id_of(&mine), id_of(&theirs)] }),
        )
        .await;

    rejected.assert_error(StatusCode::BAD_REQUEST, "bad_request");
}

#[tokio::test]
async fn a_reorder_rejects_a_repeated_id() {
    let api = TestApi::start().await;
    let item = api.create_item("Only one", &[]).await;

    let rejected = api
        .post(
            "/v1/items/reorder",
            json!({ "item_ids": [id_of(&item), id_of(&item)] }),
        )
        .await;

    // A repeated id has no single correct position, so it is rejected rather than resolved
    // by a rule nobody would guess.
    rejected.assert_error(StatusCode::BAD_REQUEST, "bad_request");
    assert!(rejected.error_message().contains("more than once"));
}

#[tokio::test]
async fn a_reorder_rejects_an_empty_list() {
    let api = TestApi::start().await;

    let rejected = api
        .post("/v1/items/reorder", json!({ "item_ids": [] }))
        .await;

    rejected.assert_error(StatusCode::BAD_REQUEST, "bad_request");
}

#[tokio::test]
async fn steps_reorder_the_same_way_items_do() {
    let api = TestApi::start().await;
    let item = api.create_item("Out of sequence", &["a", "b", "c"]).await;
    let third = id_of(&item["steps"][2]);

    let reordered = api
        .post(
            &format!("/v1/items/{}/steps/reorder", id_of(&item)),
            json!({ "step_ids": [third] }),
        )
        .await;

    assert_eq!(reordered.status, StatusCode::OK);
    assert_eq!(titles_of(&reordered.data()["steps"]), vec!["c", "a", "b"]);

    let steps = reordered.data()["steps"].as_array().unwrap();
    assert_eq!(steps[0]["order"], 1.0);
    assert_eq!(steps[1]["order"], 2.0);
    assert_eq!(steps[2]["order"], 3.0);
}

#[tokio::test]
async fn a_step_reorder_cannot_name_a_step_from_another_item() {
    let api = TestApi::start().await;
    let first = api.create_item("First item", &["a"]).await;
    let second = api.create_item("Second item", &["b"]).await;

    let rejected = api
        .post(
            &format!("/v1/items/{}/steps/reorder", id_of(&first)),
            json!({ "step_ids": [id_of(&second["steps"][0])] }),
        )
        .await;

    rejected.assert_error(StatusCode::BAD_REQUEST, "bad_request");
    assert!(rejected.error_message().contains("does not belong to item"));
}

#[tokio::test]
async fn reordering_steps_changes_which_one_comes_next() {
    let api = TestApi::start().await;
    let item = api
        .create_item("Wrong sequence", &["do second", "do first"])
        .await;
    let should_be_first = id_of(&item["steps"][1]);

    api.post(
        &format!("/v1/items/{}/steps/reorder", id_of(&item)),
        json!({ "step_ids": [should_be_first] }),
    )
    .await;

    let focus = api.get("/v1/next").await;

    assert_eq!(focus.data()["next_step"]["title"], "do first");
}
