//! Server-Sent Events endpoint for live Wi-Fi scan observations.

use std::{convert::Infallible, time::Duration};

use axum::{
    extract::State,
    response::sse::{Event, KeepAlive, Sse},
};
use futures_util::stream;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    api::state::AppState,
    scan::{ScanConnection, ScanEvent},
};

/// Builds the live scanning route.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(stream_scan))
}

#[utoipa::path(
    get,
    path = "/scan",
    tag = "Scanning",
    summary = "Stream Wi-Fi scan results",
    description = "Opens a server-sent event stream. The server starts scanning while at least one client is connected.",
    responses((
        status = 200,
        description = "A stream of scan_result and scan_error events",
        content_type = "text/event-stream"
    ))
)]
/// Streams complete Wi-Fi scan snapshots and scan errors to the connected client.
pub async fn stream_scan(
    State(state): State<AppState>,
) -> Sse<impl futures_util::Stream<Item = Result<Event, Infallible>>> {
    let ScanConnection {
        receiver,
        _guard: guard,
    } = state.scanner.connect();

    let events = stream::unfold((receiver, guard), |(mut receiver, guard)| async move {
        loop {
            match receiver.recv().await {
                Ok(event) => {
                    let event = match event {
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
                    };

                    return Some((Ok(event), (receiver, guard)));
                }
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                Err(tokio::sync::broadcast::error::RecvError::Closed) => return None,
            }
        }
    });

    Sse::new(events).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(15))
            .text("keep-alive"),
    )
}
