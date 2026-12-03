# AP Mapper

This is the central entry point for project-specific documentation. Start here, then consult the documents relevant to the task. The repository is the source of truth for AP Mapper's architecture, conventions, and collaboration workflow.

## Project premise

AP Mapper is a WLAN Access Point Survey and Mapping Application. It combines wireless-network discovery with a visual mapping interface. Users can identify individual access points, assign names and descriptions, and position them on floor plans or other background images.

The project distinguishes between:

- **Access points (APs):** Physical wireless devices managed by the application.
- **BSSIDs:** Individual wireless interfaces belonging to access points.
- **Floors:** Locations on which access points can be positioned.
- **Floor plans:** Images associated with floors and used as the background for the mapping interface.
- **Scan results:** Temporary observations of wireless networks discovered during scans.

The original concept includes live Wi-Fi discovery. Do not assume that scanning is already implemented in the current API; consult the current source and OpenAPI specification.

## Current technology

### Backend

The current backend uses:

- Rust
- Axum 0.8 for the HTTP server and REST API
- Tokio for asynchronous execution
- Serde and serde_json for serialization
- SQLx with SQLite for database access
- Utoipa for OpenAPI documentation
- utoipa-axum for API routing and OpenAPI integration
- tower-http for HTTP utilities and static file serving
- tracing with tracing-subscriber and tracing-appender for application logging

Use the existing project dependencies and architecture. Do not introduce additional frameworks or dependencies without a good reason. **Never edit `Cargo.lock`**—not manually and not through automated tooling. If a dependency change requires a lockfile update, leave `Cargo.lock` untouched and ask the user to handle it.

### Frontend

The intended frontend uses:

- HTML
- CSS
- Vanilla JavaScript
- SVG

Treat this as the intended frontend technology, not proof that every part of the frontend or discovery workflow is already implemented.

## Current persistence model

Persistent application data is stored in SQLite through SQLx. The authoritative database schema is:

`migrations/20261124000000_initial.up.sql`

The current schema contains these tables:

- **`floors`:** Floor identity, name, description, level, and optional floor-plan URL.
- **`access_points`:** AP identity, name, description, optional floor assignment, and optional position.
- **`bssids`:** BSSID MAC address, SSID, band, frequency, and optional AP assignment.

The schema defines the relationships and constraints. In particular:

- Deleting a floor sets the `floor_id` of its APs to `NULL`.
- Deleting an AP sets the `access_point_id` of its BSSIDs to `NULL`.
- An AP position is either fully present (both coordinates) or absent (both coordinates).

Older JSON examples for `aps.json`, `bssids.json`, and `floors.json` describe an early project sketch. They are not the current persistence model.

## Documentation and sources of truth

Consult the relevant source before making recommendations or changes:

| Area | Source of truth / guidance |
|---|---|
| API contract: paths, methods, parameters, schemas, statuses, documented errors | `docs/openapi.json` |
| Database schema | `migrations/20261124000000_initial.up.sql` |
| API domain concepts and design principles | `docs/api.md` |
| API implementation progress and suggested order | `docs/api_implementation.md` |
| API handler and error conventions | `docs/api_types.md` |
| Endpoint implementation guidance | `docs/Implement-an-Axum-API-Endpoint.md` |
| Rust documentation conventions | `docs/documentation.md` |
| Integration testing infrastructure, coverage, and conventions | `docs/tests.md` |
| Application logging configuration and retention | `docs/logging.md` |
| Collaboration, branch, commit, push, and pull-request workflow | `docs/development-workflow.md` |

The current source code determines what is actually implemented. The OpenAPI specification is the authoritative HTTP contract, and the initial migration is the authoritative current database schema. If documentation conflicts with the implementation or its designated source of truth, identify the discrepancy rather than silently choosing a behavior.

## General development principles

- Inspect the existing implementation before making changes.
- Follow the established project structure and coding conventions.
- Never edit `Cargo.lock`. Do not regenerate, format, or otherwise modify it; ask the user to handle any required lockfile update.
- Prefer small, focused changes over unnecessary refactoring.
- Avoid duplicating existing functionality.
- Keep API behavior, database structure, OpenAPI documentation, and tests consistent. For every behavior change, review existing tests and add, change, or remove coverage as appropriate; follow `docs/tests.md`.
- Consider error handling and validation as part of every implementation.
- Do not silently introduce behavior that changes existing API contracts.
- Do not invent missing requirements. Ask when an important design decision is unclear.

When implementing a feature, consider its effects on:

1. Database structure and relationships.
2. API endpoints and request/response types.
3. Error handling.
4. Integration tests.
5. OpenAPI documentation.

Follow `docs/development-workflow.md` for all repository collaboration and Git operations.
