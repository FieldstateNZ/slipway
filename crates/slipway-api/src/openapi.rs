//! The OpenAPI 3.1 document served at `/v1/openapi.json`.
//!
//! This document is a deliverable, not a by-product. AI write access to Slipway is
//! provided by a generic gateway that sits in front of this service and has no
//! hand-written adapter for it — so whatever the gateway can do is whatever this
//! document says, and an operation with a vague description is an operation that will
//! be called wrongly.
//!
//! It is generated from the code by `utoipa`: the paths come from the
//! `#[utoipa::path]` attributes on the handlers, the schemas from `ToSchema` derives
//! on the request and response models, and the field descriptions from their rustdoc.
//! Nothing here is maintained separately from the thing it describes, which is the
//! only arrangement in which the two cannot drift.
//!
//! The tests at the bottom assert the properties the gateway depends on, so a new
//! operation that forgets its `operationId`, its description, or the workspace header
//! fails the build rather than shipping.

use utoipa::OpenApi;

use crate::envelope::Data;
use crate::errors::{ErrorBody, ErrorCode, ErrorEnvelope};
use crate::handlers;
use crate::models::item_id::ItemId;
use crate::models::requests::{
    CreateItemRequest, CreateStepsRequest, CreateWorkspaceRequest, NewStep, ReorderItemsRequest,
    ReorderStepsRequest, UpdateItemRequest, UpdateStepRequest, UpdateWorkspaceRequest,
};
use crate::models::responses::payloads::{
    CompleteStepPayload, CreatedStepsPayload, ItemPayload, ItemsPayload, NextPayload, StepPayload,
    StepsPayload, WorkspacePayload, WorkspacesPayload,
};
use crate::models::responses::{
    ItemResponse, ItemSummaryResponse, StepResponse, WorkspaceResponse,
};
use crate::models::status::Status;
use crate::models::status_filter::StatusFilter;
use crate::models::step_id::StepId;

/// What the document says about the service as a whole.
const API_DESCRIPTION: &str = "\
A task list where every item can carry an ordered walkthrough of steps.

**Read this first.** Three things decide whether a call does what you meant:

1. **Every item and step operation is scoped to exactly one workspace**, named by the \
`X-Slipway-Workspace` header (or a `workspace` query parameter, or a `workspace` field \
in the body — body wins, then query, then header). Nothing is shared between \
workspaces, and naming one that does not exist fails with `400`. Call `list_workspaces` \
if you do not know which ids exist.
2. **`list_items` returns only pending items by default.** Finished work is excluded \
unless you pass `status=done` or `status=all`.
3. **Completion cascades.** Completing an item completes its pending steps; completing \
an item's last pending step completes the item. Reopening a step reopens its item. \
Deleting a step never changes the item's status.

Successful responses are wrapped as `{ \"data\": … }`; failures as \
`{ \"error\": { \"code\", \"message\" } }`, where the HTTP status always mirrors `code`. \
`204` responses carry no body.

There is no authentication or authorization in v0.1. The `subject` field on an item \
records which identity it belongs to and is filterable, but it is supplied by the caller \
and never verified — treat it as a label, not a permission.";

/// The generated OpenAPI document.
#[derive(OpenApi)]
#[openapi(
    info(
        title = "Slipway API",
        version = "0.1.0",
        description = API_DESCRIPTION,
        license(name = "Apache-2.0", url = "https://www.apache.org/licenses/LICENSE-2.0"),
    ),
    paths(
        handlers::get_openapi::get_openapi,
        handlers::list_workspaces::list_workspaces,
        handlers::create_workspace::create_workspace,
        handlers::update_workspace::update_workspace,
        handlers::delete_workspace::delete_workspace,
        handlers::list_items::list_items,
        handlers::get_item::get_item,
        handlers::create_item::create_item,
        handlers::update_item::update_item,
        handlers::delete_item::delete_item,
        handlers::complete_item::complete_item,
        handlers::reorder_items::reorder_items,
        handlers::create_steps::create_steps,
        handlers::update_step::update_step,
        handlers::delete_step::delete_step,
        handlers::complete_step::complete_step,
        handlers::reorder_steps::reorder_steps,
        handlers::get_next::get_next,
    ),
    components(schemas(
        Data<WorkspacesPayload>,
        Data<WorkspacePayload>,
        Data<ItemsPayload>,
        Data<ItemPayload>,
        Data<StepsPayload>,
        Data<CreatedStepsPayload>,
        Data<StepPayload>,
        Data<CompleteStepPayload>,
        Data<NextPayload>,
        ErrorEnvelope,
        ErrorBody,
        ErrorCode,
        WorkspaceResponse,
        ItemResponse,
        ItemSummaryResponse,
        StepResponse,
        Status,
        StatusFilter,
        ItemId,
        StepId,
        CreateWorkspaceRequest,
        UpdateWorkspaceRequest,
        CreateItemRequest,
        UpdateItemRequest,
        ReorderItemsRequest,
        CreateStepsRequest,
        UpdateStepRequest,
        ReorderStepsRequest,
        NewStep,
    )),
    tags(
        (name = "workspaces", description = "Hard partitions of the list. Start here to discover the ids every other operation needs."),
        (name = "items", description = "Lines on the list. Scoped to one workspace."),
        (name = "steps", description = "Ordered instructions under an item. Addressed globally, but never reachable across a workspace boundary."),
        (name = "focus", description = "One question — what should be done next — answered in one call."),
        (name = "meta", description = "This document."),
    ),
)]
pub struct ApiDoc;

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use serde_json::Value;

    use super::*;
    use crate::extract::WORKSPACE_HEADER;

    /// The method keys utoipa can emit inside a path item. Anything else there —
    /// `summary`, `parameters` — is not an operation.
    const METHODS: [&str; 7] = ["get", "put", "post", "delete", "options", "head", "patch"];

    /// The operations that take no workspace: the document itself, and the workspace
    /// endpoints, where the workspace *is* the resource. Everything else must declare
    /// the header, and adding to this list is a deliberate edit rather than something
    /// a new handler can drift into.
    const UNSCOPED: [&str; 5] = [
        "get_openapi",
        "list_workspaces",
        "create_workspace",
        "update_workspace",
        "delete_workspace",
    ];

    /// The operations that accept no input — no body, no query, no path, no workspace —
    /// and so have no way to be called wrongly by the client.
    const NO_CLIENT_ERROR: [&str; 2] = ["get_openapi", "list_workspaces"];

    /// The document as a gateway will actually receive it.
    ///
    /// Asserted against the serialised JSON rather than `utoipa`'s typed model on
    /// purpose: the JSON is the contract, and a test written against the typed model
    /// can pass while the emitted document says something else.
    fn document() -> Value {
        serde_json::to_value(ApiDoc::openapi()).expect("the document should serialise")
    }

    /// Every operation in the document, paired with its path and method.
    fn operations() -> Vec<(String, String, Value)> {
        let document = document();
        let paths = document["paths"]
            .as_object()
            .expect("the document should have paths")
            .clone();

        let mut found = Vec::new();
        for (path, item) in paths {
            let entries = item
                .as_object()
                .expect("a path item should be an object")
                .clone();
            for (method, operation) in entries {
                if METHODS.contains(&method.as_str()) {
                    found.push((path.clone(), method, operation));
                }
            }
        }

        assert!(
            !found.is_empty(),
            "the document should describe some operations"
        );

        found
    }

    /// A required string field of an operation.
    fn text(operation: &Value, field: &str, path: &str, method: &str) -> String {
        operation[field]
            .as_str()
            .unwrap_or_else(|| panic!("{method} {path} has no {field}"))
            .to_owned()
    }

    #[test]
    fn the_document_is_openapi_3_1() {
        // The gateway cares that this is 3.1.x rather than 3.0: the two differ on how
        // nullable types are expressed and on whether `$ref` may carry siblings, and a
        // parser told the wrong version reads the schemas wrongly.
        let version = document()["openapi"]
            .as_str()
            .expect("the document should state its version")
            .to_owned();

        assert!(
            version.starts_with("3.1"),
            "expected an OpenAPI 3.1 document, got {version}"
        );
    }

    #[test]
    fn every_operation_has_a_stable_verb_noun_operation_id() {
        for (path, method, operation) in operations() {
            let id = text(&operation, "operationId", &path, &method);

            assert!(
                id.contains('_') && id.chars().all(|c| c.is_ascii_lowercase() || c == '_'),
                "{method} {path} has operationId {id:?}, which is not snake_case verb_noun"
            );
        }
    }

    #[test]
    fn every_operation_is_documented_for_a_machine_caller() {
        for (path, method, operation) in operations() {
            let summary = text(&operation, "summary", &path, &method);
            let description = text(&operation, "description", &path, &method);

            assert!(
                !summary.trim().is_empty(),
                "{method} {path} has a blank summary"
            );

            // A description that merely restates the summary tells a caller nothing
            // about *when* to reach for the operation, which is the whole point.
            assert!(
                description.len() > summary.len(),
                "{method} {path} has a description no longer than its summary"
            );
        }
    }

    #[test]
    fn every_scoped_operation_declares_the_workspace_header() {
        let unscoped: BTreeSet<&str> = UNSCOPED.into_iter().collect();

        for (path, method, operation) in operations() {
            let id = operation["operationId"]
                .as_str()
                .unwrap_or_default()
                .to_owned();
            if unscoped.contains(id.as_str()) {
                continue;
            }

            let declares_header = operation["parameters"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|parameter| {
                    parameter["name"] == WORKSPACE_HEADER && parameter["in"] == "header"
                });

            assert!(
                declares_header,
                "{method} {path} ({id}) is workspace-scoped but does not declare the \
                 {WORKSPACE_HEADER} header"
            );
        }
    }

    #[test]
    fn every_operation_documents_its_failure_shape() {
        for (path, method, operation) in operations() {
            let responses = operation["responses"]
                .as_object()
                .unwrap_or_else(|| panic!("{method} {path} documents no responses"))
                .clone();
            let statuses: Vec<String> = responses.keys().cloned().collect();

            assert!(
                statuses.iter().any(|status| status.starts_with('2')),
                "{method} {path} documents no success response"
            );

            // Every operation can fail with `internal`, so every operation documents
            // it. Otherwise one of the four published error codes would appear in the
            // enum without any operation admitting it can be returned.
            assert!(
                statuses.iter().any(|status| status == "500"),
                "{method} {path} documents no 500 response"
            );

            // Two operations take no input at all and so have nothing to reject with a
            // 4xx: the document itself, and the unfiltered workspace listing.
            if NO_CLIENT_ERROR.contains(&operation["operationId"].as_str().unwrap_or_default()) {
                continue;
            }

            assert!(
                statuses.iter().any(|status| status.starts_with('4')),
                "{method} {path} documents no client-error response"
            );
        }
    }

    #[test]
    fn the_error_code_enum_is_published_with_all_four_codes() {
        let rendered = document();
        let codes = &rendered["components"]["schemas"]["ErrorCode"]["enum"];

        let listed: BTreeSet<String> = codes
            .as_array()
            .expect("ErrorCode should be published as an enum")
            .iter()
            .map(|value| value.as_str().unwrap_or_default().to_owned())
            .collect();

        assert_eq!(
            listed,
            ["bad_request", "conflict", "internal", "not_found"]
                .into_iter()
                .map(str::to_owned)
                .collect::<BTreeSet<String>>()
        );
    }

    #[test]
    fn response_fields_carry_descriptions() {
        let rendered = document();

        // Spot-checks the two schemas a caller reads most, including `subject`, which
        // the spec calls out by name: it must say what it is and that writes require it.
        for schema in ["ItemResponse", "ItemSummaryResponse"] {
            let properties = rendered["components"]["schemas"][schema]["properties"]
                .as_object()
                .unwrap_or_else(|| panic!("{schema} should publish properties"));

            for (field, definition) in properties {
                let description = definition["description"].as_str().unwrap_or_default();
                assert!(
                    !description.trim().is_empty(),
                    "{schema}.{field} has no description"
                );
            }
        }

        let subject = rendered["components"]["schemas"]["CreateItemRequest"]["properties"]
            ["subject"]["description"]
            .as_str()
            .unwrap_or_default()
            .to_lowercase();

        assert!(
            subject.contains("identity") && subject.contains("required"),
            "CreateItemRequest.subject must describe the identity it belongs to and that \
             it is required on write; got {subject:?}"
        );
    }
}
