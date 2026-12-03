# Swagger UI Streaming Plugin

> Status: Design notes only. This is a possible future standalone project, not part of the current AP Mapper implementation plan.

## Motivation

Swagger UI's standard **Try it out** workflow is designed around ordinary HTTP request/response operations. It does not provide a useful interface for consuming long-lived streaming responses: the request remains pending, and incoming events are not presented as they arrive.

A reusable plugin could add first-class support for streaming API operations. It should work independently of AP Mapper and support different streaming response formats rather than being tied to the Wi-Fi scan endpoint.

There is no plan to implement this plugin as part of the current AP Mapper work.

## Project boundary

The plugin should have its **own Git repository**.

A separate repository keeps the plugin independent of AP Mapper and allows it to:

- Support any API described by an OpenAPI document, not only AP Mapper.
- Be developed, tested, versioned, and released independently.
- Avoid coupling its implementation to AP Mapper's Rust backend or Utoipa setup.
- Be reused by projects that embed Swagger UI in different ways.

AP Mapper would consume a released or built version of the plugin when there is a concrete need. The integration should remain a small Swagger UI asset/configuration change rather than importing plugin implementation into the AP Mapper codebase.

The exact repository name, distribution format, and release process are undecided.

## Intended user experience

For operations identified as streaming, replace Swagger UI's normal **Execute** button with a connection control:

| State | Action |
|---|---|
| Disconnected | **Connect** |
| Connecting | **Disconnect** (cancels the pending request) |
| Connected | **Disconnect** |
| Error | **Connect** (allows retry) |
| Completed | **Connect** (allows another run) |

The ordinary **Execute** workflow remains unchanged for non-streaming operations.

Connecting starts the HTTP request and displays incoming data as it arrives. Disconnecting aborts the request and releases its resources. Connecting again creates a new request and a new stream.

The streaming response area should retain useful response metadata, such as the HTTP status and response headers, while presenting incoming events or records incrementally. Connection state and errors should be visible to the user.

## Detecting streaming operations

The plugin needs to know that an operation is intended to stream **before** the user starts it. The response's actual \`Content-Type\` is only available after the request begins, which is too late to decide whether to show **Execute** or **Connect**.

Use the OpenAPI response content definitions to identify known streaming media types. An optional vendor extension such as \`x-streaming: true\` could explicitly mark operations whose streaming behavior is not apparent from their media type.

Do not infer application-level streaming solely from HTTP transfer details such as chunked transfer encoding. Those details do not define message framing or guarantee that an operation is intended to remain open.

A media type can describe a representation without fully defining its streaming framing. The plugin should therefore distinguish between:

- Media types for which it has a parser.
- Explicitly marked streams that can be displayed as raw text or bytes.
- Ordinary finite responses, which should continue to use Swagger UI's normal execution flow.

## Request handling

Use the request information and authentication state prepared by Swagger UI rather than reimplementing OpenAPI request serialization.

A Fetch-based implementation with \`ReadableStream\` can consume response data incrementally and use an \`AbortController\` to disconnect. This approach can preserve the request method, URL, query parameters, headers, body, and authentication configured in Swagger UI.

A native \`EventSource\` is not sufficient as the general transport because it does not support arbitrary request methods, request bodies, or headers. It may still be useful as a reference for SSE semantics, but the plugin should use Fetch for its shared request lifecycle.

The implementation must handle non-success HTTP responses, connection failures, user-initiated cancellation, and normal stream completion. It should not silently reconnect unless a future design explicitly defines reconnection behavior. A manual **Connect** action provides a predictable initial model.

## Stream formats

The plugin should use format-specific parsers behind a small common interface. A parser consumes the response stream and reports parsed messages, errors, and completion to the viewer.

Initial candidates:

| Media type | Handling |
|---|---|
| \`text/event-stream\` | Parse Server-Sent Events, including event names and data |
| \`application/x-ndjson\` | Split newline-delimited JSON records and parse each record |
| \`application/stream+json\` | Investigate and support only where the framing semantics are clear |
| Other explicitly marked types | Provide a raw incremental text/byte view when possible |

The viewer must not assume that individual Fetch chunks correspond to complete messages. Network chunks can split one message or contain multiple messages. Each parser is responsible for reconstructing its format's message boundaries.

For unrecognized formats, a raw view may display decoded text as it arrives, but it must not label arbitrary transport chunks as application records.

## Viewer responsibilities

The streaming viewer should provide:

- Connection state: disconnected, connecting, connected, error, and completed.
- Incremental display of incoming events or records.
- Timestamps for received messages.
- Useful formatting for parsed JSON payloads.
- Response status and headers.
- A clear way to disconnect and stop reading.
- A visible error when parsing or transport fails.

Keeping the viewer generic allows individual parsers to focus on framing and decoding rather than UI behavior.

## Swagger UI integration

The plugin should use Swagger UI's supported plugin/component extension points where possible. Replacing the operation's **Execute** control is likely to require wrapping or overriding the relevant operation UI component and connecting it to Swagger UI's prepared request state.

Before implementation, investigate the exact Swagger UI version and extension APIs used by the target integration. In particular:

- Determine how to replace the execution control for selected operations.
- Reuse Swagger UI's request preparation, authentication, and parameter serialization.
- Determine how to render streaming output in the operation response area.
- Confirm how the plugin can access the Swagger UI runtime and its component dependencies.
- Test the integration against a pinned Swagger UI version and document upgrade compatibility.

For AP Mapper, \`utoipa-swagger-ui\` currently embeds Swagger UI and exposes a static-asset overwrite mechanism. That may provide a practical way to load the standalone plugin without changing the backend API architecture. Verify the exact crate and Swagger UI behavior when integration work begins.

The plugin should avoid depending on undocumented internals where possible. If an internal component override is unavoidable, isolate it and test it against the pinned Swagger UI version.

## Suggested implementation stages

1. **Integration proof:** Load a minimal plugin and replace the execution control for one explicitly marked operation.
2. **Request lifecycle:** Start a Fetch request using Swagger UI's prepared request, show connection state, and support cancellation.
3. **Streaming viewer:** Display response metadata and incrementally received content.
4. **SSE parser:** Parse \`text/event-stream\` correctly, including events split across transport chunks.
5. **NDJSON parser:** Parse newline-delimited JSON records, including records split across chunks.
6. **Generic fallback:** Add a raw incremental view for explicitly marked formats without a dedicated parser.
7. **Compatibility and documentation:** Pin/test supported Swagger UI versions and document installation, configuration, and limitations.

These stages are a possible order of work, not a commitment or implementation schedule.

## Open design questions

- Which OpenAPI versions and Swagger UI versions should be supported?
- Should \`x-streaming: true\` be required for non-standard streaming media types, or should the plugin allow explicit configuration?
- Which additional media types are worth supporting?
- How should binary streams be displayed or downloaded?
- Should the viewer retain all messages, limit history, or offer a configurable buffer?
- Should reconnect behavior ever be configurable?
- What distribution format best suits both standalone Swagger UI and integrations such as \`utoipa-swagger-ui\`?
- How can component overrides be kept compatible across Swagger UI upgrades?

## AP Mapper example

AP Mapper's \`GET /api/scan\` endpoint returns \`text/event-stream\` and emits \`scan_result\` and \`scan_error\` events. It is a useful integration and test case for the plugin, but it should not define the plugin's public architecture or limit its supported use cases.
