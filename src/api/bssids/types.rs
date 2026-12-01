//! Data types and MAC-address normalization for BSSIDs.
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Wireless interface identifier and its network metadata.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct Bssid {
    /// Six-octet MAC address in colon-separated hexadecimal notation.
    pub mac: String,
    /// Network name broadcast by the interface.
    pub ssid: String,
    /// Wireless band reported for the interface.
    pub band: String,
    /// Operating frequency in megahertz.
    pub frequency: u32,
}

/// Validates a colon-separated six-octet MAC address and returns its uppercase form.
///
/// Returns no value unless the input contains exactly six two-digit
/// hexadecimal octets separated by colons.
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
