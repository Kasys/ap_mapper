//! Types shared by multiple API resources.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Two-dimensional position relative to a floor-plan image.
///
/// Coordinates are normalized by the image dimensions: `(0, 0)` is the
/// top-left corner and `(1, 1)` is the bottom-right corner. The x-axis
/// increases to the right and the y-axis increases downward. Values outside
/// the `[0, 1]` range are valid and position an access point beyond the image.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema)]
pub struct Position {
    /// Horizontal coordinate relative to the image width; values outside `[0, 1]` are allowed.
    pub x: f32,
    /// Vertical coordinate relative to the image height; values outside `[0, 1]` are allowed.
    pub y: f32,
}
