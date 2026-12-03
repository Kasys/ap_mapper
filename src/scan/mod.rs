//! Live Wi-Fi scanning and distribution of temporary scan observations.

use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use tokio::sync::broadcast;

#[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
mod platform;

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
mod platform {
    use super::ScanResult;

    pub(super) fn scan_once(
        on_request: &mut impl FnMut(),
    ) -> Result<ScanResult, String> {
        on_request();
        Err("Wi-Fi scanning is not supported on this platform.".to_string())
    }
}

const MIN_SCAN_INTERVAL: Duration = Duration::from_millis(500);
const CHANNEL_CAPACITY: usize = 16;

/// Shared scanner used by all active SSE subscriptions.
#[derive(Clone)]
pub struct Scanner {
    inner: Arc<ScannerInner>,
}

struct ScannerInner {
    events: broadcast::Sender<ScanEvent>,
    subscribers: AtomicUsize,
    running: Mutex<bool>,
}

#[derive(Clone, Debug)]
pub(crate) enum ScanEvent {
    Result(ScanResult),
    Error(ScanError),
}

/// Complete observation snapshot produced by one scan.
#[derive(Clone, Debug, serde::Serialize)]
pub(crate) struct ScanResult {
    /// Adapter used to collect this snapshot.
    pub adapter: AdapterInfo,
    /// Complete set of BSSIDs detected during this scan.
    pub bssids: Vec<BssidObservation>,
}

/// Information identifying the adapter used for a scan.
#[derive(Clone, Debug, serde::Serialize)]
pub(crate) struct AdapterInfo {
    /// Platform-provided name or description of the interface used for this scan.
    pub name: String,
}

/// One BSSID observed during a scan.
#[derive(Clone, Debug, serde::Serialize)]
pub(crate) struct BssidObservation {
    /// BSSID MAC address in colon-separated hexadecimal notation.
    pub bssid: String,
    /// SSID decoded by the scanning library; hidden or unavailable SSIDs are empty.
    pub ssid: String,
    /// Received signal strength in dBm.
    pub rssi: i32,
    /// Channel center frequency in kHz, converted from the library's MHz value.
    pub frequency: u32,
}

/// A scan failure sent to all active subscribers.
#[derive(Clone, Debug, serde::Serialize)]
pub(crate) struct ScanError {
    pub message: String,
}

/// One subscription to the shared scanner.
pub(crate) struct ScanConnection {
    pub receiver: broadcast::Receiver<ScanEvent>,
    pub _guard: ConnectionGuard,
}

/// Keeps the scanner active for the lifetime of one SSE connection.
pub(crate) struct ConnectionGuard {
    inner: Arc<ScannerInner>,
}

impl Scanner {
    /// Creates a scanner without starting any background work.
    pub fn new() -> Self {
        let (events, _) = broadcast::channel(CHANNEL_CAPACITY);

        Self {
            inner: Arc::new(ScannerInner {
                events,
                subscribers: AtomicUsize::new(0),
                running: Mutex::new(false),
            }),
        }
    }

    /// Registers a subscriber and starts the shared scan task when necessary.
    pub(crate) fn connect(&self) -> ScanConnection {
        let receiver = self.inner.events.subscribe();

        // Serialize connection startup with task shutdown. This prevents a
        // connection from observing a task as running just as it exits.
        let mut running = self
            .inner
            .running
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        self.inner.subscribers.fetch_add(1, Ordering::SeqCst);

        if !*running {
            *running = true;
            let inner = Arc::clone(&self.inner);
            tokio::task::spawn_blocking(move || run(inner));
        }

        ScanConnection {
            receiver,
            _guard: ConnectionGuard {
                inner: Arc::clone(&self.inner),
            },
        }
    }
}

impl Default for Scanner {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for ConnectionGuard {
    fn drop(&mut self) {
        self.inner.subscribers.fetch_sub(1, Ordering::SeqCst);
    }
}

fn run(inner: Arc<ScannerInner>) {
    let mut next_scan = Instant::now();

    loop {
        if stop_if_unused(&inner) {
            return;
        }

        let now = Instant::now();
        if now < next_scan {
            thread::sleep(next_scan - now);
        }

        if stop_if_unused(&inner) {
            return;
        }

        let mut interval_start = Instant::now();
        let event = match platform::scan_once(&mut || interval_start = Instant::now()) {
            Ok(result) => ScanEvent::Result(result),
            Err(message) => ScanEvent::Error(ScanError { message }),
        };

        let _ = inner.events.send(event);
        next_scan = interval_start + MIN_SCAN_INTERVAL;
    }
}

fn stop_if_unused(inner: &ScannerInner) -> bool {
    let mut running = inner
        .running
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);

    if inner.subscribers.load(Ordering::SeqCst) == 0 {
        *running = false;
        true
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connection_guard_decrements_the_subscriber_count() {
        let (events, _) = broadcast::channel(CHANNEL_CAPACITY);
        let inner = Arc::new(ScannerInner {
            events,
            subscribers: AtomicUsize::new(1),
            running: Mutex::new(false),
        });

        let guard = ConnectionGuard {
            inner: Arc::clone(&inner),
        };

        drop(guard);

        assert_eq!(inner.subscribers.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn scan_error_uses_a_single_message_field() {
        let error = ScanError {
            message: "Scanning timed out.".to_string(),
        };

        let value = serde_json::to_value(error).unwrap();

        assert_eq!(value, serde_json::json!({"message": "Scanning timed out."}));
    }

    #[test]
    fn scan_result_uses_the_expected_json_shape() {
        let result = ScanResult {
            adapter: AdapterInfo {
                name: "Wi-Fi adapter".to_string(),
            },
            bssids: vec![BssidObservation {
                bssid: "AA:BB:CC:DD:EE:FF".to_string(),
                ssid: "Example".to_string(),
                rssi: -58,
                frequency: 5_180_000,
            }],
        };

        let value = serde_json::to_value(result).unwrap();

        assert_eq!(value["adapter"]["name"], "Wi-Fi adapter");
        assert_eq!(value["bssids"][0]["bssid"], "AA:BB:CC:DD:EE:FF");
        assert_eq!(value["bssids"][0]["rssi"], -58);
        assert!(value["bssids"][0].get("link_quality").is_none());
        assert_eq!(value["bssids"][0]["frequency"], 5_180_000);
    }
}
