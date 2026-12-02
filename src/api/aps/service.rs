//! Database operations shared by access-point endpoints.

use sqlx::{Sqlite, Transaction};

use crate::api::{aps::types::AccessPointResponse, bssids::types::Bssid, types::Position};

/// Retrieves an access point, including its associated BSSIDs.
///
/// Returns `None` if the access point does not exist.
/// Loads an access point and all BSSIDs currently assigned to it.
///
/// Returns no resource when the ID does not exist. Both queries use the
/// caller's transaction so the returned representation shares one snapshot.
///
/// # Errors
///
/// Returns the SQLx error if either database query fails.
pub async fn get_access_point(
    tx: &mut Transaction<'_, Sqlite>,
    id: &str,
) -> Result<Option<AccessPointResponse>, sqlx::Error> {
    let Some(ap) = sqlx::query!(
        r#"
        SELECT
            id,
            name,
            description,
            floor_id,
            position_x AS "position_x: f32",
            position_y AS "position_y: f32"
        FROM access_points
        WHERE id = ?
        "#,
        id
    )
    .fetch_optional(&mut **tx)
    .await?
    else {
        return Ok(None);
    };

    let bssids = sqlx::query_as!(
        Bssid,
        r#"
        SELECT
            mac,
            ssid,
            band,
            frequency AS "frequency: u32"
        FROM bssids
        WHERE access_point_id = ?
        ORDER BY mac
        "#,
        id
    )
    .fetch_all(&mut **tx)
    .await?;

    let position = ap
        .position_x
        .zip(ap.position_y)
        .map(|(x, y)| Position { x, y });

    Ok(Some(AccessPointResponse {
        id: ap.id,
        name: ap.name,
        description: ap.description,
        floor_id: ap.floor_id,
        position,
        bssids,
    }))
}

/// Deletes an access point and either unlinks or deletes its BSSIDs.
///
/// Returns `None` if the access point does not exist. BSSID deletion and AP
/// deletion use the caller's transaction so callers can combine this
/// operation atomically with other database changes.
///
/// # Errors
///
/// Returns the SQLx error if either deletion fails.
pub async fn delete_access_point(
    tx: &mut Transaction<'_, Sqlite>,
    id: &str,
    delete_bssids: bool,
) -> Result<Option<String>, sqlx::Error> {
    if delete_bssids {
        sqlx::query!(
            r#"
            DELETE FROM bssids
            WHERE access_point_id = ?
            "#,
            id
        )
        .execute(&mut **tx)
        .await?;
    }

    let result = sqlx::query!(
        r#"
        DELETE FROM access_points
        WHERE id = ?
        RETURNING id
        "#,
        id
    )
    .fetch_optional(&mut **tx)
    .await?;

    Ok(result.map(|row| row.id))
}
