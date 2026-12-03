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
    description = "Opens a server-sent event stream. Scanning runs while at least one client is connected. The stream emits complete scan_result snapshots and scan_error messages.",
    responses((
        status = axum::http::StatusCode::OK,
        description = "A stream of scan_result and scan_error events",
        content_type = "text/event-stream"
    ))
)]
/// Streams complete Wi-Fi scan snapshots and scan errors to the connected client.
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
