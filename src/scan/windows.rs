//! Windows Wi-Fi scanning through the `kawaiifi` library.

use super::{AdapterInfo, BssidObservation, ScanResult};

/// Runs one scan using the first interface returned by `kawaiifi`.
///
/// The interface is resolved for every scan so that a newly available default
/// interface can be picked up after a previous scan failed.
pub(super) fn scan_once(
    on_request: &mut impl FnMut(),
) -> Result<ScanResult, String> {
    let interface = kawaiifi::default_interface()
        .map_err(|error| error.to_string())?
        .ok_or_else(|| "No Wi-Fi interface is available.".to_string())?;

    // Keep the scanner's minimum interval anchored to the scan request rather
    // than interface discovery.
    on_request();

    let scan = interface
        .scan_blocking()
        .map_err(|error| error.to_string())?;

    let bssids = scan
        .bss_list()
        .iter()
        .map(|bss| BssidObservation {
            bssid: bss
                .bssid()
                .iter()
                .map(|byte| format!("{byte:02X}"))
                .collect::<Vec<_>>()
                .join(":"),
            ssid: bss.ssid_lossy().unwrap_or_default(),
            rssi: bss.signal_dbm(),
            link_quality: u32::from(bss.link_quality()),
            // kawaiifi exposes the Windows frequency rounded to the nearest MHz.
            frequency: bss.frequency_mhz() * 1_000,
        })
        .collect();

    Ok(ScanResult {
        adapter: AdapterInfo {
            name: interface.description(),
        },
        bssids,
    })
}
