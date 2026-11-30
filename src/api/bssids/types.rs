use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct Bssid {
    pub mac: String,
    pub ssid: String,
    pub band: String,
    pub frequency: u32,
}

/// Validates a colon-separated six-octet MAC address and returns its uppercase form.
pub fn normalize_mac(mac: &str) -> Option<String> {
    let octets: Vec<&str> = mac.split(':').collect();

    if octets.len() != 6
        || octets.iter().any(|octet| {
            octet.len() != 2 || !octet.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
    {
        return None;
    }

    Some(mac.to_ascii_uppercase())
}
