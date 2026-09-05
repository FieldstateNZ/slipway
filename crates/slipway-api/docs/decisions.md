# Decisions

Where the v0.1 specification was silent, ambiguous, or self-contradictory, and
what this implementation does instead. Each entry says what the spec said, what
was chosen, and why — so a future change is a decision rather than a discovery.

## 1. `order` is stored as `sort_order`

**Spec:** the field is named `order` on both items and steps.

**Chosen:** the column is `sort_order`; the JSON field is still `order`.

`ORDER` is a reserved word in SQL. A column literally named `order` would need
quoting at every use site, and one missed pair of quotes is a syntax error found
at run time. The rename stops at the response models, so the wire format matches
the spec exactly.

## 2. A partial reorder renumbers the whole scope

**Spec:** "Ids omitted from the array keep their existing order and are sorted
after the supplied set."

Taken literally this is impossible: keeping an existing position and moving
behind the supplied block are different instructions. If the supplied ids become
1, 2, 3 and an omitted item keeps its old position of 2, the list has no defined
order.

**Chosen:** omitted ids keep their order **relative to each other**, and the
whole group is renumbered to sit after every id the caller named. So the scope is
renumbered `1..n` on every reorder — which also clears any midpoint drift the
list has accumulated.

Ties in `sort_order` (nothing prevents a caller patching two rows to the same
value) are broken by `created_at`, then `id`. The rule is in
`services/support/reorder_plan.rs`, as a pure function with unit tests, because
it is the semantics most likely to be misremembered.

## 3. Reopening a step reopens its item

**Spec:** silent. It defines auto-completion downward ("when the last pending
step of an item is completed, the item is set to `done`") and says reopening an
*item* leaves its steps untouched, but says nothing about reopening a step.

**Chosen:** setting a `done` step back to `pending` reopens a `done` parent item.

The invariant the spec's rules imply is *a `done` item never has a pending step*.
Reopening a step would otherwise break it, leaving an item claiming to be
finished with outstanding work under it. Note the asymmetry is deliberate and
consistent: item `done` ⇒ no pending steps, but not the converse, so an item
whose steps are all done may still be `pending`.

## 4. Appending a pending step to a `done` item reopens it

**Spec:** silent.

**Chosen:** the item reopens, and the response includes the item so the caller
sees it.

Same invariant as above. The alternative — rejecting the append with a `409` — is
defensible, but a caller adding a step to a finished item is stating that there
is more to do, and "this item is not done after all" is the useful reading of
that.

## 5. Deleting the last pending step does **not** complete the item

**Spec:** silent. Auto-completion is defined on *completing* a step.

**Chosen:** nothing happens to the item's status.

Removing a step is not doing it, so there is nothing to conclude. The resulting
state — a pending item whose remaining steps are all done — is the same one a
reopened item is in, which the invariant permits. Completing the item is one
call away and remains the caller's decision.

## 6. `subject` is required on create, optional on patch

**Spec:** subject is "required on every write", yet `PATCH /v1/items/{id}` lists
it among the fields that may be updated.

**Chosen:** required on `POST /v1/items`; optional on `PATCH`, where omitting it
means "leave it alone" like every other patch field.

The endpoint definitions are the more specific statement, and requiring the
subject on every reorder and completion call would be onerous without making
anything safer — nothing authenticates it.

## 7. A step in another workspace is a `404`, not a `403`

**Spec:** steps are addressed globally (`PATCH /v1/steps/{id}`) and "never
addressed outside their item's workspace", but the failure is unspecified.

**Chosen:** `404 not_found`, phrased identically to a step that does not exist.

A distinguishable error would make "does this id exist somewhere else?"
answerable from outside the workspace, which is a way to enumerate other
workspaces' contents. The check happens in exactly one place,
`services/support/step_lookup::require_step`.

## 8. Unknown workspace is a `400`; a missing workspace *resource* is a `404`

**Spec:** "Missing or unknown workspace → `400`" for scoped requests; nothing
explicit for the workspace endpoints themselves.

**Chosen:** both, distinguished by which is being addressed. On a scoped request
an unknown workspace is a `400` — it is part of how the request is addressed,
like a missing header. On `PATCH`/`DELETE /v1/workspaces/{id}`, where the
workspace *is* the resource, a missing one is a `404`.

## 9. Completion is idempotent

**Spec:** silent on completing something already `done`.

**Chosen:** succeeds, changes nothing, returns current state. No `409`.

A gateway retrying a call whose response it did not see should not have to tell
"already done" from "failed", and there is no state a second completion could
corrupt. Consistently, the status rules are gated on an actual **transition**: a
patch setting an already-`done` step to `done` does not complete the parent item,
so a no-op write cannot silently close a reopened item.

## 10. Responses are supersets of what the spec shows

**Spec:** shows abbreviated example bodies — the complete-step response, for
instance, shows `item` as `{ "id": …, "status": "done" }`.

**Chosen:** those places return the full item summary (with tallies and
timestamps), and `POST /v1/items/{id}/steps` and `PATCH /v1/steps/{id}` also
return the parent item, which the spec does not mention.

Every documented field is present with the documented meaning; the additions
exist because the reopen rules (3 and 4) can change an item's status as a side
effect of a step operation, and a caller needs to be able to see that without a
second read.

Two further additions: `created_at` and `updated_at` appear on every entity
(they are in the spec's data model, just not its examples), and reorder returns
the reordered list rather than `204`.

## 11. Reorder returns every item in the workspace, in any status

**Spec:** does not specify a response body for the reorder endpoints.

**Chosen:** the full reordered list — items in any status for the item reorder,
all of an item's steps for the step reorder.

The order is a property of the whole list, not of its pending part, and a reorder
renumbers all of it. Returning what the caller can already fetch with
`?status=all` keeps the two consistent.

## 12. Bounds the spec does not give

Unspecified limits have to be *something*; these are the numbers, all of which
return `400` when exceeded:

| Bound                        | Value    | Reason                                             |
| ---------------------------- | -------- | -------------------------------------------------- |
| Steps per request            | 500      | Keeps one call from becoming an unbounded transaction. |
| Ids per reorder              | 5 000    | A reorder renumbers its scope under a row lock.     |
| Step body                    | 50 000 characters | Finite rows, with a field-specific message rather than a flat body-size rejection. |
| Title                        | 500 characters | |
| Subject, project, workspace name | 200 characters | |
| Workspace id                 | 64 characters | |

## 13. Rejections that the spec leaves open

- **Unknown JSON fields are rejected** (`400`), not ignored. For a caller that
  cannot read the source, a rejected typo is far cheaper than a write that
  appears to succeed while dropping half the payload.
- **Unknown query parameters are rejected** for the same reason: `?statuss=done`
  silently returning the default pending list is the dangerous failure.
- **Repeated ids in a reorder are rejected** — a repeated id has no single
  correct position.
- **An empty `steps` array on append is rejected**; appending nothing is a
  mistake worth reporting. (An empty or absent `steps` on *create* is fine — that
  is a bare item.)
- **Blank strings are rejected** wherever `null` is the way to say "none", so
  `body: null` and `project: null` are the only representations of absence.

## 14. Deliberately not built

`GET /health`. Out of the specified surface, and adding endpoints a spec did not
ask for is how a v0.1 surface stops being reviewable. Worth adding when there is
a deployment target with a probe to satisfy — at which point it should also cover
database reachability, which is the only interesting thing it could report.
