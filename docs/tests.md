# Integration tests

This document describes the integration-test infrastructure, the coverage currently present in the repository, and the conventions for adding tests.

## Test infrastructure

The integration-test helpers live under `tests/common/`.

- `tests/common/mod.rs`
  - `setup` creates a fresh in-memory SQLite database, initializes `AppState`, and builds the actual API router.
  - `request` sends HTTP requests through the router with `tower::ServiceExt`, without starting a network listener.
  - `response_json` deserializes JSON response bodies.
- `tests/common/db_helper.rs`
  - Provides reusable fixtures and database assertions, including helpers for test BSSIDs, floors, and access points.

The tests use the real Axum router and a separate in-memory database for each test.

## Current test coverage

The integration tests are organized by resource under `tests/api/`.

### Access points

The five basic AP endpoints have integration coverage:

- `GET /api/aps` – empty, one and multiple APs; floor and position values; BSSID counts.
- `POST /api/aps` – name-only and optional fields; floor, position and BSSID creation; lowercase MAC normalization; invalid and case-insensitive duplicate MAC rejection; reassignment of an existing BSSID from another AP; missing floors; missing required name; rollback of failed creation.
- `GET /api/aps/{id}` – existing and nonexistent APs; BSSID lists; floor and position.
- `PATCH /api/aps/{id}` – individual and combined updates; omitted and nullable fields; floor and position changes; BSSID replacement and reassignment; lowercase MAC normalization; invalid and case-insensitive duplicate MAC rejection; invalid floor and nonexistent AP.
- `DELETE /api/aps/{id}` – existing and nonexistent APs; BSSID unlinking; optional BSSID deletion.

The tests also verify relevant database state for relationship changes and failed operations.

### BSSID assignments

The BSSID assignment endpoints have integration coverage in `tests/api/bssids.rs`:

- Assigning a new BSSID and claiming an existing unassigned BSSID, including lowercase MAC normalization.
- Updating an assignment already owned by the target AP.
- Reassigning a BSSID from another AP, and rejecting a missing AP, invalid MAC addresses, and path/body MAC mismatches.
- Retrieving an assigned BSSID and handling missing assignments.
- Unassigning while preserving the BSSID record by default, optionally deleting the record, including missing and invalid assignments.
- Case-insensitive database matching for GET, unassign, and delete operations when the stored MAC uses different casing; direct SQL equality and primary-key uniqueness checks.

### Remaining API coverage

The following areas do not yet have dedicated integration-test files in the current test suite:

- Floor CRUD endpoints.
- Floor-plan upload, retrieval, and deletion endpoints.

Add tests for these operations as their handlers are implemented. Keep BSSID subresource tests separate from the basic AP endpoint tests.

## Testing conventions

- Give every test its own in-memory database by calling `setup`.
- Exercise the actual application router without starting a network listener.
- Use direct database inserts for prerequisites and fixtures where appropriate.
- Test observable HTTP behavior: status codes, response bodies, and relevant database state.
- Test error cases as well as successful cases.
- Verify that failed operations do not leave partial database changes.
- Avoid testing implementation details such as which SQL query was executed.
- Reuse helpers from `tests/common`; add a helper when it removes meaningful fixture duplication.

When adding coverage, group tests by resource or endpoint area under `tests/api/`. Keep the test assertions aligned with the current API contract in `docs/openapi.json` and the behavior of the implementation.
