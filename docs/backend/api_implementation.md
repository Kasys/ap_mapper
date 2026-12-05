# API implementation roadmap

This document tracks implementation progress. It is not an API specification.

The authoritative API contract is [`openapi.json`](openapi.json). Check it for current paths, methods, parameters, schemas, and documented responses. Check the Rust handlers to determine whether an operation is implemented; an operation appearing in OpenAPI does not by itself mean that its handler is complete.

## Status legend

- **Done** – Implemented in the source code.
- **In progress** – Partially implemented; behavior or tests are incomplete.
- **Not started** – Handler is still a placeholder or implementation has not begun.

## Current progress

### Access points

| Operation | Status | Implementation |
|---|---|---|
| Create | Done | `src/api/aps/create.rs` |
| List | Done | `src/api/aps/list.rs` |
| Get | Done | `src/api/aps/get.rs` |
| Update | Done | `src/api/aps/update.rs` |
| Delete | Done | `src/api/aps/delete.rs` |

The five basic AP operations have integration tests in `tests/api/aps.rs`.

### BSSID assignments

| Operation | Status | Implementation |
|---|---|---|
| Assign | Done | `src/api/aps/bssids/assign.rs` |
| Get assignment | Done | `src/api/aps/bssids/get.rs` |
| Delete or unassign | Done | `src/api/aps/bssids/delete.rs` |

The three operations are implemented and covered by integration tests. Assignment validates MAC addresses, creates or updates an unassigned/already-associated BSSID, and moves an existing assignment from another AP when explicitly assigned to the new AP. Deleting an assignment unlinks the BSSID by default; the `delete_bssid=true` query parameter deletes the BSSID record instead.

### Floors

| Operation | Status | Implementation |
|---|---|---|
| Create | Done | `src/api/floors/create.rs` |
| List | Done | `src/api/floors/list.rs` |
| Get | Done | `src/api/floors/get.rs` and `src/api/floors/service.rs` |
| Update | Done | `src/api/floors/update.rs` |
| Delete | Done | `src/api/floors/delete.rs` |

The five Floor CRUD endpoints are implemented and covered by integration tests in `tests/api/floors.rs`. Floor deletion preserves and unlinks APs by default; optional query parameters allow deleting APs and, hierarchically, their BSSIDs.

### Floor plans

| Operation | Status | Implementation |
|---|---|---|
| Upload | Done | `src/api/floors/plan/upload.rs` |
| Get | Done | `src/api/floors/plan/get.rs` |
| Delete | Done | `src/api/floors/plan/delete.rs` |

The endpoints store images under `/data/floorplans`, persist public URLs, support replacement and retrieval, and remove files on standalone or floor deletion. The application serves files through `/floorplans`. Integration coverage lives in `tests/api/floor_plans.rs`.

### Error descriptions

| Operation | Status | Implementation |
|---|---|---|
| Get error description | Done | `src/api/errors/mod.rs` |

The public `GET /errors/{code}` route returns a JSON description for each stable error identifier. Error response `type` values use the same relative path, and unknown identifiers return 404.

### Live Wi-Fi scanning

| Operation | Status | Implementation |
|---|---|---|
| SSE scan stream | In progress | `src/api/scan/mod.rs` |
| Shared scanner lifecycle and cross-platform Wi-Fi scanning | In progress | `src/scan.rs` |

The initial backend implementation streams complete snapshots and scan errors through `GET /api/scan`. It uses `kawaiifi` to select the default Wi-Fi interface and perform scans on Windows, Linux, and macOS. Adapter selection and scan behavior still require verification on each platform with Wi-Fi hardware. Frontend integration is not included.

## Related documentation

- [`openapi.json`](openapi.json) – Authoritative API contract.
- [`api.md`](api.md) – Domain concepts and API design principles.
- [`api_types.md`](api_types.md) – Source-code reference for shared API types and infrastructure.
- [`tests.md`](tests.md) – Integration testing conventions.
- [`documentation.md`](documentation.md) – Rustdoc conventions and documentation-maintenance requirements.
- [`../agent.md`](../agent.md) – Project premise and cross-cutting guidance.
- [`agent.md`](agent.md) – Backend architecture and sources of truth.
- [`development.md`](development.md) – Backend build, database, Cargo, and OpenAPI workflow.
