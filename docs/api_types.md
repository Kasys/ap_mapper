# Backend and API code reference

This document is a navigation aid for the current source code. It explains where shared definitions live and when to use them; it is not a replacement for the implementation.

When exact behavior or fields matter, inspect the referenced Rust source. For the externally visible API contract, use [`openapi.json`](openapi.json).

## API structure

The API is organized under `src/api/`.

| Location | Responsibility |
|---|---|
| `src/api/mod.rs` | Defines `ApiDoc`, assembles `/api` resource routes and root-level error descriptions, and builds the application router with static floor-plan serving |
| `src/api/state.rs` | Shared application state |
| `src/api/error.rs` | Handler result, API errors, error codes, and serialized error responses and descriptions |
| `src/api/errors/mod.rs` | Public JSON descriptions for stable API error identifiers |
| `src/api/types.rs` | Types shared by multiple API resources |
| `src/api/aps/` | Access-point routes, handlers, service logic, and types |
| `src/api/bssids/` | Shared BSSID types, MAC normalization, and persistence service |
| `src/api/floors/` | Floor routes, handlers, and types |
| `src/api/scan/mod.rs` | Live scan SSE endpoint |
| `src/scan.rs` | Shared scanner lifecycle, scan events, and cross-platform `kawaiifi` scanning |
| `src/api/floors/plan/` | Floor-plan resource handlers |

Resource-specific modules generally keep their request and response types in a `types.rs` file and their endpoint handlers in files named after the operation.

## Shared handler infrastructure

### Application state — `src/api/state.rs`

Use `AppState` for state shared by API handlers. It contains the SQLx `SqlitePool`, the floor-plan storage directory, and the shared `Scanner`. Production code uses `AppState::new`; tests can use `AppState::with_floor_plan_dir` to isolate files.

### Handler result — `src/api/error.rs`

Handlers that use the shared API error infrastructure should return:

- `ApiResult<T>`: an alias for `Result<T, ApiError>`.
- `ApiError`: carries an `ErrorCode`, a detail message, and optional field errors.

Create errors with `ApiError::new`. Use `with_errors` when the response should include field-level details. `ApiError` implements Axum's `IntoResponse`, so handlers can return it directly.

### Error definitions and OpenAPI responses — `src/api/error.rs`

The `define_error_codes!` macro defines the `ErrorCode` variants and generates the `error_codes` module used by Utoipa endpoint declarations.

When adding an API error:

1. Prefer an existing `ErrorCode` if it describes the failure correctly.
2. Otherwise add a variant through `define_error_codes!`.
3. Use the generated `error_codes::Variant` in the endpoint's Utoipa `responses` declaration.
4. Return the corresponding `ApiError` from the handler.

The problem-details response body is represented by `ApiErrorResponse`; field-level details use `FieldError`. `ErrorCode` also parses its public kebab-case identifier through Strum's `EnumString` derive. The `GET /errors/{code}` route in `src/api/errors/mod.rs` returns a small JSON description represented by `ErrorDescription`. Error responses use the matching relative path as their `type` value.

## Shared and resource-specific data types

| Type | Definition | Use |
|---|---|---|
| `Position` | `src/api/types.rs` | Shared `x`/`y` coordinates |
| `Bssid` | `src/api/bssids/types.rs` | Wireless-interface identity and configured metadata |
| `AccessPointResponse` | `src/api/aps/types.rs` | Complete AP representation, including BSSIDs |
| `AccessPointSummary` | `src/api/aps/types.rs` | Compact AP representation used by other resources |
| `FloorResponse` | `src/api/floors/types.rs` | Floor representation, including compact associated AP data |

Keep types shared across resources in `src/api/types.rs` or the appropriate shared resource module. Keep AP-only and floor-only types in their respective resource modules. Reuse an existing type when its semantics match instead of creating a duplicate.

Request types are generally defined alongside their endpoint handlers when they are specific to one operation. Check the existing resource module before introducing another shared type.

## Routing

`src/api/mod.rs` creates the root `OpenApiRouter`, attaches the generated OpenAPI document, and nests resource routers under `/api`. The public `/errors/{code}` descriptions are mounted outside that prefix, as is the `/floorplans` `ServeDir` service. `app_router` returns the router together with the OpenAPI document.

Each resource module exposes a router assembled from its endpoint handlers using `utoipa_axum`. Keep route definitions close to the handlers they expose. Follow the existing router composition pattern rather than maintaining a separate hand-written route list.

## Database access

| Location | Responsibility |
|---|---|
| `src/db/mod.rs` | Creates the SQLite pool and runs migrations |
| `migrations/` | Versioned database schema changes |
| `migrations/20261124000000_initial.up.sql` | Initial schema definition |
| `migrations/20261202000000_bssid_mac_nocase.up.sql` | Makes BSSID MAC comparisons and uniqueness case-insensitive |

Handlers access the pool through `AppState`. Use SQLx for database operations and migrations for schema changes. The migration is the authority for the database structure; keep queries and Rust types consistent with it.

## Integration tests

The integration-test helpers live under `tests/common/`:

- `setup` creates a fresh in-memory database, initializes `AppState`, and builds the actual API router.
- `request` sends requests through the router with `tower::ServiceExt`.
- `response_json` deserializes JSON response bodies.
- `db_helper` contains reusable database fixtures and assertions.

See [`tests.md`](tests.md) for the current test coverage and conventions.

## Which reference should I use?

| Question | Start here |
|---|---|
| What endpoints, fields, and status codes does the API expose? | `openapi.json` |
| How should a new endpoint be implemented? | [`Implement-an-Axum-API-Endpoint.md`](Implement-an-Axum-API-Endpoint.md) |
| How should Rustdoc and project documentation be maintained? | [`documentation.md`](documentation.md) |
| Where are shared handler types and error handling defined? | This document, then the referenced source files |
| What is the current implementation order or progress? | `api_implementation.md` |
| How should API behavior be tested? | `tests.md` |
| What are the domain-level API design principles? | `api.md` |
