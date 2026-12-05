# Backend guidance

This document describes the current backend architecture, its sources of truth, and backend-specific development principles. The project-wide entry point is [../agent.md](../agent.md).

## Current technology

The backend uses:

- Rust
- Axum 0.8 for the HTTP server and REST API
- Tokio for asynchronous execution
- Serde and serde_json for serialization
- SQLx with SQLite for database access
- Utoipa for OpenAPI documentation
- utoipa-axum for API routing and OpenAPI integration
- tower-http for HTTP utilities and static file serving
- tracing with tracing-subscriber and tracing-appender for application logging

Use the existing project dependencies and architecture. Do not introduce additional frameworks or dependencies without a good reason.

## Persistence model

Persistent application data is stored in SQLite through SQLx. The authoritative database schema is [the initial migration](../../migrations/20261124000000_initial.up.sql).

The current schema contains:

- **`floors`:** Floor identity, name, description, level, and optional floor-plan URL.
- **`access_points`:** AP identity, name, description, optional floor assignment, and optional position.
- **`bssids`:** BSSID MAC address, SSID, band, frequency, and optional AP assignment.

The schema defines the relationships and constraints. In particular:

- Deleting a floor sets the `floor_id` of its APs to `NULL`.
- Deleting an AP sets the `access_point_id` of its BSSIDs to `NULL`.
- An AP position is either fully present (both coordinates) or absent (both coordinates).

Older JSON examples for `aps.json`, `bssids.json`, and `floors.json` describe an early project sketch. They are not the current persistence model.

## Backend sources of truth

Consult the relevant source before making backend recommendations or changes:

| Area | Source of truth / guidance |
|---|---|
| API contract: paths, methods, parameters, schemas, statuses, documented errors | [`openapi.json`](openapi.json) |
| Database schema | [initial migration](../../migrations/20261124000000_initial.up.sql) |
| API domain concepts and design principles | [`api.md`](api.md) |
| API implementation progress and suggested order | [`api_implementation.md`](api_implementation.md) |
| API handler and error conventions | [`api_types.md`](api_types.md) |
| Endpoint implementation guidance | [`Implement-an-Axum-API-Endpoint.md`](Implement-an-Axum-API-Endpoint.md) |
| Rust documentation conventions | [`documentation.md`](documentation.md) |
| Integration testing infrastructure, coverage, and conventions | [`tests.md`](tests.md) |
| Application logging configuration and retention | [`logging.md`](logging.md) |
| Wi-Fi scanning design | [`scan_design.md`](scan_design.md) |
| Backend build, database, Cargo, and OpenAPI workflow details | [`development.md`](development.md) |

The current source code determines what is actually implemented. The OpenAPI specification is the authoritative HTTP contract, and the initial migration is the authoritative current database schema. If documentation conflicts with the implementation or its designated source of truth, identify the discrepancy rather than silently choosing a behavior.

## Backend development principles

- Use the existing database schema and migrations as the authority for persistence behavior.
- Keep API behavior, database structure, OpenAPI documentation, and integration tests consistent.
- Review existing tests and add, change, or remove coverage as appropriate; follow [`tests.md`](tests.md).
- Consider error handling and validation as part of every implementation.
- Do not silently introduce behavior that changes existing API contracts.
- Never edit `Cargo.lock`, manually or through automated tooling. If a dependency change requires a lockfile update, leave it untouched and ask the user to handle it.
- Follow [`development.md`](development.md) for backend-specific build, database, Cargo, and OpenAPI workflow details.

When implementing a backend feature, consider its effects on:

1. Database structure and relationships.
2. API endpoints and request/response types.
3. Error handling.
4. Integration tests.
5. OpenAPI documentation.
