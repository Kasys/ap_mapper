//! Windows WLAN API implementation of one scan cycle.

use std::{
    ffi::c_void,
    ptr::{null, null_mut},
    sync::mpsc::{self, Receiver, RecvTimeoutError, Sender},
    time::{Duration, Instant},
};

use windows_sys::Win32::{
    Foundation::{BOOL, HANDLE},
    NetworkManagement::{
        IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_ROW2, MIB_IF_TABLE2},
        WiFi::{
            L2_NOTIFICATION_DATA, WLAN_BSS_LIST, WLAN_INTERFACE_INFO,
            WLAN_INTERFACE_INFO_LIST, WlanCloseHandle, WlanEnumInterfaces,
            WlanFreeMemory, WlanGetNetworkBssList, WlanOpenHandle,
            WlanRegisterNotification, WlanScan,
        },
    },
};

use super::{AdapterInfo, BssidObservation, ScanResult};

const WLAN_CLIENT_VERSION: u32 = 2;
const WLAN_NOTIFICATION_SOURCE_ACM: u32 = 0x0000_0008;
const WLAN_NOTIFICATION_SOURCE_NONE: u32 = 0;
const WLAN_NOTIFICATION_ACM_SCAN_COMPLETE: u32 = 7;
const WLAN_NOTIFICATION_ACM_SCAN_FAIL: u32 = 8;
const SCAN_TIMEOUT: Duration = Duration::from_millis(1_000);

#[derive(Clone, Copy)]
enum ScanNotification {
    Complete(windows_sys::core::GUID),
    Failed(windows_sys::core::GUID),
}

unsafe extern "system" fn notification_callback(
    data: *mut L2_NOTIFICATION_DATA,
    context: *mut c_void,
) {
    if data.is_null() || context.is_null() {
        return;
    }

    let data = unsafe { &*data };
    if data.NotificationSource & WLAN_NOTIFICATION_SOURCE_ACM == 0 {
        return;
    }

    let notification = match data.NotificationCode {
        WLAN_NOTIFICATION_ACM_SCAN_COMPLETE => {
            Some(ScanNotification::Complete(data.InterfaceGuid))
        }
        WLAN_NOTIFICATION_ACM_SCAN_FAIL => {
            Some(ScanNotification::Failed(data.InterfaceGuid))
        }
        _ => None,
    };

    if let Some(notification) = notification {
        let sender = unsafe { &*(context.cast::<Sender<ScanNotification>>()) };
        let _ = sender.send(notification);
    }
}

struct WlanSession {
    handle: HANDLE,
    notifications: Receiver<ScanNotification>,
    callback_context: *mut c_void,
    registered: bool,
}

impl WlanSession {
    fn open() -> Result<Self, String> {
        let mut negotiated_version = 0;
        let mut handle = null_mut();

        let status = unsafe {
            WlanOpenHandle(
                WLAN_CLIENT_VERSION,
                null(),
                &mut negotiated_version,
                &mut handle,
            )
        };

        if status != 0 {
            return Err(format!("Could not open the Windows WLAN service (error {status})."));
        }

        let (sender, notifications) = mpsc::channel();
        let callback_context = Box::into_raw(Box::new(sender)).cast::<c_void>();

        let mut session = Self {
            handle,
            notifications,
            callback_context,
            registered: false,
        };

        let status = unsafe {
            WlanRegisterNotification(
                session.handle,
                WLAN_NOTIFICATION_SOURCE_ACM,
                0 as BOOL,
                Some(notification_callback),
                session.callback_context,
                null(),
                null_mut(),
            )
        };

        if status != 0 {
            return Err(format!("Could not register WLAN notifications (error {status})."));
        }

        session.registered = true;
        Ok(session)
    }

    fn scan(&self, on_request: &mut impl FnMut()) -> Result<ScanResult, String> {
        let interface = self.first_physical_interface()?;

        on_request();

        let status = unsafe {
            WlanScan(
                self.handle,
                &interface.InterfaceGuid,
                null(),
                null(),
                null(),
            )
        };

        if status != 0 {
            return Err(format!("Could not start a Wi-Fi scan (error {status})."));
        }

        self.wait_for_scan(&interface.InterfaceGuid)?;
        let bssids = self.read_bssids(&interface.InterfaceGuid)?;

        Ok(ScanResult {
            adapter: AdapterInfo {
                name: wide_string(&interface.strInterfaceDescription),
            },
            bssids,
        })
    }

    fn first_physical_interface(&self) -> Result<WLAN_INTERFACE_INFO, String> {
        let mut list: *mut WLAN_INTERFACE_INFO_LIST = null_mut();
        let status = unsafe { WlanEnumInterfaces(self.handle, null(), &mut list) };

        if status != 0 {
            return Err(format!("Could not enumerate Wi-Fi adapters (error {status})."));
        }

        if list.is_null() {
            return Err("Windows returned an empty Wi-Fi adapter list.".to_string());
        }

        let list_ref = unsafe { &*list };
        let interfaces = unsafe {
            std::slice::from_raw_parts(
                list_ref.InterfaceInfo.as_ptr(),
                list_ref.dwNumberOfItems as usize,
            )
        };

        let mut selected = None;
        let mut lookup_error = None;

        for interface in interfaces {
            if interface.isState == 0 {
                continue;
            }

            match is_physical_interface(&interface.InterfaceGuid) {
                Ok(true) => {
                    selected = Some(*interface);
                    break;
                }
                Ok(false) => {}
                Err(error) => {
                    lookup_error = Some(error);
                    break;
                }
            }
        }

        unsafe { WlanFreeMemory(list.cast()) };

        if let Some(error) = lookup_error {
            return Err(error);
        }

        selected.ok_or_else(|| "No physical Wi-Fi adapter is available.".to_string())
    }

    fn wait_for_scan(&self, interface_guid: &windows_sys::core::GUID) -> Result<(), String> {
        let deadline = Instant::now() + SCAN_TIMEOUT;

        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err("Scanning timed out.".to_string());
            }

            match self.notifications.recv_timeout(remaining) {
                Ok(ScanNotification::Complete(guid)) if same_guid(&guid, interface_guid) => return Ok(()),
                Ok(ScanNotification::Failed(guid)) if same_guid(&guid, interface_guid) => {
                    return Err("Windows reported that the Wi-Fi scan failed.".to_string());
                }
                Ok(_) => {}
                Err(RecvTimeoutError::Timeout) => {
                    return Err("Scanning timed out.".to_string());
                }
                Err(RecvTimeoutError::Disconnected) => {
                    return Err("The Windows WLAN notification channel closed.".to_string());
                }
            }
        }
    }

    fn read_bssids(
        &self,
        interface_guid: &windows_sys::core::GUID,
    ) -> Result<Vec<BssidObservation>, String> {
        let mut list: *mut WLAN_BSS_LIST = null_mut();

        let status = unsafe {
            WlanGetNetworkBssList(
                self.handle,
                interface_guid,
                null(),
                3,
                0,
                null(),
                &mut list,
            )
        };

        if status != 0 {
            if !list.is_null() {
                unsafe { WlanFreeMemory(list.cast()) };
            }

            return Err(format!("Could not retrieve Wi-Fi scan results (error {status})."));
        }

        if list.is_null() {
            return Ok(Vec::new());
        }

        let list_ref = unsafe { &*list };
        let entries = unsafe {
            std::slice::from_raw_parts(
                list_ref.wlanBssEntries.as_ptr(),
                list_ref.dwNumberOfItems as usize,
            )
        };

        let bssids = entries
            .iter()
            .map(|entry| {
                let ssid_length = (entry.dot11Ssid.uSSIDLength as usize)
                    .min(entry.dot11Ssid.ucSSID.len());

                BssidObservation {
                    bssid: entry
                        .dot11Bssid
                        .iter()
                        .map(|byte| format!("{byte:02X}"))
                        .collect::<Vec<_>>()
                        .join(":"),
                    ssid: String::from_utf8_lossy(&entry.dot11Ssid.ucSSID[..ssid_length])
                        .into_owned(),
                    rssi: entry.lRssi,
                    link_quality: entry.uLinkQuality,
                    frequency: entry.ulChCenterFrequency,
                }
            })
            .collect();

        unsafe { WlanFreeMemory(list.cast()) };

        Ok(bssids)
    }
}

impl Drop for WlanSession {
    fn drop(&mut self) {
        unsafe {
            if self.registered {
                WlanRegisterNotification(
                    self.handle,
                    WLAN_NOTIFICATION_SOURCE_NONE,
                    0,
                    None,
                    null_mut(),
                    null(),
                    null_mut(),
                );
            }

            WlanCloseHandle(self.handle, null());
            drop(Box::from_raw(
                self.callback_context.cast::<Sender<ScanNotification>>(),
            ));
        }
    }
}

fn same_guid(left: &windows_sys::core::GUID, right: &windows_sys::core::GUID) -> bool {
    left.data1 == right.data1
        && left.data2 == right.data2
        && left.data3 == right.data3
        && left.data4 == right.data4
}

fn is_physical_interface(guid: &windows_sys::core::GUID) -> Result<bool, String> {
    let mut table: *mut MIB_IF_TABLE2 = null_mut();
    let status = unsafe { GetIfTable2(&mut table) };

    if status != 0 {
        return Err(format!("Could not inspect network adapters (error {status})."));
    }

    if table.is_null() {
        return Ok(false);
    }

    let table_ref = unsafe { &*table };
    let rows = unsafe {
        std::slice::from_raw_parts(table_ref.Table.as_ptr(), table_ref.NumEntries as usize)
    };

    let physical = rows.iter().any(|row: &MIB_IF_ROW2| {
        same_guid(&row.InterfaceGuid, guid)
            && row.InterfaceAndOperStatusFlags._bitfield & 0x01 != 0
    });

    unsafe { FreeMibTable(table.cast()) };

    Ok(physical)
}

fn wide_string(value: &[u16]) -> String {
    let length = value.iter().position(|character| *character == 0).unwrap_or(value.len());
    String::from_utf16_lossy(&value[..length])
}

pub(super) fn scan_once(
    on_request: &mut impl FnMut(),
) -> Result<ScanResult, String> {
    WlanSession::open()?.scan(on_request)
}
