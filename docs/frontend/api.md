# Frontend API integration

This document describes how the frontend communicates with the backend. The backend owns the HTTP API contract; the frontend consumes it and coordinates the resulting data for presentation.

## Sources of truth

The authoritative HTTP contract is the backend's [OpenAPI specification](../backend/openapi.json). It defines paths, methods, parameters, request and response schemas, status codes, and documented errors.

The backend's [API design](../backend/api.md) describes domain behaviour and resource relationships. The [scan design](../backend/scan_design.md) describes the scanner lifecycle and Server-Sent Events behaviour.

Do not maintain a second, manually copied endpoint or schema inventory here. When the backend contract changes, consult the OpenAPI specification and update the frontend integration accordingly.

## Responsibilities and boundaries

The frontend is a client of the backend API. Keep API responsibilities close to the feature that owns them unless there is a concrete reason to share or separate them:

- A cohesive component may perform the API or SSE operations it needs, own the resulting state and lifecycle, and render the data. The `<bssid-list>` component owns the scan subscription, observation processing, retention, and list rendering together.
- Shared low-level transport functionality, such as a common HTTP client or SSE helper, may live in API modules when multiple features need it. This does not require moving feature-specific state or lifecycle out of the owning component.
- When multiple components need the same data or operation, a higher-level feature component can coordinate it and pass data through component properties.
- User actions that change persistent AP or BSSID configuration must result in explicit API operations.

Do not split fetching, state management, and rendering into separate layers in advance. Start with a cohesive implementation and extract a responsibility when it needs independent reuse or has a distinct lifecycle. Avoid global application state by default.

Keep the distinction between persistent resources and temporary scan observations. A scan result must not silently create or modify a configured AP or BSSID. The user must explicitly choose to make a discovered BSSID part of the managed network map. See [backend API design](../backend/api.md#temporary-observations).

## REST resources

Use the REST API for ordinary request/response operations and persistent resources, including floors, access points, BSSIDs, and floor-plan images.

The OpenAPI specification is authoritative for the details of each operation. In particular:

- Respect nullable and optional fields as defined by each request schema.
- Preserve the distinction between an omitted field and an explicit `null` for partial updates.
- Treat floor-plan image upload and retrieval as binary image operations, not ordinary JSON resources.
- Handle the documented HTTP status codes and error response schemas.

Do not assume that a successful HTTP status always means a JSON response body exists. Some operations intentionally return no content, while floor-plan endpoints return image data.

## Error handling

The backend defines structured API error responses for REST operations in the OpenAPI contract. The frontend should use the HTTP status and response body to determine what happened; it should not depend on parsing human-readable error text when a stable error code is available. This guidance applies to REST responses, not SSE: the `scan_error` event intentionally contains only a `message` string and has no structured error code or category.

The exact frontend error model and how errors should be presented in individual views have not yet been decided. Work those out when implementing the API client and the first user workflows. Keep technical diagnostics separate from concise user-facing feedback; see [frontend development conventions](development.md#errors-and-user-feedback).

## Live Wi-Fi scanning

The backend exposes live Wi-Fi observations through the Server-Sent Events endpoint `GET /api/scan`. The detailed scanner lifecycle and event contract are documented in the [backend scan design](../backend/scan_design.md); the generated API contract is [OpenAPI](../backend/openapi.json).

REST remains responsible for ordinary request/response operations and persistent resources. Server-Sent Events (SSE) provide a long-lived server-to-client stream for live scan updates. The browser uses its native `EventSource` API.

There are no explicit scan start or stop endpoints. Opening an SSE subscription expresses interest in live scanning.

### Event types

The stream has two application event types:

- `scan_result`: a complete snapshot of detected BSSIDs, together with the adapter name.
- `scan_error`: an object containing a `message` string describing a failed scan attempt or unavailable adapter.

A new subscriber does not receive a separate scanner status or an immediate status message. It waits for the next scan result or error event.

Do not confuse the named application event `scan_error` with the browser's native `EventSource` `error` event. The latter reports a connection-level problem, such as a failed or interrupted SSE connection. The frontend needs to account for both.

### Subscription lifecycle

The current intended lifecycle is:

- The `<bssid-list>` component opens its subscription when connected to the document.
- It closes the subscription when disconnected from the document.
- Register handlers for `scan_result` and `scan_error`.
- Handle the native `EventSource` connection error separately from an application-level `scan_error`.
- Release the subscription when its owning view or feature is disposed.

The browser automatically attempts to reconnect after an interrupted SSE connection. A reconnect registers a new scanner subscriber on the backend. The frontend must not assume that the browser replays application state or missed scan events. It should synchronize from the next complete scan snapshot.

The backend sends keep-alive comments for connection maintenance. They are transport-level messages, not application scan events.

### Snapshot handling

Each successful `scan_result` contains a complete snapshot, not a list of incremental changes. The frontend owns reconciliation and presentation of these snapshots.

The `<bssid-list>` component reconciles each snapshot by:
- Match entries by BSSID MAC address and update existing entries in place.
- Insert newly discovered BSSIDs at their sorted position by SSID and then MAC address.
- Mark BSSIDs absent from a snapshot as stale without moving their existing DOM elements.
- Remove an absent entry entirely when at least 10 seconds have passed since its last observation and a subsequent complete snapshot still does not contain it.

Reconciliation does not globally reorder existing entries. This preserves the position and DOM identity of retained entries, including stale entries, so their staleness transition is not restarted by list sorting. Newly discovered entries are inserted in order relative to the entries already displayed.

The list also provides client-side filters for SSID and band. The SSID filter performs a case-insensitive substring match; an empty SSID is searchable as **Hidden SSID**. The band filter selects one exact band or all bands, including **Unknown**. Filtering only changes which retained observations are displayed; it does not change the scan subscription, snapshot reconciliation, or retention. The count badge reflects the number of entries matching the current filters. The toolbar also shows elapsed time since the last received scan snapshot. Its circular indicator waits 2 seconds, then fills clockwise over 10 seconds and changes from green through yellow to red; the elapsed-time text updates immediately and continues increasing after the ring is full. A newly received snapshot resets the timer and ring.

Keep a BSSID visible until both conditions are met: **at least 10 seconds have passed since its last successful observation**, and a subsequent complete scan snapshot still does not contain it. When a snapshot first omits an entry, mark it as temporarily missing. If it reappears, update the existing entry and clear its missing state. Once the 10-second retention period has elapsed, remove it only when a later snapshot confirms that it is still absent. If no further snapshot arrives, keep the stale entry visible.

This is a frontend presentation/reconciliation policy, not a backend retention requirement or a guarantee about scan frequency. The backend does not retain observation history solely to support this frontend behaviour.

Scan observations remain temporary. They are not persisted by the scanner and must not be confused with configured BSSID records.

## Contract changes

When the backend API changes:

1. Consult the updated OpenAPI specification.
2. Identify which frontend API modules, feature flows, and component data contracts are affected.
3. Update frontend handling and user feedback as necessary.
4. Verify the affected integration paths.

Do not duplicate backend schemas in frontend documentation. If the frontend later introduces generated or shared type definitions, document that workflow here.
