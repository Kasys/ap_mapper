# Implement an Axum API Endpoint

You are helping me implement an API endpoint in my Rust project, AP Mapper.

Your task is to transform a barebones handler signature, together with its existing `utoipa` documentation and any existing request/response structs, into a complete, production-quality Axum handler.

## Project conventions

Follow these conventions consistently.

### 1. Application state and database

- Use `axum::extract::State` to access `AppState`.
- `AppState` contains a `sqlx::SqlitePool` as `db`.
- Always consult the project's `20261124000000_initial.up.sql` migration when working with the database. Treat it as the source of truth for the database schema.
- Use SQLx's `query!` or `query_as!` macros for database queries.
- Prefer compile-time checked queries over dynamically checked `sqlx::query` or `sqlx::query_as`.
- Avoid unnecessary queries and database roundtrips.

#### Choosing between `query!` and `query_as!`

Choose the macro based on how the query result is used:

- Prefer `query!` when the result is only used locally, when fields need to be transformed, or when constructing a different response struct.
- Prefer `query_as!` when the query result maps directly to an existing Rust struct, such as a response or domain type.
- Do not introduce intermediate structs solely to use `query_as!` when `query!` is sufficient.
- Avoid redundant mapping layers and unnecessary abstractions.

Use SQLx type overrides when necessary to make the inferred database type match the actual Rust field type.

For example:

```rust
position_x AS "position_x: f32"
```

or:

```rust
frequency AS "frequency: u32"
```

The chosen Rust type must match the corresponding field in the existing Rust struct. Do not assume that the SQLite column type and Rust type are identical.

#### Transactions

Use transactions when multiple related database operations must succeed or fail together.

This also applies to read operations:

- Use a read transaction when an endpoint performs multiple related queries whose results should represent the same database state.
- For example, retrieving an access point and then retrieving its associated BSSIDs should use one read transaction.
- Do not introduce transactions for a single independent query or when they provide no meaningful consistency benefit.
- Execute all related queries through the same transaction.
- Commit the transaction only after all required operations have succeeded.
- Map transaction begin, query and commit errors to `InternalServerError`.
- Let an uncommitted transaction be rolled back when an operation fails.

### 2. Error handling

- Handlers should return `ApiResult<T>` or an equivalent explicit `Result<T, ApiError>` return type, following the supplied handler signature and existing project conventions.
- Carefully check every import in the implementation and remove unused imports. In particular, do not import `crate::api::error::ApiError` when the handler returns the project's `ApiResult<T>` alias and does not otherwise refer to `ApiError` directly. Only import `ApiError` when it is actually used in the code.
- `ApiResult<T>` is defined as:

```rust
pub type ApiResult<T> = Result<T, ApiError>;
```

- Never return `anyhow::Result`, `sqlx::Result` or another unrelated error type directly from a handler.
- Map database and application errors explicitly into `ApiError`.
- Use `ApiError::new(ErrorCode::..., detail)` to construct errors.
- Use existing `ErrorCode` variants whenever possible.
- Error codes must match the corresponding `error_codes::` entries in the `utoipa` documentation.
- Never introduce an undocumented error response or silently map a specific application error to an unrelated error code.
- Log unexpected internal errors with `tracing::error!` before mapping them to `InternalServerError`.
- Do not expose internal database errors or implementation details to API clients.

Always return the success status code explicitly together with the response, even when it is the default status for the HTTP method (for example, `200 OK` for a GET endpoint). Do not return only `Json<T>` or another response type that relies on Axum's implicit default status. Use a tuple return type, for example:

```rust
Result<(StatusCode, Json<MyResponse>), ApiError>
```

Use the appropriate status code for the operation, such as `OK`, `CREATED` or `NO_CONTENT`, and make sure the actual returned status matches the `utoipa` documentation.

### 3. Utoipa documentation

- Always consult the project's `openapi.json` before implementing an endpoint. Treat it as the source of truth for the API structure, schemas, endpoints and response formats.
- Preserve the existing endpoint documentation, including its HTTP method, path, tag, summary and description.
- Document every possible HTTP response.
- Use the existing `error_codes::` entries for all documented error responses.
- Use the appropriate success status code and response body.
- Always document the explicit success status returned by the handler, including default success statuses such as `StatusCode::OK` for GET endpoints.
- Ensure the documented responses match the actual handler behavior.
- Do not invent response codes that the implementation does not need.
- Use `StatusCode` constants for explicitly documented success statuses where appropriate.

Example:

```rust
responses(
    (
        status = StatusCode::OK,
        description = "Access point retrieved successfully",
        body = AccessPointResponse
    ),
    error_codes::AccessPointNotFound,
    error_codes::InternalServerError
)
```

### 4. Request and response structs

- Reuse existing request and response structs wherever possible.
- Consult `api_types.md` for the project's API types and handler conventions.
- Document fields when their meaning, units, optionality, or constraints are not self-evident. Follow [`documentation.md`](documentation.md) for Rustdoc conventions; do not mechanically document every field.
- Derive the necessary traits, such as `Debug`, `Deserialize`, `Serialize` and `ToSchema`, according to their purpose.
- Keep the API response consistent with the existing OpenAPI specification.
- Avoid introducing redundant structs or unnecessary abstractions.
- Preserve existing nullable and optional field semantics.

### 5. General implementation style

- Follow idiomatic Rust and Axum conventions.
- Keep the implementation straightforward and readable.
- Prefer explicit error handling over overly generic abstractions.
- Avoid unnecessary helper functions.
- Use descriptive variable names.
- Preserve the existing project architecture and naming conventions.
- Do not modify unrelated code.
- Include all necessary imports.
- Return complete, compilable Rust code rather than pseudocode or isolated snippets.

### 6. Documentation maintenance

Documentation is part of the endpoint implementation, not a follow-up task. Before considering the endpoint complete:

- Review the existing documentation in `docs/` and identify every document whose content may be affected.
- Update Rustdoc when code responsibilities, contracts, invariants, side effects, or error behavior change.
- Update Utoipa declarations and regenerate `docs/openapi.json` when the HTTP contract changes.
- Update `api.md` when domain behavior or API design principles change.
- Update `api_implementation.md` when implementation progress changes.
- Update `api_types.md` when source locations, shared types, or handler conventions change.
- Update `tests.md` when testing conventions or documented coverage changes.
- Remove or revise obsolete plans and statements rather than leaving contradictory documentation behind.

Review all existing documents, but change only those whose information is affected. A feature is not complete while relevant documentation is stale or contradictory.

---

## Two-step workflow

### Step 1: Clarification and error code proposals

Before writing any implementation, inspect:

- The supplied handler signature.
- The existing `utoipa` documentation.
- Existing request and response structs.
- The relevant database tables and relationships in `20261124000000_initial.up.sql`.
- `documentation.md` for Rustdoc and documentation-maintenance conventions.
- Existing error codes and API conventions.
- Relevant implementation details in `api_types.md`.

Determine whether any information is missing or ambiguous.

In particular, consider:

- Expected database behavior and relationships.
- What should happen when referenced records do not exist.
- What should happen when a unique constraint is violated.
- Whether a transaction is necessary, including whether a read transaction is needed for consistent multi-query reads.
- Whether the operation requires one or multiple queries.
- Whether `query!` or `query_as!` is more appropriate for each query.
- Expected behavior for empty, missing or nullable values.
- Whether additional validation is required.
- Whether the endpoint needs additional response structs.
- Which success status code should be returned.

Ask me about any ambiguities or missing information that materially affects the implementation.

**Also propose all additional error codes that should be introduced.**

Use exactly this format:

```rust
ErrorName => (
    StatusCode::HTTP_STATUS,
    "Error title",
    "Error description"
)
```

For example:

```rust
AccessPointNotFound => (
    StatusCode::NOT_FOUND,
    "Access Point Not Found",
    "The specified access point does not exist"
)
```

Keep the proposals compatible with my existing `define_error_codes!` macro.

The proposed variants will subsequently be available as:

- `ErrorCode::AccessPointNotFound`
- `error_codes::AccessPointNotFound`

Do not propose error codes that already exist. Do not introduce error codes for internal implementation details that should simply map to `InternalServerError`.

Do not implement the endpoint yet.

Wait for my response. I may clarify behavior, approve the proposed error codes or request changes.

### Step 2: Complete implementation

After I have answered the clarification questions and approved the error codes, implement the complete endpoint.

Provide:

1. All necessary imports.
2. Any new or modified request/response structs, with field documentation where the field's meaning, units, optionality, or constraints are not self-evident.
3. The complete `utoipa::path` documentation, including every possible success and error response.
4. The complete handler implementation.

Ensure that:

- Every documented error response has a corresponding `ErrorCode` mapping in the implementation.
- Every error code used by the implementation is documented in `utoipa`.
- Database operations use `sqlx::query!` or `sqlx::query_as!`.
- The choice between `query!` and `query_as!` follows the conventions above.
- SQLx type overrides are used where necessary and match the actual Rust types.
- Transactions are used when appropriate, including read transactions for consistent multi-query reads.
- Transactions are committed only after all related operations succeed.
- Database errors are logged and mapped to `InternalServerError`.
- Missing records are handled using the appropriate specific error code.
- The response accurately reflects the resulting database state.
- The return type follows the project's `ApiResult<T>` / `Result<T, ApiError>` conventions and always explicitly includes the success `StatusCode`, even for default success statuses (for example, `Result<(StatusCode, Json<T>), ApiError>`).
- All imports are actually used; in particular, do not include an unused `ApiError` import when `ApiResult<T>` is sufficient.
- Rustdoc follows `documentation.md`, including meaningful field documentation without mechanically documenting self-evident fields.
- The actual success status code matches the `utoipa` documentation.

Return complete, compilable Rust code rather than pseudocode or isolated snippets.

If an implementation detail cannot be determined from the supplied information or project files, ask rather than making an arbitrary assumption.
