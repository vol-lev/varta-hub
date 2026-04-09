-- Seed cfg_metrics
INSERT INTO
    cfg_metrics (id, name, unit_id, measurement_type_id)
VALUES
    (1, 'Temperature', 1, 0),
    (2, 'Humidity', 2, 0),
    (3, 'Battery', 2, 0),
    (4, 'Linkquality', 14, 0),
    (5, 'SoilMoisture', 2, 0),
    (6, 'Dry', NULL, 2),
    (7, 'WaterLeak', NULL, 2),
    (8, 'BatteryLow', NULL, 2),
    (9, 'CarbonMonoxide', NULL, 2),
    (10, 'CO', 15, 0),
    (11, 'MoesSelfTestResult', NULL, 3),
    (12, 'Silence', NULL, 2),
    (13, 'Voltage', 6, 0);

-- Seed cfg_device_types
-- CS-201Z: dry, temperature, humidity, soil_moisture, battery, linkquality
INSERT INTO
    cfg_device_types (id, vendor, name, model_id, definition)
VALUES
    (
        1,
        'COOLO',
        'CS-201Z Soil Moisture Sensor',
        'CS-201Z',
        '[{"key":"dry","metric":{"id":6,"name":"Dry","unitId":null,"measurementTypeId":"Flag","metadata":null}},{"key":"temperature","metric":{"id":1,"name":"Temperature","unitId":1,"measurementTypeId":"Metric","metadata":null}},{"key":"humidity","metric":{"id":2,"name":"Humidity","unitId":2,"measurementTypeId":"Metric","metadata":null}},{"key":"soil_moisture","metric":{"id":5,"name":"SoilMoisture","unitId":2,"measurementTypeId":"Metric","metadata":null}},{"key":"battery","metric":{"id":3,"name":"Battery","unitId":2,"measurementTypeId":"Metric","metadata":null}},{"key":"linkquality","metric":{"id":4,"name":"Linkquality","unitId":14,"measurementTypeId":"Metric","metadata":null}}]'
    );

-- ZC-HM: carbon_monoxide, co, self_test_result (+ values tag), battery, silence, linkquality
INSERT INTO
    cfg_device_types (id, vendor, name, model_id, definition)
VALUES
    (
        2,
        'Moes',
        'ZC-HM CO Alarm',
        'ZC-HM',
        '[{"key":"carbon_monoxide","metric":{"id":9,"name":"CarbonMonoxide","unitId":null,"measurementTypeId":"Flag","metadata":null}},{"key":"co","metric":{"id":10,"name":"CO","unitId":15,"measurementTypeId":"Metric","metadata":null}},{"key":"self_test_result","metric":{"id":11,"name":"MoesSelfTestResult","unitId":null,"measurementTypeId":"Status","metadata":null},"tags":{"values":"checking|success|failure|others"}},{"key":"battery","metric":{"id":3,"name":"Battery","unitId":2,"measurementTypeId":"Metric","metadata":null}},{"key":"silence","metric":{"id":12,"name":"Silence","unitId":null,"measurementTypeId":"Flag","metadata":null}},{"key":"linkquality","metric":{"id":4,"name":"Linkquality","unitId":14,"measurementTypeId":"Metric","metadata":null}}]'
    );

-- TS0201: temperature, humidity, battery, voltage, linkquality
INSERT INTO
    cfg_device_types (id, vendor, name, model_id, definition)
VALUES
    (
        3,
        'Tuya',
        'TS0201 Temp & Humidity Sensor',
        'TS0201',
        '[{"key":"temperature","metric":{"id":1,"name":"Temperature","unitId":1,"measurementTypeId":"Metric","metadata":null}},{"key":"humidity","metric":{"id":2,"name":"Humidity","unitId":2,"measurementTypeId":"Metric","metadata":null}},{"key":"battery","metric":{"id":3,"name":"Battery","unitId":2,"measurementTypeId":"Metric","metadata":null}},{"key":"voltage","metric":{"id":13,"name":"Voltage","unitId":6,"measurementTypeId":"Metric","metadata":null}},{"key":"linkquality","metric":{"id":4,"name":"Linkquality","unitId":14,"measurementTypeId":"Metric","metadata":null}}]'
    );

-- SNZB-05P: water_leak, battery_low, battery, linkquality
INSERT INTO
    cfg_device_types (id, vendor, name, model_id, definition)
VALUES
    (
        4,
        'SONOFF',
        'SNZB-05P Water Sensor',
        'SNZB-05P',
        '[{"key":"water_leak","metric":{"id":7,"name":"WaterLeak","unitId":null,"measurementTypeId":"Flag","metadata":null}},{"key":"battery_low","metric":{"id":8,"name":"BatteryLow","unitId":null,"measurementTypeId":"Flag","metadata":null}},{"key":"battery","metric":{"id":3,"name":"Battery","unitId":2,"measurementTypeId":"Metric","metadata":null}},{"key":"linkquality","metric":{"id":4,"name":"Linkquality","unitId":14,"measurementTypeId":"Metric","metadata":null}}]'
    );
