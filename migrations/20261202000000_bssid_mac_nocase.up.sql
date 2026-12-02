-- Make BSSID MAC comparisons and uniqueness checks case-insensitive.
-- Rebuild the table because SQLite does not support changing a column collation in place.

CREATE TABLE bssids_new (
    mac TEXT COLLATE NOCASE PRIMARY KEY NOT NULL,
    ssid TEXT NOT NULL,
    band TEXT NOT NULL,
    frequency INTEGER NOT NULL CHECK (frequency >= 0),

    access_point_id TEXT REFERENCES access_points(id)
        ON DELETE SET NULL
);

INSERT INTO bssids_new (mac, ssid, band, frequency, access_point_id)
SELECT mac, ssid, band, frequency, access_point_id
FROM bssids;

DROP TABLE bssids;
ALTER TABLE bssids_new RENAME TO bssids;

CREATE INDEX idx_bssids_access_point_id
    ON bssids(access_point_id);
