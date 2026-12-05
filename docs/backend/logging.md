# Application logging

AP Mapper uses `tracing` for structured application logs. Events are written to both the console and daily rolling log files.

## Log output

- Console output is written to standard output.
- File output is written to `logs/ap-mapper.YYYY-MM-DD` relative to the application working directory.
- Both outputs use the `RUST_LOG` filter when it is set. The default level is `info`.
- ANSI color codes are disabled in log files.

The application retains the seven newest daily log files. It prunes older files at startup and once per day while running. The `logs/` directory is ignored by Git.

## Event levels

Use log levels consistently so the default `info` filter provides useful operational visibility without producing excessive detail.

| Level | Use |
|---|---|
| `ERROR` | Unexpected failures that prevent an operation or the application from working correctly. |
| `WARN` | Recoverable operational problems and failed server-side HTTP responses (5xx). |
| `INFO` | Application lifecycle events and every HTTP response. |
| `DEBUG` | Detailed internal processing, configuration decisions, and subsystem activity. |
| `TRACE` | High-frequency or very detailed events that are useful only when investigating a specific problem. |

### HTTP requests

The server uses `tower-http`'s `TraceLayer` to log every HTTP response at `INFO`. Each request log includes:

- HTTP method
- URL path, without query parameters
- Response status
- Time until the response is produced

This covers API endpoints, the floor-plan file service, and the Swagger UI. Ordinary client errors such as 400 and 404 responses remain `INFO`; they are expected outcomes and should not clutter warnings. Server errors (5xx) additionally produce a `WARN` event.

Do not add duplicate request logs in individual handlers. Log handler-specific context only when it adds information that the middleware cannot provide.

Do not log request or response bodies, headers, query parameters, credentials, or tokens. Avoid logging SSIDs and BSSIDs at `INFO`; use `DEBUG` or `TRACE` only when their values are necessary for diagnosing a scan.

For streaming responses such as server-sent events, the request log records the response status and the time until the response is established; it does not measure the full stream lifetime. Do not log every stream event at `INFO`; use `DEBUG` or `TRACE` for scan-cycle details and individual observations.

### Application and subsystem events

- Log startup milestones and the listening address at `INFO`.
- Log successful high-level operations only when they are useful for understanding application activity.
- Log recoverable failures at `WARN` and unexpected failures at `ERROR`.
- Keep detailed database, file, and scanning internals at `DEBUG` or `TRACE`.
- Avoid logging the same failure at multiple layers. The layer that handles an error should log it once with useful context.

## Filtering

Set a more detailed filter with:

Bash:

```sh
RUST_LOG=debug cargo run
```

PowerShell:

```powershell
$env:RUST_LOG = "debug"
cargo run
```
