-- Sqlite doesn't support schemas, so we use prefixes:
-- cfg_ for configuration tables
-- telem_ for telemetry tables
-- snap_ for snapshot tables

PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;
 
-- Immutable metadata values
CREATE TABLE cfg_meta_values (
    id INTEGER PRIMARY KEY,
    hash BLOB NOT NULL UNIQUE,
    data TEXT NOT NULL, -- JSON representation
    created_at INTEGER NOT NULL DEFAULT (unixepoch())
) STRICT;

CREATE TRIGGER prevent_cfg_meta_values_delete
BEFORE DELETE ON cfg_meta_values
BEGIN
    SELECT RAISE(ABORT, 'Metadata is immutable.');
END;

-- Measurement types dictionary
CREATE TABLE cfg_measurement_types (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE, -- e.g., 'Metric', 'Indicator', 'Status'
    description TEXT
) STRICT;

-- Seed Measurement Types
INSERT INTO cfg_measurement_types (id, name, description) VALUES 
(0, 'Metric', '1D numerical values'),
(1, 'Indicator', 'Boolean state (read-only)'),
(2, 'Flag', 'Boolean state'),
(3, 'Status', 'Categorical labels/enums'),
(4, 'Vector', 'Vector data'),
(5, 'Identity', 'Unique identifiers - reserved'),
(6, 'DateTime', 'Timestamps and date-time values - reserved'),
(7, 'Duration', 'Time intervals - reserved');

-- units of measurement dictionary
CREATE TABLE cfg_units (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    unit        TEXT    NOT NULL UNIQUE, -- e.g., 'Celsius', 'Percent'
    name        TEXT,                    -- e.g., 'Celsius', 'Percentage'
    symbol      TEXT,                    -- e.g., '°C', '%'
    description TEXT
) STRICT;

-- seed units of measurement
INSERT INTO cfg_units (unit, name, symbol, description) VALUES 
('Celsius', 'Celsius', '°C', 'Celsius degrees'),
('Percent', 'Percent', '%', 'Percentage value'),
('Pa', 'Pascal', 'Pa', 'Pressure in Pascals'),
('W', 'Watt', 'W', 'Power in Watts'),
('V', 'Volt', 'V', 'Voltage in Volts'),
('mV', 'Millivolt', 'V', 'Voltage in millivolts'),
('A', 'Ampere', 'A', 'Electric current in Amperes'),
('Ohm', 'Ohm', 'Ω', 'Electrical resistance in Ohms'),
('Ah', 'Ampere-hour', 'Ah', 'Electric charge in Ampere-hours'),
('m', 'Meter', 'm', 'Length in meters'),
('s', 'Second', 's', 'Time in seconds'),
('Hz', 'Hertz', 'Hz', 'Frequency in Hertz'),
('m/s', 'Meter per second', 'm/s', 'Speed in meters per second'),
('lqi', 'Link quality index', 'lqi', 'ZigBee signal strength'),
('ppm', 'Parts per milion', 'ppm', 'Concentration'),
('Lux', 'Lux', 'lx', 'Illuminance in Lux');

CREATE TABLE cfg_metrics (
    id INTEGER PRIMARY KEY,    
    name TEXT NOT NULL UNIQUE, -- e.g., 'Temperature', 'BatteryLevel'
    unit_id INTEGER,
    metric_metavalue_id INTEGER,
    measurement_type_id INTEGER NOT NULL,
    FOREIGN KEY (unit_id) REFERENCES cfg_units (id),
    FOREIGN KEY (metric_metavalue_id) REFERENCES cfg_meta_values (id),
    FOREIGN KEY (measurement_type_id) REFERENCES cfg_measurement_types (id)
) STRICT;

CREATE TABLE cfg_device_types (
    id INTEGER PRIMARY KEY,
    vendor TEXT NOT NULL,
    name TEXT NOT NULL,
    definition TEXT, -- JSON structure of capabilities
    base_metavalue_id INTEGER,
    model_id TEXT UNIQUE,             -- Z2M model identifier, e.g. "WSDCGQ11LM"
    FOREIGN KEY (base_metavalue_id) REFERENCES cfg_meta_values (id)
) STRICT;

CREATE TABLE cfg_devices (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    device_type_id INTEGER,           -- nullable: NULL = quarantine (unidentified device)
    device_metavalue_id INTEGER NOT NULL,
    device_address TEXT UNIQUE,       -- Z2M ieee_address
    is_active INTEGER NOT NULL DEFAULT 1,
    FOREIGN KEY (device_type_id) REFERENCES cfg_device_types (id),
    FOREIGN KEY (device_metavalue_id) REFERENCES cfg_meta_values (id)
) STRICT;

CREATE TABLE cfg_sensors (
    id INTEGER PRIMARY KEY,
    device_id INTEGER NOT NULL,
    metric_id INTEGER NOT NULL,
    key TEXT NOT NULL,
    sensor_name TEXT,                 -- human-readable name
    sensor_metavalue_id INTEGER,
    effective_metavalue_id INTEGER NOT NULL,
    FOREIGN KEY (device_id) REFERENCES cfg_devices (id),
    FOREIGN KEY (metric_id) REFERENCES cfg_metrics (id),
    FOREIGN KEY (sensor_metavalue_id) REFERENCES cfg_meta_values (id),
    FOREIGN KEY (effective_metavalue_id) REFERENCES cfg_meta_values (id),
    UNIQUE(device_id, key)
) STRICT;

-- telem_ schema

-- main telemetry storage
CREATE TABLE telem_measurements (
    id INTEGER PRIMARY KEY,
    tick_ts INTEGER NOT NULL, -- system tick unix epoch time stamp
    reading_ts INTEGER NOT NULL, -- actual reading time stamp
    sensor_id INTEGER NOT NULL, -- References cfg_sensors.id or cfg_indicators.id
    meta_value_id INTEGER NOT NULL,
    measurement_type_id INTEGER NOT NULL, -- Linked to cfg_measurement_types.id
    val_int REAL, -- Also stores metrics
    val_bool INTEGER, -- SQLite boolean (0/1)
    val_str TEXT, -- Status and Identity
    val_vec TEXT, -- JSON vector data
    FOREIGN KEY (meta_value_id) REFERENCES cfg_meta_values (id),
    FOREIGN KEY (sensor_id) REFERENCES cfg_sensors (id),
    FOREIGN KEY (measurement_type_id) REFERENCES cfg_measurement_types (id)
) STRICT;

CREATE INDEX idx_telem_sensor_tick ON telem_measurements (sensor_id, tick_ts DESC);

CREATE INDEX idx_telem_tick ON telem_measurements (tick_ts);

-- snap_ schema
-- main persistence storage
CREATE TABLE snap_instants (
    tick_ts INTEGER PRIMARY KEY,
    data TEXT NOT NULL -- JSON payload of the full system state
) STRICT;


-- telemetry view with enriched context for API queries
CREATE VIEW telem_v_telemetry AS
SELECT
    tm.tick_ts,
    tm.reading_ts,
    tm.sensor_id,
    cs.sensor_name,
    cd.id AS device_id,
    cd.name AS device_name,
    cm.name AS metric_name,
    cu.symbol AS unit_symbol,
    mv.data AS tags_json,
    tm.val_int,
    tm.val_bool,
    tm.val_str,
    tm.val_vec
FROM telem_measurements tm
JOIN cfg_sensors cs ON cs.id = tm.sensor_id
JOIN cfg_devices cd ON cd.id = cs.device_id
JOIN cfg_metrics cm ON cm.id = cs.metric_id
LEFT JOIN cfg_units cu ON cu.id = cm.unit_id
LEFT JOIN cfg_meta_values mv ON mv.id = cs.effective_metavalue_id;