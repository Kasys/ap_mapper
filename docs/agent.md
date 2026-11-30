# AP Mapper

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

Use the existing project dependencies and architecture. Do not introduce additional frameworks or dependencies without a good reason.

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

## Project documentation

Use the following sources when working on the project:

- `docs/openapi.json` – authoritative API contract.
- `migrations/20261124000000_initial.up.sql` – authoritative current database schema.
- `docs/api.md` – domain concepts and API design principles.
- `docs/api_implementation.md` – implementation progress and suggested order.
- `docs/Implement-an-Axum-API-Endpoint.md` – endpoint implementation conventions and collaboration workflow.
- `docs/tests.md` – integration testing infrastructure, current coverage, and testing conventions.

The current repository implementation takes precedence over outdated project sketches or assumptions.
