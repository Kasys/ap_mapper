# BSSID service

## Goal

Centralize BSSID persistence and MAC-address handling in `src/api/bssids/service.rs`.

The service is shared by the BSSID assignment handlers and the AP handlers. It owns reusable BSSID operations, not HTTP behavior. Handlers remain responsible for translating service outcomes into `ApiError`, choosing status codes, and defining the API contract.

## Current duplication

BSSID persistence is currently spread across:

- `src/api/aps/create.rs`: inserts BSSIDs while creating an AP.
- `src/api/aps/update.rs`: unlinks the current set, then inserts or updates the replacement set.
- `src/api/aps/delete.rs`: deletes associated BSSIDs when requested; otherwise relies on the foreign-key `ON DELETE SET NULL` behavior.
- `src/api/aps/bssids/assign.rs`: looks up, inserts, updates, and reassigns one BSSID.
- `src/api/aps/bssids/get.rs`: retrieves one assigned BSSID.
- `src/api/aps/bssids/delete.rs`: unassigns or deletes one assigned BSSID.
- `src/api/aps/service.rs`: retrieves the BSSIDs associated with an AP as part of the AP response.

MAC normalization is currently implemented in `src/api/bssids/types.rs`, but AP create and update do not call it. Consequently, those endpoints can persist non-normalized or invalid MAC strings and do not consistently detect equivalent addresses with different casing.

## Proposed module boundary

Add `src/api/bssids/service.rs` and expose it to sibling API modules from `src/api/bssids/mod.rs`.

Keep the service independent of Axum and `ApiError`. Its functions should accept an existing database connection (or transaction connection) and return `Result<_, sqlx::Error>`. This lets callers compose several operations in one transaction and preserve their own endpoint-specific error mapping.

Keep `Bssid` as the shared data type in `types.rs`. Keep MAC validation/normalization as a pure helper there unless implementation reveals a strong reason to move it. The canonical representation should remain uppercase, colon-separated six-octet hexadecimal (the format already accepted by `normalize_mac`).

## Proposed methods

The following is the initial service API to implement. Exact signatures can be adjusted to fit SQLx's connection types, but the behavior should remain explicit.

| Method | Responsibility |
|---|---|
| `get_bssid(conn, mac)` | Retrieve a BSSID by canonical MAC; return `None` when absent. |
| `get_assigned_bssid(conn, ap_id, mac)` | Retrieve a BSSID only when it is assigned to the specified AP. |
| `list_bssids_for_ap(conn, ap_id)` | Return the AP's BSSIDs in deterministic MAC order. |
| `insert_bssid(conn, bssid, ap_id)` | Insert a new BSSID; do not silently overwrite an existing record. |
| `update_bssid(conn, bssid)` | Update metadata for an existing BSSID without changing its assignment. |
| `assign_bssid(conn, bssid, ap_id)` | Insert or update the BSSID and assign it to the target AP. This explicitly supports moving a BSSID from another AP, matching the current assignment endpoint. |
| `unassign_bssid(conn, ap_id, mac)` | Clear the assignment only when the BSSID belongs to the specified AP; return whether a row was changed. |
| `delete_assigned_bssid(conn, ap_id, mac)` | Delete only when the BSSID belongs to the specified AP; return whether a row was changed. |
| `unlink_all_from_ap(conn, ap_id)` | Clear all assignments for an AP. |
| `delete_all_for_ap(conn, ap_id)` | Delete all BSSID records assigned to an AP. |
| `replace_bssids_for_ap(conn, ap_id, bssids)` | Replace an AP's assignment set using the same validation and assignment semantics as the AP update endpoint. This should be a composition of the smaller methods, not a second implementation of their SQL. |

The service should not begin or commit transactions itself. The caller owns transaction boundaries so AP creation/update/deletion and their BSSID changes remain atomic.

## MAC validation and canonicalization

Before any BSSID is persisted or looked up from user input:

1. Validate that the MAC contains exactly six two-character hexadecimal octets separated by colons.
2. Normalize it to uppercase.
3. Use the normalized value consistently for duplicate detection, database writes, path/body comparison, and response values.

Apply this to every BSSID entry in AP create and AP update, as well as the existing assignment, retrieval, and deletion endpoints.

For collection inputs, normalize every item before starting database mutations. Reject duplicate MAC addresses within the same request after normalization (for example, two entries that differ only by letter casing). Return the existing `InvalidBssidMac` error for malformed addresses. Use the existing duplicate-record behavior for conflicts; do not silently change the API's error contract as part of the refactor.

## Endpoint integration plan

1. Implement the reusable query and mutation methods in `bssids/service.rs`.
2. Update `aps/service.rs` to call `bssids::service::list_bssids_for_ap` instead of querying the BSSID table directly.
3. Update BSSID assignment handlers to use the service for lookup, assignment, unassignment, and deletion. Keep path validation and HTTP error mapping in the handlers.
4. Update AP create to normalize and validate the complete BSSID list before inserting the AP, then use `insert_bssid` for each entry.
5. Update AP update to normalize and validate the complete replacement list before changing any rows, then use `replace_bssids_for_ap`.
6. Update AP delete to use `delete_all_for_ap` when `delete_bssids=true`. When false, retain the current foreign-key unlink behavior or call `unlink_all_from_ap` explicitly; choose one approach and test it.
7. Keep all multi-step operations inside the endpoint's existing SQL transaction.

## Behavior decisions to preserve

- A BSSID MAC is the primary key and identifies one persistent wireless interface.
- A BSSID can be assigned to at most one AP.
- Explicit assignment may move an existing BSSID from another AP.
- Removing an assignment preserves the BSSID record by default.
- Deleting an AP unlinks its BSSIDs by default; optional deletion removes the records.
- AP create must reject a BSSID that already exists.
- AP update currently upserts supplied BSSIDs and can therefore claim/reassign existing records. Preserve this behavior unless the API contract is deliberately changed in a separate decision.
- The database schema remains unchanged; the existing `bssids.mac` primary key and `access_point_id` foreign key already enforce identity and single-AP assignment.

## Tests

Follow `docs/tests.md` and exercise behavior through the actual Axum router with a fresh in-memory SQLite database.

Add or extend integration coverage for:

- Lowercase MAC input being stored and returned in canonical uppercase form.
- Invalid MACs rejected by AP create and AP update.
- Duplicate MACs within one AP request rejected after normalization.
- AP create rejecting an already registered MAC, including a case-only variant.
- AP update retaining its current upsert/reassignment behavior.
- BSSID assignment, retrieval, unassignment, and deletion retaining their current behavior after service extraction.
- Failed validation or database operations leaving no partial AP/BSSID changes.

No database migration or OpenAPI contract change is expected for this refactor. If implementation changes an observable error response or endpoint behavior, update the Utoipa declarations, generated `docs/openapi.json`, and integration tests accordingly.
