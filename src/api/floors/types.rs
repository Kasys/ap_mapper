use serde::Serialize;
use utoipa::ToSchema;

use crate::api::aps::types::AccessPointSummary;

#[derive(Debug, Serialize, ToSchema)]
pub struct FloorResponse {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub level: i32,
    pub floor_plan_url: Option<String>,
    pub access_points: Vec<AccessPointSummary>,
}
