# Wi-Fi Scanning Design

> Status: Initial backend implementation. This document records the agreed behavior and the current implementation choices. Windows, Linux, and macOS hardware behavior still requires verification.

## Goal

Add live Wi-Fi discovery to AP Mapper. The backend runs locally on the user's machine on Windows, Linux, or macOS, and the frontend receives scan results as they become available.

Scan observations are temporary data. They are separate from persistent AP and BSSID configuration. Discovering a BSSID must not automatically create or modify a configured BSSID record.

## Communication model

Use the existing HTTP server for both REST and Server-Sent Events (SSE):

- REST remains responsible for ordinary request/response operations and persistent resources.
- SSE provides a long-lived server-to-client stream for live scan updates.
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
    pub(crate) fn connect(&self) -> ScanConnection;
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

The implementation uses the cross-platform `kawaiifi` crate on Windows, Linux, and macOS. The application does not call the platform Wi-Fi APIs directly.

The crate's `default_interface()` function selects the first interface in the platform's enumeration order. The order is not guaranteed to remain stable. AP Mapper accepts this selection strategy for the initial implementation and reports the selected interface name or description with every scan result so that hardware testing can reveal whether the default is suitable.

The scan cycle is:

1. Resolve the default Wi-Fi interface using `kawaiifi::default_interface()`.
2. Request a scan using `Interface::scan_blocking()`.
3. Wait for the platform scan backend to return the scan results or an error.
4. Read the scan's complete BSSID list.
5. Build a complete scan snapshot, including the selected interface's name or description.
6. Publish the snapshot to subscribers.
7. Wait until the minimum interval has elapsed since the scan request. Check the subscriber counter and, if it is nonzero, request the next scan.

On Windows, `kawaiifi` waits up to **10 seconds** for the Native Wifi scan notification. This timeout applies to an individual scan, not to the interval between scans. Linux uses the NetworkManager backend, and macOS uses CoreWLAN; their scan behavior is platform-specific. The 500 ms minimum interval is enforced separately by AP Mapper.

This is repeated active scanning, not continuous passive monitoring of every Wi-Fi transmission. The operating system, Wi-Fi driver, and hardware control the actual scan duration and may limit scan frequency.

### Adapter selection

AP Mapper uses the first interface returned by `kawaiifi::default_interface()` without additional physical/virtual adapter filtering.

- Resolve the default interface again for every scan attempt. This allows later attempts to discover an interface if the previous one becomes unavailable.
- Do not require the interface to be connected to a Wi-Fi network.
- Include its platform-provided name or description in every `scan_result`, so the frontend can show which adapter is being used.
- If no Wi-Fi interface is returned, publish a `scan_error` and keep retrying.

Only one interface is scanned at a time. Multi-adapter scanning and selection UI are out of scope.

### Mock scanning

For development on machines without a Wi-Fi adapter, set `AP_MAPPER_MOCK_SCAN` to any value before starting AP Mapper. The scanner checks only whether the variable is present; its value is ignored, so an empty value also enables mock mode.

Mock mode bypasses hardware interface discovery and emits synthetic snapshots through the same scanner and SSE event path as real scans. It reports the adapter name `AP Mapper Mock Wi-Fi Adapter`, ten stable example BSSIDs, and changing RSSI values. Each BSSID has a hardcoded visibility schedule based on its mock index: it remains visible for a configured number of scans, then absent for another configured number of scans. Both intervals are between 1 and 50 scans, and each entry has its own phase offset. The varied cycle lengths and offsets prevent the entries from repeatedly appearing and disappearing in sync, allowing the frontend to exercise snapshot reconciliation and delayed removal.



The current mock visibility schedules are:

| Mock index | Visible scans | Hidden scans | Phase offset |
|---:|---:|---:|---:|
| 0 | 21 | 7 | 0 |
| 1 | 17 | 9 | 5 |
| 2 | 13 | 11 | 11 |
| 3 | 23 | 5 | 17 |
| 4 | 19 | 8 | 3 |
| 5 | 11 | 13 | 9 |
| 6 | 29 | 6 | 14 |
| 7 | 16 | 7 | 2 |
| 8 | 25 | 9 | 19 |
| 9 | 14 | 5 | 7 |

When the variable is absent, the existing `kawaiifi` hardware scanning path is used. Mock observations are never written to SQLite and do not create or modify configured AP or BSSID records. Mock mode is intended only for development and testing.

### Scan timing and failures

Use a minimum interval of **500 ms** between scan requests. The current value is a scanner constant.

- Measure the interval from the previous scan request.
- Do not start another scan until at least 500 ms have elapsed since that request.
- If a scan takes longer than 500 ms, start the next attempt as soon as the previous attempt has been processed.
- Apply the same minimum-interval rule after a scan error.
- On Windows, if the Native Wifi API does not report scan completion or failure, `kawaiifi` times out the attempt after **10 seconds** and publishes a `scan_error`. On Linux and macOS, errors are returned by their respective `kawaiifi` backends. AP Mapper continues retrying after scan errors.

Individual scan failures do not stop the scanner while subscribers remain connected.

## Scan snapshots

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
      "band": "5 GHz",
      "rssi": -58,
      "frequency": 5180000
    }
  ]
}
```

The example values are illustrative. The intended fields are:

- `adapter.name`: interface description on Windows, or interface name on Linux and macOS.
- `bssid`: BSSID MAC address.
- `ssid`: network SSID. Hidden or unavailable SSIDs are represented as an empty string.
- `band`: WLAN band derived from the center frequency: `2.4 GHz`, `5 GHz`, `6 GHz`, or `Unknown` when the frequency is outside the ranges recognized by AP Mapper.
- `rssi`: received signal strength in dBm.
- `frequency`: center frequency in kHz. `kawaiifi` exposes the frequency in MHz; AP Mapper converts that value to kHz for the existing payload shape.
- Band classification uses the ranges 2400–2483.5 MHz, 5150–5350 MHz and 5470–5725 MHz, and 5945–6425 MHz respectively.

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

## Frontend integration

The browser-side subscription lifecycle and snapshot handling are documented in [frontend API integration](../frontend/api.md#live-wi-fi-scanning).

## Proposed component responsibilities

| Component | Responsibility |
|---|---|
| `AppState` | Owns the shared scanner instance alongside existing application state |
| `Scanner` | Manages the subscriber counter, task startup, and access to scan events |
| `kawaiifi` platform interface | Selects the default interface, requests scans through the operating system's Wi-Fi backend, and returns BSSID data |
| Scanner task | Runs the repeated scan cycle, checks whether subscribers remain, and creates complete snapshots |
| Tokio broadcast channel | Distributes scan results and errors to active SSE subscriptions |
| SSE handler | Owns a scan connection and forwards scanner events over HTTP |
| Frontend | Consumes the SSE stream and reconciles complete snapshots; see [frontend API integration](../frontend/api.md#live-wi-fi-scanning) |

## Non-goals for the initial implementation

- Supporting operating systems other than Windows, Linux, and macOS.
- Scanning multiple adapters or providing adapter selection UI.
- Persisting raw scan observations in SQLite.
- Automatically creating or changing configured APs or BSSIDs from scan results.
- Sending incremental BSSID events instead of complete snapshots.
- Separate scanner status events or structured error codes.
- Explicit REST start/stop control endpoints.
- WebSockets.
