//! Types shared by multiple API resources.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Two-dimensional position on a floor plan.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema)]
pub struct Position {
    /// X coordinate in the floor-plan coordinate system.
    pub x: f32,
    /// Y coordinate in the floor-plan coordinate system.
    pub y: f32,
}
