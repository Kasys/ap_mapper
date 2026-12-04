//! Server-Sent Events endpoint for live Wi-Fi scan observations.

use std::{convert::Infallible, time::Duration};

use axum::{
    extract::State,
    response::sse::{Event, KeepAlive, Sse},
};
use tokio_stream::{StreamExt, wrappers::BroadcastStream};
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    api::state::AppState,
    scan::{ScanConnection, ScanEvent},
};

/// Builds the live scanning route.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().nest("/scan", OpenApiRouter::new().routes(routes!(stream_scan)))
}

#[utoipa::path(
    get,
    path = "",
    tag = "Scanning",
    summary = "Stream Wi-Fi scan results",
    description = "Opens a server-sent event stream while at least one client is connected. Each SSE frame has an event name and a JSON data payload. The scan_result event carries a ScanResult snapshot; the scan_error event carries a ScanError payload. Keep-alive comments do not contain scan data.",
    responses((
        status = axum::http::StatusCode::OK,
        description = "SSE frames containing scan_result (ScanResult) or scan_error (ScanError) events",
        content_type = "text/event-stream",
        body = crate::scan::ScanResult
    ))
)]
/// Streams complete Wi-Fi scan snapshots and scan errors to the connected client.
///
/// `scan_result` and `scan_error` are SSE event names; their JSON payloads are
/// described by [`crate::scan::ScanResult`] and [`crate::scan::ScanError`].
pub async fn stream_scan(
    State(state): State<AppState>,
) -> Sse<impl tokio_stream::Stream<Item = Result<Event, Infallible>>> {
    let ScanConnection {
        receiver,
        _guard: guard,
    } = state.scanner.connect();

    let events = BroadcastStream::new(receiver).filter_map(move |result| {
        let _ = &guard;

        result.ok().map(|event| {
            Ok(match event {
                ScanEvent::Result(result) => Event::default()
                    .event("scan_result")
                    .json_data(result)
                    .unwrap_or_else(|_| {
                        Event::default()
                            .event("scan_error")
                            .data(r#"{"message":"Failed to serialize scan results."}"#)
                    }),
                ScanEvent::Error(error) => Event::default()
                    .event("scan_error")
                    .json_data(error)
                    .unwrap_or_else(|_| {
                        Event::default()
                            .event("scan_error")
                            .data(r#"{"message":"Failed to serialize scan error."}"#)
                    }),
            })
        })
    });

    Sse::new(events).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(15))
            .text("keep-alive"),
    )
}
