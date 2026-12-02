-- Restore the original case-sensitive BSSID MAC collation.

CREATE TABLE bssids_old (
    mac TEXT PRIMARY KEY NOT NULL,
    ssid TEXT NOT NULL,
    band TEXT NOT NULL,
    frequency INTEGER NOT NULL CHECK (frequency >= 0),

    access_point_id TEXT REFERENCES access_points(id)
        ON DELETE SET NULL
);

INSERT INTO bssids_old (mac, ssid, band, frequency, access_point_id)
SELECT mac, ssid, band, frequency, access_point_id
FROM bssids;

DROP TABLE bssids;
ALTER TABLE bssids_old RENAME TO bssids;

CREATE INDEX idx_bssids_access_point_id
    ON bssids(access_point_id);
