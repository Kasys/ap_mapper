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
use utoipa::ToSchema;

const MIN_SCAN_INTERVAL: Duration = Duration::from_millis(500);
const CHANNEL_CAPACITY: usize = 16;
const MOCK_SCAN_ENV: &str = "AP_MAPPER_MOCK_SCAN";
static MOCK_SCAN_SEQUENCE: AtomicUsize = AtomicUsize::new(0);

/// Shared scanner used by all active SSE subscriptions.
#[derive(Clone, Debug)]
pub struct Scanner {
    inner: Arc<ScannerInner>,
}

#[derive(Debug)]
struct ScannerInner {
    events: broadcast::Sender<ScanEvent>,
    subscribers: AtomicUsize,
    running: Mutex<bool>,
}

/// JSON payload carried by one of the named SSE scan events.
#[derive(Clone, Debug, serde::Serialize, ToSchema)]
#[serde(untagged)]
pub(crate) enum ScanEvent {
    /// Complete snapshot collected successfully.
    Result(ScanResult),
    /// Failure encountered while collecting a snapshot.
    Error(ScanError),
}

/// Complete observation snapshot produced by one scan.
#[derive(Clone, Debug, serde::Serialize, ToSchema)]
pub(crate) struct ScanResult {
    /// Adapter used to collect this snapshot.
    pub adapter: AdapterInfo,
    /// Complete set of BSSIDs detected during this scan.
    pub bssids: Vec<BssidObservation>,
}

/// Information identifying the adapter used for a scan.
#[derive(Clone, Debug, serde::Serialize, ToSchema)]
pub(crate) struct AdapterInfo {
    /// Platform-provided name or description of the interface used for this scan.
    pub name: String,
}

/// One BSSID observed during a scan.
#[derive(Clone, Debug, serde::Serialize, ToSchema)]
pub(crate) struct BssidObservation {
    /// BSSID MAC address in colon-separated hexadecimal notation.
    pub bssid: String,
    /// SSID decoded by the scanning library; hidden or unavailable SSIDs are empty.
    pub ssid: String,
    /// Wireless band derived from the channel center frequency.
    pub band: String,
    /// Received signal strength in dBm.
    pub rssi: i32,
    /// Channel center frequency in kHz, converted from the library's MHz value.
    pub frequency: u32,
}

/// A scan failure sent to all active subscribers.
#[derive(Clone, Debug, serde::Serialize, ToSchema)]
pub(crate) struct ScanError {
    /// Human-readable explanation of the scan failure.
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
        let event = match scan_once(|| interval_start = Instant::now()) {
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

/// Maps a channel center frequency in kHz to the supported WLAN band label.
fn frequency_band(frequency_khz: u32) -> &'static str {
    match frequency_khz {
        2_400_000..=2_483_500 => "2.4 GHz",
        5_150_000..=5_350_000 | 5_470_000..=5_725_000 => "5 GHz",
        5_945_000..=6_425_000 => "6 GHz",
        _ => "Unknown",
    }
}

/// Runs one scan using either the configured mock or the platform Wi-Fi backend.
fn scan_once(on_request: impl FnOnce()) -> Result<ScanResult, String> {
    if std::env::var_os(MOCK_SCAN_ENV).is_some() {
        on_request();
        let sequence = MOCK_SCAN_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        return Ok(mock_scan(sequence));
    }

    scan_hardware_once(on_request)
}

/// One synthetic network and its deterministic visibility schedule.
struct MockNetwork {
    bssid: &'static str,
    ssid: &'static str,
    frequency: u32,
    show_scans: usize,
    hide_scans: usize,
    phase_offset: usize,
}

/// Mock visibility schedules are deliberately varied so networks do not share
/// the same cycle length or transition points.
const MOCK_NETWORKS: [MockNetwork; 10] = [
    MockNetwork {
        bssid: "02:00:00:00:00:01",
        ssid: "AP Mapper Lab",
        frequency: 2_412_000,
        show_scans: 21,
        hide_scans: 7,
        phase_offset: 0,
    },
    MockNetwork {
        bssid: "02:00:00:00:00:02",
        ssid: "Coffee & Wi-Fi",
        frequency: 5_180_000,
        show_scans: 17,
        hide_scans: 9,
        phase_offset: 5,
    },
    MockNetwork {
        bssid: "02:00:00:00:00:03",
        ssid: "Guest Network",
        frequency: 5_745_000,
        show_scans: 13,
        hide_scans: 11,
        phase_offset: 11,
    },
    MockNetwork {
        bssid: "02:00:00:00:00:04",
        ssid: "Hidden Network",
        frequency: 2_437_000,
        show_scans: 23,
        hide_scans: 5,
        phase_offset: 17,
    },
    MockNetwork {
        bssid: "02:00:00:00:00:05",
        ssid: "Workshop",
        frequency: 5_220_000,
        show_scans: 19,
        hide_scans: 8,
        phase_offset: 3,
    },
    MockNetwork {
        bssid: "02:00:00:00:00:06",
        ssid: "IoT Devices",
        frequency: 2_462_000,
        show_scans: 11,
        hide_scans: 13,
        phase_offset: 9,
    },
    MockNetwork {
        bssid: "02:00:00:00:00:07",
        ssid: "Office 6 GHz",
        frequency: 6_105_000,
        show_scans: 29,
        hide_scans: 6,
        phase_offset: 14,
    },
    MockNetwork {
        bssid: "02:00:00:00:00:08",
        ssid: "Meeting Room",
        frequency: 5_500_000,
        show_scans: 16,
        hide_scans: 7,
        phase_offset: 2,
    },
    MockNetwork {
        bssid: "02:00:00:00:00:09",
        ssid: "Guest 2.4 GHz",
        frequency: 2_422_000,
        show_scans: 25,
        hide_scans: 9,
        phase_offset: 19,
    },
    MockNetwork {
        bssid: "02:00:00:00:00:0A",
        ssid: "Lab 6 GHz",
        frequency: 6_245_000,
        show_scans: 14,
        hide_scans: 5,
        phase_offset: 7,
    },
];

fn mock_network_is_visible(network: &MockNetwork, sequence: usize) -> bool {
    let cycle_length = network.show_scans + network.hide_scans;
    ((sequence % cycle_length) + network.phase_offset) % cycle_length < network.show_scans
}

/// Creates a deterministic mock snapshot with ten networks, independent
/// visibility schedules, and signal strengths that vary between scans.
fn mock_scan(sequence: usize) -> ScanResult {
    let bssids = MOCK_NETWORKS
        .iter()
        .enumerate()
        .filter(|(_, network)| mock_network_is_visible(network, sequence))
        .map(|(index, network)| BssidObservation {
            bssid: network.bssid.to_string(),
            ssid: if index == 3 {
                String::new()
            } else {
                network.ssid.to_string()
            },
            band: frequency_band(network.frequency).to_string(),
            rssi: -42 - ((sequence * 3 + index * 11) % 25) as i32,
            frequency: network.frequency,
        })
        .collect();

    ScanResult {
        adapter: AdapterInfo {
            name: "AP Mapper Mock Wi-Fi Adapter".to_string(),
        },
        bssids,
    }
}

#[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
fn scan_hardware_once(on_request: impl FnOnce()) -> Result<ScanResult, String> {
    let interface = kawaiifi::default_interface()
        .map_err(|error| error.to_string())?
        .ok_or_else(|| "No Wi-Fi interface is available.".to_string())?;

    #[cfg(target_os = "windows")]
    let adapter_name = interface.description();

    #[cfg(target_os = "linux")]
    let adapter_name = interface.name().to_owned();

    #[cfg(target_os = "macos")]
    let adapter_name = interface
        .name()
        .ok_or_else(|| "The Wi-Fi interface has no name.".to_string())?;

    // Start the minimum-interval measurement immediately before requesting the scan.
    on_request();

    let scan = interface
        .scan_blocking()
        .map_err(|error| error.to_string())?;

    let bssids = scan
        .bss_list()
        .iter()
        .map(|bss| {
            let frequency = bss.frequency_mhz() * 1_000;

            BssidObservation {
                bssid: bss
                    .bssid()
                    .iter()
                    .map(|byte| format!("{byte:02X}"))
                    .collect::<Vec<_>>()
                    .join(":"),
                ssid: bss.ssid().unwrap_or_default().to_string(),
                band: frequency_band(frequency).to_string(),
                rssi: bss.signal_dbm(),
                frequency,
            }
        })
        .collect();

    Ok(ScanResult {
        adapter: AdapterInfo { name: adapter_name },
        bssids,
    })
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
fn scan_hardware_once(on_request: impl FnOnce()) -> Result<ScanResult, String> {
    on_request();
    Err("Wi-Fi scanning is not supported on this platform.".to_string())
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
    fn frequency_band_maps_supported_ranges_and_unknown_frequencies() {
        assert_eq!(frequency_band(2_400_000), "2.4 GHz");
        assert_eq!(frequency_band(2_483_500), "2.4 GHz");
        assert_eq!(frequency_band(5_150_000), "5 GHz");
        assert_eq!(frequency_band(5_725_000), "5 GHz");
        assert_eq!(frequency_band(5_945_000), "6 GHz");
        assert_eq!(frequency_band(6_425_000), "6 GHz");
        assert_eq!(frequency_band(5_800_000), "Unknown");
    }

    #[test]
    fn mock_scan_produces_a_realistic_snapshot() {
        let result = mock_scan(0);

        assert_eq!(result.adapter.name, "AP Mapper Mock Wi-Fi Adapter");
        assert_eq!(result.bssids.len(), 10);
        assert_eq!(result.bssids[0].bssid, "02:00:00:00:00:01");
        assert_eq!(result.bssids[0].frequency, 2_412_000);
        assert_eq!(result.bssids[0].band, "2.4 GHz");
        assert!(result.bssids[0].rssi < 0);
        assert_eq!(
            result
                .bssids
                .iter()
                .find(|bssid| bssid.bssid == "02:00:00:00:00:04")
                .unwrap()
                .ssid,
            ""
        );
    }

    #[test]
    fn mock_scan_varies_signal_strength_and_network_visibility() {
        let first = mock_scan(0);
        let second = mock_scan(1);

        assert_ne!(first.bssids[0].rssi, second.bssids[0].rssi);

        for network in &MOCK_NETWORKS {
                let was_visible = (0..200).any(|sequence| mock_network_is_visible(network, sequence));
            let was_hidden = (0..200).any(|sequence| !mock_network_is_visible(network, sequence));

            assert!(
                was_visible,
                "{} should appear during the mock cycle",
                network.bssid
            );
            assert!(
                was_hidden,
                "{} should disappear during the mock cycle",
                network.bssid
            );
            assert!((1..=50).contains(&network.show_scans));
            assert!((1..=50).contains(&network.hide_scans));
        }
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
                band: "5 GHz".to_string(),
                rssi: -58,
                frequency: 5_180_000,
            }],
        };

        let value = serde_json::to_value(result).unwrap();

        assert_eq!(
            value,
            serde_json::json!({
                "adapter": {"name": "Wi-Fi adapter"},
                "bssids": [{
                    "bssid": "AA:BB:CC:DD:EE:FF",
                    "ssid": "Example",
                    "band": "5 GHz",
                    "rssi": -58,
                    "frequency": 5_180_000
                }]
            })
        );
    }
}
