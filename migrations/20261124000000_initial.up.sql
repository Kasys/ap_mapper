CREATE TABLE floors (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    description TEXT,
    level INTEGER NOT NULL,
    floor_plan_url TEXT
);

CREATE TABLE access_points (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    description TEXT,

    floor_id TEXT REFERENCES floors(id)
        ON DELETE SET NULL,

    position_x REAL,
    position_y REAL,

    CHECK (
        (position_x IS NULL AND position_y IS NULL)
        OR
        (position_x IS NOT NULL AND position_y IS NOT NULL)
    )
);

CREATE TABLE bssids (
    mac TEXT PRIMARY KEY NOT NULL,
    ssid TEXT NOT NULL,
    band TEXT NOT NULL,
    frequency INTEGER NOT NULL CHECK (frequency >= 0),

    access_point_id TEXT REFERENCES access_points(id)
        ON DELETE SET NULL
);

-- Index foreign keys for efficient lookups.

CREATE INDEX idx_access_points_floor_id
    ON access_points(floor_id);

CREATE INDEX idx_bssids_access_point_id
    ON bssids(access_point_id);