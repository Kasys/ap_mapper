# Wi-Fi Scanning Design

> Status: Initial backend implementation. This document records the agreed behavior and the current implementation choices. Windows hardware behavior still requires verification.

## Goal

Add live Wi-Fi discovery to AP Mapper. The backend runs locally on the user's Windows machine, and the frontend receives scan results as they become available.

Scan observations are temporary data. They are separate from persistent AP and BSSID configuration. Discovering a BSSID must not automatically create or modify a configured BSSID record.

## Communication model

Use the existing HTTP server for both REST and Server-Sent Events (SSE):

- REST remains responsible for ordinary request/response operations and persistent resources.
- SSE provides a long-lived, server-to-client stream for live scan updates.
- The browser uses the native JavaScript `EventSource` API.
- The SSE endpoint is `GET /api/scan`.
- There are no explicit scan start or stop endpoints. Opening an SSE subscription expresses interest in live scanning.

The SSE stream has exactly two application event types:

- `scan_result`: a complete snapshot of the detected BSSIDs, together with the adapter name.
- `scan_error`: an error message describing a failed scan attempt or unavailable adapter.

The `scan_error` payload is deliberately simple:

```json
{
  "message": "The Wi-Fi adapter is no longer available."
}
```

The frontend can display the message. Structured error codes and categories are out of scope for the initial implementation.

A new subscriber does not receive a separate scanner status or an immediate status message. It waits for the next scan result or error event.

## Scanner lifecycle and ownership

The scanner is shared application state, accessible to request handlers through `AppState`.

The scanner exposes this connection interface:

```rust
impl Scanner {
    pub fn connect(&self) -> ScanConnection;
}

pub struct ScanConnection {
    pub receiver: broadcast::Receiver<ScanEvent>,
    _guard: ConnectionGuard,
}
```

`ScanEvent` represents either a complete scan result or a scan error.

- `Scanner::connect` registers a subscriber and ensures that the scanning task is running.
- The receiver delivers scan events to the SSE handler.
- The connection guard represents the lifetime of the subscription.
- Dropping the guard decrements the subscriber counter exactly once.
- The scanner, not an individual SSE handler, owns and manages the scanning task.

The scanner should be initialized once and stored in `AppState`, so all handlers share the same scanner instance.

### Subscriber counting and task lifecycle

Use an atomic counter for the number of active SSE subscriptions.

- On connection, increment the counter.
- On disconnection, decrement the counter through the connection guard's `Drop` implementation. No asynchronous cleanup notification is needed.
- The first connection starts the scan task. Additional connections share the existing task.
- Before starting each new scan, the scan task checks the counter. If it is zero, the task exits. If a scan is already in progress when the last subscriber disconnects, finish processing and publish that scan's result before exiting; do not start another scan.

The counter alone is not sufficient to coordinate task startup. Concurrent first connections must not start duplicate scan tasks. Use a mutex-protected running flag so only one task is started.

There is also a narrow handoff to handle when a new connection arrives just as the task is exiting: the task must make its stopped state visible and re-check the subscriber counter before returning. This prevents a connection from observing the old task as running, skipping startup, and then being left without a scan task. The implementation serializes connection startup and task shutdown with the same mutex, then checks the subscriber counter before changing the running state. A grace-period timer, generation counter, or shutdown manager is not needed.

The scan task checks the subscriber counter before each next scan, so it does not need a separate shutdown signal or per-disconnect task notification.

### Connection failure and keep-alive

Axum's SSE response body is a stream. When the client disconnects and the server observes the closed connection, the stream is dropped; the connection guard is then dropped as well.

Abrupt failures (for example, sleep or loss of network connectivity) may take longer to detect because TCP does not always report them immediately.

Use Axum SSE keep-alive messages to prevent idle connections from being treated as dead by intermediaries and to help detect broken connections through failed writes. Keep-alive comments are transport-level messages and are not application scan events.

## Scanning model

The initial implementation targets **Windows only**, using the Windows WLAN API. Support for other operating systems is out of scope.

The Windows WLAN API does not expose a general-purpose continuous scan mode or a callback for every BSSID appearing or disappearing. Instead, the application requests scans and receives WLAN notifications about scan completion or failure. The implementation uses `GetIfTable2` and the interface `HardwareInterface` flag to ignore virtual adapters.

The proposed scan cycle is:

1. Select the first available physical Wi-Fi adapter.
2. Request a scan using `WlanScan`.
3. Wait for a scan-complete or scan-failed notification.
4. Retrieve the current BSSID list using `WlanGetNetworkBssList`.
5. Build a complete scan snapshot, including the selected adapter's name.
6. Publish the snapshot to subscribers.
7. Wait until the minimum interval has elapsed since the previous scan request. Check the subscriber counter and, if it is nonzero, request the next scan.

This is repeated scanning driven by Windows notifications, not continuous passive monitoring of every Wi-Fi transmission. Windows, the WLAN driver, and the hardware control the actual scan duration and may limit scan frequency.

### Adapter selection

Only physical Wi-Fi adapters on the local device are considered. Virtual adapters are ignored.

For the initial implementation:

- Select the first available physical Wi-Fi adapter returned by Windows. Interfaces in the `not_ready` state are skipped.
- Do not require the adapter to be connected to a Wi-Fi network.
- Include its human-readable interface description in every `scan_result`, so the frontend can show which adapter is being used.
- If no physical Wi-Fi adapter is available, publish a `scan_error`.
- If the selected adapter disappears, publish a `scan_error` and keep retrying. Rediscover an available physical adapter so scanning can resume if one becomes available.

Only one adapter is scanned at a time. Multi-adapter scanning and selection UI are out of scope.

### Scan timing and failures

Use a configurable minimum interval between scan requests, initially **500 ms**.

- Measure the interval from the previous scan request.
- Do not start another scan until at least 500 ms have elapsed since that request.
- If a scan takes longer than 500 ms, start the next attempt as soon as the previous attempt has been processed.
- Apply the same minimum-interval rule after a scan error.
- If Windows does not report scan completion or failure, treat the attempt as timed out after **1,000 ms** (twice the minimum interval), publish a `scan_error`, and continue retrying.

Individual scan failures do not stop the scanner while subscribers remain connected.

## Scan snapshots and frontend behavior

Send the **complete list of BSSIDs detected in each completed scan**, rather than incremental BSSID changes.

The result payload includes the adapter name and the complete BSSID list. The initial shape is:

```json
{
  "adapter": {
    "name": "Intel(R) Wi-Fi 6 AX201 160MHz"
  },
  "bssids": [
    {
      "bssid": "AA:BB:CC:DD:EE:FF",
      "ssid": "Example Network",
      "rssi": -58,
      "link_quality": 85,
      "frequency": 5180000
    }
  ]
}
```

The example values are illustrative. The intended fields are:

- `adapter.name`: human-readable Windows WLAN interface description.
- `bssid`: BSSID MAC address.
- `ssid`: network SSID.
- `rssi`: received signal strength in dBm.
- `link_quality`: Windows signal quality value (0–100).
- `frequency`: center frequency in kHz as reported by the Windows WLAN API.

The frontend receives the complete list and decides how to filter and display it. It performs any diffing:

- Match entries by BSSID MAC address.
- Update existing entries with the latest observation data.
- Add newly discovered BSSIDs.
- Mark BSSIDs absent from a snapshot as temporarily missing.
- Apply delayed removal (for example, after a timeout or a number of missed scans).

The backend does not need to retain observation history solely to support delayed frontend removal. Scan observations remain separate from persistent BSSID configuration.

## SSE event stream

The application sends only these two event types:

### `scan_result`

Contains the adapter name and the complete list of BSSIDs detected in that scan. The payload is JSON in the SSE `data` field.

### `scan_error`

Contains a single `message` string describing the error:

```json
{
  "message": "Scanning timed out."
}
```

No separate start, stop, or status events are sent. Event IDs and replay of missed events are not required because each successful scan sends a complete snapshot.

A bounded Tokio broadcast channel distributes `ScanEvent` values from the scanner to all connected SSE handlers. Each handler converts received events into SSE events. If a receiver lags and misses messages, it can wait for the next complete scan snapshot.

Axum sends an SSE keep-alive comment every 15 seconds for connection maintenance; these comments are not application events.

## Frontend connection behavior

The frontend opens an `EventSource` to `/api/scan` when entering the scan view and closes it when leaving that view.

The browser automatically attempts to reconnect after an interrupted SSE connection. A new connection registers a new scanner subscriber. Since the scanner stops as soon as no subscribers remain, a reconnect after the scanner has stopped starts scanning again.

The frontend should not assume that automatic SSE reconnection replays application state. It uses the next complete scan snapshot to synchronize its current list.

## Proposed component responsibilities

| Component | Responsibility |
|---|---|
| `AppState` | Owns the shared scanner instance alongside existing application state |
| `Scanner` | Manages the subscriber counter, task startup, and access to scan events |
| Windows WLAN adapter | Selects a physical adapter, requests scans, receives WLAN notifications, and retrieves BSSID data |
| Scanner task | Runs the repeated scan cycle, checks whether subscribers remain, and creates complete snapshots |
| Tokio broadcast channel | Distributes scan results and errors to active SSE subscriptions |
| SSE handler | Owns a scan connection and forwards scanner events over HTTP |
| Frontend | Opens/closes the SSE subscription, filters and diffs snapshots, and handles delayed removal |

## Non-goals for the initial implementation

- Supporting operating systems other than Windows.
- Scanning multiple adapters or providing adapter selection UI.
- Persisting raw scan observations in SQLite.
- Automatically creating or changing configured APs or BSSIDs from scan results.
- Sending incremental BSSID events instead of complete snapshots.
- Separate scanner status events or structured error codes.
- Explicit REST start/stop control endpoints.
- WebSockets.
