//! Database operations shared by floor endpoints.

use sqlx::{Sqlite, Transaction};

use crate::api::{aps::types::AccessPointSummary, floors::types::FloorResponse, types::Position};

/// Retrieves a floor and its assigned access points using the caller's transaction.
///
/// Returns `None` when the floor does not exist.
///
/// # Errors
///
/// Returns the SQLx error if either query fails.
pub async fn get_floor(
    tx: &mut Transaction<'_, Sqlite>,
    id: &str,
) -> Result<Option<FloorResponse>, sqlx::Error> {
    let Some(floor) = sqlx::query!(
        r#"
        SELECT
            id,
            name,
            description,
            level as "level: i32",
            floor_plan_url
        FROM floors
        WHERE id = ?
        "#,
        id
    )
    .fetch_optional(&mut **tx)
    .await?
    else {
        return Ok(None);
    };

    let rows = sqlx::query!(
        r#"
        SELECT
            id,
            name,
            description,
            position_x AS "position_x: f32",
            position_y AS "position_y: f32"
        FROM access_points
        WHERE floor_id = ?
        ORDER BY name ASC, id ASC
        "#,
        id
    )
    .fetch_all(&mut **tx)
    .await?;

    let access_points = rows
        .into_iter()
        .map(|row| AccessPointSummary {
            id: row.id,
            name: row.name,
            description: row.description,
            position: row
                .position_x
                .zip(row.position_y)
                .map(|(x, y)| Position { x, y }),
        })
        .collect();

    Ok(Some(FloorResponse {
        id: floor.id,
        name: floor.name,
        description: floor.description,
        level: floor.level,
        floor_plan_url: floor.floor_plan_url,
        access_points,
    }))
}
