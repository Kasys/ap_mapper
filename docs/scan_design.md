# Wi-Fi Scanning Design

> Status: Initial design draft. This document records the decisions made so far and the questions that remain open. It is not an implementation specification yet.

## Goal

Add live Wi-Fi discovery to AP Mapper. The backend runs locally on the user's machine, and the frontend should receive scan results as they become available.

Scan observations are temporary data. They are separate from persistent AP and BSSID configuration. Discovering a BSSID must not automatically create or modify a configured BSSID record.

## Communication model

Use the existing HTTP server for both REST and Server-Sent Events (SSE):

- REST remains responsible for ordinary request/response operations and persistent resources.
- SSE provides a long-lived, server-to-client stream for live scan updates.
- The browser uses the native JavaScript `EventSource` API.
- The SSE endpoint is initially planned as `GET /api/scan/events`.

There will be no explicit scan start or stop endpoints in the initial design. Opening an SSE subscription expresses interest in live scanning. The scanner starts when the first subscriber connects and stops after the last subscriber has disconnected for a short grace period.

## Scanner lifecycle and ownership

The scanner is shared application state, accessible to request handlers through `AppState`.

The proposed interface is:

```rust
impl Scanner {
    pub async fn connect(&self) -> ScanConnection;
}

pub struct ScanConnection {
    pub receiver: broadcast::Receiver<ScanSnapshot>,
    _guard: ConnectionGuard,
}
```

This is illustrative, not a finalized Rust API.

- `Scanner::connect` registers a subscriber and ensures that scanning is running.
- The receiver delivers scan snapshots to the SSE handler.
- The connection guard represents the lifetime of the subscription.
- Dropping the guard unregisters the subscriber. This avoids requiring a manual disconnect call and ensures cleanup on normal stream teardown.
- The scanner, not an individual SSE handler, owns and manages the scanning task.

The scanner should be initialized once and stored in `AppState`, so all handlers share the same scanner instance.

### Subscriber counting and delayed shutdown

The scanner tracks the number of active SSE subscriptions.

- First subscriber: start scanning if it is not already running.
- Additional subscribers: share the existing scan task.
- Subscriber disconnects: decrement the count exactly once.
- When the count reaches zero: begin a five-second shutdown grace period.
- If a subscriber reconnects during the grace period: cancel the pending shutdown and keep scanning.
- If the grace period expires and the count is still zero: stop scanning.

The guard's `Drop` implementation cannot perform asynchronous work. It should therefore notify an internal Tokio task or manager, which handles the grace period and scanner shutdown.

The lifecycle implementation must handle races between a new subscriber and an expiring shutdown timer. A stale timeout must never stop a scanner that has acquired a new subscriber. A generation counter, cancellation token, or equivalent serialized state management can be considered during implementation.

### Connection failure and keep-alive

Axum's SSE response body is a stream. When the client disconnects and the server observes the closed connection, the stream is dropped; the connection guard is then dropped as well.

A normal browser close is generally detected promptly. Abrupt failures (for example, sleep or loss of network connectivity) may take longer to detect because TCP does not always report them immediately.

Use Axum SSE keep-alive messages to prevent idle connections from being treated as dead by intermediaries and to help detect broken connections through failed writes. Keep-alive comments are transport-level messages and are not scan events.

The five-second grace period begins when the backend observes the disconnect, not necessarily at the exact moment the client loses connectivity.

## Scanning model

The initial platform target discussed is Windows and its WLAN API. This platform assumption should be confirmed before implementation.

The Windows WLAN API does not expose a general-purpose continuous scan mode or a callback for every BSSID appearing or disappearing. Instead, the application requests scans and receives WLAN notifications about scan completion or failure.

The proposed scan cycle is:

1. Register for relevant WLAN notifications.
2. Request a scan using `WlanScan`.
3. Wait for a scan-complete or scan-failed notification.
4. Retrieve the current BSSID list using `WlanGetNetworkBssList`.
5. Build a complete scan snapshot.
6. Publish the snapshot to subscribers.
7. Request the next scan, optionally applying a configurable delay.

This is repeated scanning driven by Windows notifications, not continuous passive monitoring of every Wi-Fi transmission. Windows, the WLAN driver, and the hardware control the actual scan duration and may limit scan frequency.

The exact repeat interval and retry/backoff behavior remain open.

## Scan snapshots and frontend behavior

Send the **complete list of BSSIDs detected in each completed scan**, rather than incremental BSSID changes.

Each scan result is a snapshot of what was detected in that scan. The frontend performs the diff:

- Match entries by BSSID MAC address.
- Update existing entries with the latest observation data.
- Add newly discovered BSSIDs.
- Mark BSSIDs absent from a snapshot as temporarily missing.
- Apply delayed removal (for example, after a timeout or a number of missed scans).

The backend does not need to retain observation history solely to support delayed frontend removal. Scan observations remain separate from persistent BSSID configuration.

A snapshot may contain fields supplied by the WLAN API, such as BSSID, SSID, signal quality/strength, and frequency. The exact payload schema and units must be designed against the actual Windows API data and frontend needs; the example below is illustrative only:

```json
{
  "bssids": [
    {
      "mac": "AA:BB:CC:DD:EE:01",
      "ssid": "Network A",
      "signal_strength": 85,
      "frequency": 2437
    }
  ]
}
```

## SSE event stream

The initial event types discussed are:

- `scan_started`: the scanner has started.
- `scan_results`: a complete snapshot from a completed scan.
- `scan_failed`: a scan attempt failed.
- `scan_stopped`: the scanner stopped after the last subscriber left and the grace period expired.

The exact event payloads are not finalized. Scan results should be JSON in the SSE `data` field.

A new subscriber should receive enough information to understand the current scanner state. The stream should deliver a current status and then subsequent scan snapshots. Since snapshots are complete, a reconnecting frontend can synchronize itself from the next snapshot; replaying every missed scan event is not required.

Axum provides SSE response support. A Tokio broadcast channel is the proposed way to distribute snapshots from the scanner to all connected SSE handlers. Each handler converts received snapshots into SSE events.

The broadcast channel should be bounded. If a receiver lags and misses messages, it can wait for the next complete snapshot rather than replaying missed snapshots.

## Frontend connection behavior

The frontend opens an `EventSource` when entering the scan view and closes it when leaving that view.

The browser automatically attempts to reconnect after an interrupted SSE connection. The scanner's five-second grace period is intended to absorb short interruptions. Reconnection creates a new subscription and cancels a pending scanner shutdown if it occurs before the grace period expires.

The frontend should not assume that automatic SSE reconnection replays application state. It should use the next complete scan snapshot to synchronize its current list.

## Proposed component responsibilities

| Component | Responsibility |
|---|---|
| `AppState` | Owns the shared scanner instance alongside existing application state |
| `Scanner` | Manages subscribers, scanner lifecycle, and access to scan snapshots |
| Windows WLAN adapter | Requests scans, receives WLAN notifications, and retrieves BSSID data |
| Scanner task | Runs the repeated scan cycle and creates complete snapshots |
| Tokio broadcast channel | Distributes snapshots to all active SSE subscriptions |
| SSE handler | Owns a scan connection and forwards scanner events over HTTP |
| Frontend | Opens/closes the SSE subscription, diffs snapshots, and handles delayed removal |

## Open questions

These points need discussion or validation before implementation:

1. Confirm the supported operating system(s). The current scanning design assumes Windows WLAN API.
2. Decide the scan repeat interval, including whether the next scan should be requested immediately after processing the previous one.
3. Define behavior for scan failures, timeouts, and repeated failures.
4. Decide whether multiple WLAN interfaces are scanned and how interface identity is represented.
5. Finalize the snapshot fields, signal units, frequency/band representation, and treatment of duplicate BSSIDs across interfaces.
6. Define the initial status event and how a newly connected subscriber learns whether scanning is already running.
7. Confirm whether the five-second no-subscriber grace period is appropriate.
8. Decide whether scan status and results share one broadcast channel or use separate internal channels.

## Non-goals for the initial design

- Persisting raw scan observations in SQLite.
- Automatically creating or changing configured APs or BSSIDs from scan results.
- Sending incremental BSSID events instead of complete snapshots.
- Explicit REST start/stop control endpoints.
- WebSockets.
