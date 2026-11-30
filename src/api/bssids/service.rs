use sqlx::{Sqlite, Transaction};

use super::types::Bssid;

/// Inserts a BSSID assigned to an access point.
///
/// Returns `Ok(false)` when a BSSID with the same MAC address already exists,
/// comparing MAC addresses case-insensitively.
pub async fn insert_bssid(
    tx: &mut Transaction<'_, Sqlite>,
    bssid: &Bssid,
    ap_id: &str,
) -> Result<bool, sqlx::Error> {
    let existing = sqlx::query_scalar::<_, String>(
        "SELECT mac FROM bssids WHERE mac = ? COLLATE NOCASE",
    )
    .bind(&bssid.mac)
    .fetch_optional(&mut **tx)
    .await?;

    if existing.is_some() {
        return Ok(false);
    }

    sqlx::query(
        r#"
        INSERT INTO bssids (mac, ssid, band, frequency, access_point_id)
        VALUES (?, ?, ?, ?, ?)
        "#,
    )
    .bind(&bssid.mac)
    .bind(&bssid.ssid)
    .bind(&bssid.band)
    .bind(bssid.frequency)
    .bind(ap_id)
    .execute(&mut **tx)
    .await?;

    Ok(true)
}

/// Inserts or updates a BSSID and assigns it to an access point.
///
/// An existing BSSID is located case-insensitively and updated in place,
/// preserving compatibility with records created before MAC normalization.
pub async fn assign_bssid(
    tx: &mut Transaction<'_, Sqlite>,
    bssid: &Bssid,
    ap_id: &str,
) -> Result<(), sqlx::Error> {
    let existing = sqlx::query_scalar::<_, String>(
        "SELECT mac FROM bssids WHERE mac = ? COLLATE NOCASE",
    )
    .bind(&bssid.mac)
    .fetch_optional(&mut **tx)
    .await?;

    if let Some(existing) = existing {
        sqlx::query(
            r#"
            UPDATE bssids
            SET mac = ?, ssid = ?, band = ?, frequency = ?, access_point_id = ?
            WHERE mac = ?
            "#,
        )
        .bind(&bssid.mac)
        .bind(&bssid.ssid)
        .bind(&bssid.band)
        .bind(bssid.frequency)
        .bind(ap_id)
        .bind(existing)
        .execute(&mut **tx)
        .await?;
    } else {
        sqlx::query(
            r#"
            INSERT INTO bssids (mac, ssid, band, frequency, access_point_id)
            VALUES (?, ?, ?, ?, ?)
            "#,
        )
        .bind(&bssid.mac)
        .bind(&bssid.ssid)
        .bind(&bssid.band)
        .bind(bssid.frequency)
        .bind(ap_id)
        .execute(&mut **tx)
        .await?;
    }

    Ok(())
}
