# BSSID service

## Goal

Centralize the BSSID persistence operations that are useful to more than one endpoint in `src/api/bssids/service.rs`.

The service is shared by AP and BSSID handlers. It owns reusable database operations, not HTTP behavior. Handlers remain responsible for request validation, translating SQLx errors into `ApiError`, choosing status codes, and defining the API contract.

## Module placement

Add `src/api/bssids/service.rs` and expose it to sibling API modules from `src/api/bssids/mod.rs`.

Keep the `Bssid` data type and MAC normalization helper in `src/api/bssids/types.rs`. In particular, `normalize_mac` is a pure BSSID-specific helper, not a service method. AP and BSSID handlers should reuse it from there rather than implementing their own validation or moving it into a generic utilities module.

The canonical MAC representation remains uppercase, colon-separated six-octet hexadecimal.

## Proposed reusable methods

Keep the service API limited to this reusable persistence method:

| Method | Responsibility | Call sites |
|---|---|---|
| `assign_bssid(conn, bssid, ap_id)` | Insert or update a BSSID and assign it to the target AP. It may move an existing BSSID from another AP, including during AP creation. | AP create; AP update; BSSID assign |

`assign_bssid` returns `Result<(), sqlx::Error>`. It accepts an existing transaction and must not begin or commit transactions itself. The caller owns transaction boundaries so AP changes and their BSSID changes remain atomic.

## MAC validation and normalization

Keep using `normalize_mac(mac)` from `types.rs` wherever a MAC address enters through user input:

- AP create and update must normalize every supplied BSSID before making database mutations.
- BSSID assign, get, and delete must continue normalizing the path MAC.
- The assign handler must continue checking that the normalized path MAC matches the normalized body MAC.

For collection inputs, normalize all entries before starting database mutations and reject duplicate MAC addresses after normalization with `BssidAlreadyExists`. Return the existing `InvalidBssidMac` error for malformed addresses. Endpoint handlers remain responsible for these validation errors.

## Integration plan

1. Keep `bssids/service.rs` focused on the shared `assign_bssid` operation.
2. Update AP create to validate and normalize its complete BSSID list, then call `assign_bssid` for each entry. Existing BSSIDs are moved to the newly created AP.
3. Update AP update to validate and normalize its complete BSSID list, then use `assign_bssid` for the supplied entries while preserving its current replacement behavior.
4. Update the BSSID assign handler to call `assign_bssid` after its existing path/body validation and AP existence check.
5. Keep all multi-step operations inside the endpoint's existing SQL transaction.

Do not extract operations that currently have only one caller. In particular, AP response retrieval remains in `aps/service.rs`; individual BSSID retrieval and deletion remain in their handlers for now.

## Behavior to preserve

- A BSSID MAC is the primary key and identifies one persistent wireless interface.
- A BSSID can be assigned to at most one AP.
- Explicit assignment may move an existing BSSID from another AP.
- AP create, AP update, and the dedicated BSSID assign endpoint all use the same upsert/reassignment behavior.
- Supplying an existing BSSID to any of these assignment operations moves it to the target AP and updates its metadata.
- Duplicate MAC addresses within one request are rejected after normalization.
- Removing an assignment preserves the BSSID record by default.
- Deleting an AP unlinks its BSSIDs by default; optional deletion removes the records.
- The database schema remains unchanged.

## Tests

Follow `docs/tests.md` and exercise behavior through the actual Axum router with a fresh in-memory SQLite database.

Add or extend integration coverage for:

- Lowercase MAC input being stored and returned in canonical uppercase form.
- Invalid MACs rejected by AP create and AP update.
- Duplicate MACs within one AP request rejected after normalization.
- AP create reassigning an already registered MAC from another AP, including a case-only variant.
- AP update retaining its current upsert/reassignment behavior.
- BSSID assignment retaining its current behavior after service extraction.
- Failed validation or database operations leaving no partial AP/BSSID changes.

No database migration is required. The Utoipa declarations and generated `docs/openapi.json` must document the `400 InvalidBssidMac` and `409 BssidAlreadyExists` responses alongside the integration tests. The conflict response now describes duplicate MACs within one request; an existing database record is reassigned instead.
