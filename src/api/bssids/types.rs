use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct Bssid {
    pub mac: String,
    pub ssid: String,
    pub band: String,
    pub frequency: u32,
}
