use serde::Serialize;
use utoipa::ToSchema;

use crate::api::{bssids::types::Bssid, types::Position};

#[derive(Debug, Serialize, ToSchema)]
pub struct AccessPointResponse {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub floor_id: Option<String>,
    pub position: Option<Position>,
    pub bssids: Vec<Bssid>,
}
