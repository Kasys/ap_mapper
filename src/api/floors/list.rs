use axum::Json;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub struct FloorsResponse {
    pub floors: Vec<FloorListItem>,
}

#[derive(Serialize, ToSchema)]
pub struct FloorListItem {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub level: i32,
    pub ap_count: usize,
    pub floor_plan_url: Option<String>,
}

#[utoipa::path(
    get,
    path = "",
    tag = "Floors",
    summary = "List floors",
    description = "Returns all registered floors, including their \
                   basic details, floor plan URL and number of \
                   associated access points.",
    responses(
        (status = 200, description = "List of floors", body = FloorsResponse)
    )
)]
pub async fn list_floors() -> Json<FloorsResponse> {
    todo!()
}
