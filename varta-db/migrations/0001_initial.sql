CREATE TABLE IF NOT EXISTS devices (
    id          TEXT PRIMARY KEY NOT NULL,
    name        TEXT NOT NULL,
    device_type TEXT NOT NULL,
    created_at  TEXT NOT NULL
);
