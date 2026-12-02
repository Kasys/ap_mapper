# Floor endpoints implementation plan

**Status:** Temporary plan for review  
**Task branch:** `feature/floors-endpoints`  
**Scope:** Implement the five basic Floor CRUD endpoints. Floor-plan upload, retrieval, and standalone deletion remain a separate task.

This document records the agreed behavior and proposed implementation sequence so the plan remains available while work continues. It is not a replacement for the API contract in [`openapi.json`](openapi.json). Update the OpenAPI specification when implementation changes the externally visible contract.

## Existing project conventions

- Use the existing Axum, SQLx, Utoipa, and shared API infrastructure.
- Follow the AP endpoint implementations for handler structure and database access where their semantics match.
- Use `ApiResult<T>` and `ApiError` from `src/api/error.rs`.
- Keep the database schema authoritative for relationships and constraints.
- Exercise the real router with the in-memory SQLite test helpers in `tests/common/`.
- Review existing tests and add, change, or remove coverage as appropriate. Keep `docs/tests.md` accurate.

Relevant references: [`api.md`](api.md), [`api_types.md`](api_types.md), [`api_implementation.md`](api_implementation.md), [`tests.md`](tests.md), and [`development-workflow.md`](development-workflow.md).

## Endpoint behavior

### `POST /floors` — Create

- Accept the existing `CreateFloorRequest` fields: `name`, optional `description`, and `level`.
- Persist the new floor.
- Return `201 Created` with the complete `FloorResponse`.
- A newly created floor has no associated access points and no floor plan.

### `GET /floors` — List

- Return the existing `FloorsResponse` containing floor summaries.
- Order floors by `name ASC`, then `level ASC`.
- Duplicate floor names are allowed.

### `GET /floors/{id}` — Get

- Return the complete `FloorResponse`, including compact summaries of associated access points.
- Return `404 Not Found` when the floor does not exist.

### `PATCH /floors/{id}` — Update

- Update only fields supplied in the existing `UpdateFloorRequest`.
- Preserve the three-state semantics for nullable `description`:
  - Omitted: leave the stored value unchanged.
  - `null`: clear the stored value.
  - String: set the new value.
- Return the updated complete `FloorResponse`.
- Return `404 Not Found` when the floor does not exist.

### `DELETE /floors/{id}` — Delete

Delete the floor and its associated floor plan. Access-point and BSSID deletion is controlled by two query parameters:

- `delete_access_points` defaults to `false`.
- `delete_bssids` defaults to `false` and is valid only when `delete_access_points=true`.

| `delete_access_points` | `delete_bssids` | Behavior |
|---|---|---|
| `false` | `false` | Delete the floor; preserve APs and BSSIDs, unlinking the APs from the floor. |
| `true` | `false` | Delete the floor and its APs; preserve BSSIDs and unlink them from their APs. |
| `true` | `true` | Delete the floor, its APs, and those APs' BSSIDs. |
| `false` | `true` | Reject with `400 Bad Request`. |

Use a database transaction for the database changes so a failed deletion does not leave partially deleted relationships. The floor-plan storage mechanism is not yet implemented; determine how its associated data is removed and how storage failures are handled when implementing this behavior. A SQLite transaction alone cannot make an external file deletion atomic.

Return `204 No Content` on success and `404 Not Found` when the floor does not exist.

## Test plan

Add a dedicated `tests/api/floors.rs` integration-test module, following the existing test infrastructure and conventions.

Cover at least:

- Create: required and optional fields, response shape, and persisted values.
- List: empty and populated results, ordering by name and then level, and duplicate names.
- Get: complete floor response and associated AP summaries; missing floor.
- Update: individual and combined changes; omitted, null, and supplied description; missing floor.
- Delete: each valid option combination; invalid option combination; missing floor; database state of floors, APs, and BSSIDs after each operation; floor-plan cleanup when supported by the storage implementation.

Review existing tests for changed or obsolete expectations. Preserve valid coverage, change assertions where the contract changes, and remove tests only when their behavior is no longer valid or their coverage is genuinely redundant. Update `docs/tests.md` to reflect the resulting test inventory.

## Proposed implementation sequence

1. Implement and test create, list, get, and update.
2. Implement and test delete, including its query options and relationship behavior.
3. Regenerate and verify `docs/openapi.json`.
4. Run relevant Rust checks and the full test suite where the environment permits.
5. Update `docs/api_implementation.md` and `docs/tests.md` to reflect the completed work.

## Review boundary

This document records the agreed behavior and a proposed implementation approach. It does not authorize implementation by itself. Begin implementation only after the user approves the plan.
