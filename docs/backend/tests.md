# Integration tests

This document describes the integration-test infrastructure, the coverage currently present in the repository, and the conventions for maintaining tests as the application changes.

## Test infrastructure

The integration-test helpers live under `tests/common/`.

- `tests/common/mod.rs`
  - `setup` creates a fresh in-memory SQLite database, initializes `AppState`, and builds the complete application router, including the API, frontend, floor-plan service, and Swagger UI.
  - `request` sends HTTP requests through the router with `tower::ServiceExt`, without starting a network listener.
  - `response_json` deserializes JSON response bodies.
- `tests/common/db_helper.rs`
  - Provides reusable fixtures and database assertions, including helpers for test BSSIDs, floors, and access points.

The tests use the real application router and a separate in-memory database for each test.

## Current test coverage

The integration tests are organized by resource under `tests/api/`.

### Database initialization

A unit test in `src/db/mod.rs` verifies that initializing a file-backed database creates a missing parent directory and database file.

### Frontend hosting

`tests/api/frontend.rs` verifies that the application serves the frontend index document at `/`. The former static stylesheet test targeted the removed custom frontend stylesheet and has been deleted; Web Awesome assets are now served from the self-hosted vendor distribution.

### Access points

The five basic AP endpoints have integration coverage:

- `GET /api/aps` – empty, one and multiple APs; floor and position values; BSSID counts.
- `POST /api/aps` – name-only and optional fields; floor, position and BSSID creation; positions outside floor-plan bounds; lowercase MAC normalization; invalid and case-insensitive duplicate MAC rejection; reassignment of an existing BSSID from another AP; missing floors; missing required name; rollback of failed creation.
- `GET /api/aps/{id}` – existing and nonexistent APs; BSSID lists; floor and position.
- `PATCH /api/aps/{id}` – individual and combined updates; omitted and nullable fields; floor and position changes; BSSID replacement and reassignment; lowercase MAC normalization; invalid and case-insensitive duplicate MAC rejection; invalid floor and nonexistent AP.
- `DELETE /api/aps/{id}` – existing and nonexistent APs; BSSID unlinking; optional BSSID deletion.

The tests also verify relevant database state for relationship changes and failed operations.

### Error descriptions

`tests/api/errors.rs` verifies that known kebab-case error identifiers return their JSON description, unknown identifiers return 404, and problem-details responses use the matching public `/errors/{code}` path as their `type` value.

### BSSID assignments

The BSSID assignment endpoints have integration coverage in `tests/api/bssids.rs`:

- Assigning a new BSSID and claiming an existing unassigned BSSID, including lowercase MAC normalization.
- Updating an assignment already owned by the target AP.
- Reassigning a BSSID from another AP, and rejecting a missing AP, invalid MAC addresses, and path/body MAC mismatches.
- Retrieving an assigned BSSID and handling missing assignments.
- Unassigning while preserving the BSSID record by default, optionally deleting the record, including missing and invalid assignments.
- Case-insensitive database matching for GET, unassign, and delete operations when the stored MAC uses different casing; primary-key uniqueness checks.

### Floors

The basic Floor CRUD endpoints have integration coverage in `tests/api/floors.rs`:

- `POST /api/floors` – generated IDs, complete response, optional description, and persistence.
- `GET /api/floors` – empty and populated results, name/level ordering, duplicate names, and AP counts.
- `GET /api/floors/{id}` – complete floor data, associated AP summaries and positions, and missing floors.
- `PATCH /api/floors/{id}` – supplied-field updates, description setting and clearing, omitted-field preservation, and missing floors.
- `DELETE /api/floors/{id}` – default AP unlinking, optional AP deletion, optional recursive BSSID deletion, invalid option combinations, and missing floors.

The deletion tests also verify the resulting AP/BSSID database state and removal of the floor row (and therefore its stored floor-plan URL reference).

### Live Wi-Fi scanning

`tests/api/scan.rs` verifies that `GET /api/scan` opens an SSE response with the `text/event-stream` content type. Unit tests in `src/scan.rs` verify scan-result and scan-error payloads, connection-guard cleanup, and ten mock networks with independently scheduled visibility intervals and changing signal strengths. The `kawaiifi` integration requires separate verification on Windows, Linux, and macOS machines with Wi-Fi hardware. In particular, verify which interface `default_interface()` selects and whether its scan results are usable on each platform.

### Floor plans

`tests/api/floor_plans.rs` covers:

- Uploading known and unrecognized `image/*` media types, UUID-based filenames, extension selection, database URL persistence, and replacement/removal of the previous file.
- Rejecting non-image media types and request bodies larger than 100 MiB without changing persisted state.
- Missing floors, missing plan references, and missing referenced files during retrieval.
- Returning image bytes with the inferred content type and serving the same image through its public static URL.
- Standalone deletion, including missing floor/reference responses and clearing a stale reference when its file is already missing.
- Rollback compensation: replacement restores the previous file after a database update failure; standalone and floor deletion restore staged files when their database operation fails.
- Floor deletion removing an associated image and succeeding when the referenced file is already missing.

The tests use an isolated temporary directory for each application instance; they do not depend on `/data/floorplans` or leave test files behind.

## Test maintenance during implementation

Test maintenance is part of every feature, fix, and refactor. Do not treat the existing test suite as something to which tests can only be added. For each behavior change, review the existing tests and decide which tests should be added, changed, or removed.

Use this decision process:

1. **Identify the affected behavior.** Inspect the implementation and the existing tests for the endpoint, resource, shared service, or database behavior being changed. Check the API contract and relevant documentation as well.
2. **Keep tests whose behavior is still valid.** A test remains useful when it verifies a supported contract or regression boundary, even if the implementation changes.
3. **Change tests when the expected contract changes.** Update assertions, fixtures, and test names when an existing test still covers the right scenario but its expected behavior has legitimately changed. Do not leave tests asserting obsolete behavior.
4. **Add tests for uncovered behavior.** Cover new externally observable behavior, relevant success and failure paths, validation rules, boundary cases, and regressions. Prefer a focused test for a distinct behavior over duplicating an existing scenario.
5. **Remove tests only when justified.** Remove a test when the behavior it describes no longer exists, the scenario is no longer valid, or its coverage is genuinely redundant with stronger tests. Do not delete a test merely because its implementation changed or because another test happens to exercise the same code path. Preserve distinct coverage of different observable outcomes and operations.
6. **Keep the coverage documentation accurate.** Update this document whenever the test inventory, infrastructure, or conventions change. Remove references to deleted tests or behavior and add newly covered areas.

Before finishing an implementation, explicitly review all affected tests and record the disposition of relevant cases: added, changed, kept, or removed. If no test changes are appropriate, confirm that existing coverage remains sufficient and explain why in the work report.

## Testing conventions

- Give every test its own in-memory database by calling `setup`.
- Exercise the actual application router without starting a network listener.
- Use direct database inserts for prerequisites and fixtures where appropriate.
- Test observable behavior: HTTP status codes, response bodies, and relevant database state.
- Test successful behavior as well as relevant error cases and validation boundaries.
- Verify that failed operations do not leave partial database changes.
- Avoid testing implementation details such as which SQL query was executed.
- Reuse helpers from `tests/common`; add a helper when it removes meaningful fixture duplication.
- Give tests descriptive names that communicate the scenario and expected behavior.
- Keep tests independent; do not rely on execution order or shared mutable state.

When adding coverage, group tests by resource or endpoint area under `tests/api/`. Keep the test assertions aligned with the current API contract in `openapi.json` and the behavior of the implementation.
