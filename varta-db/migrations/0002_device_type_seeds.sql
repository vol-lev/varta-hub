-- Seed cfg_metrics

INSERT INTO cfg_metrics (id, name, unit, measurement_type_id) VALUES
(1,  'Temperature',       'Celsius', 0),
(2,  'Humidity',          'Percent', 0),
(3,  'Battery',           'Percent', 0),
(4,  'Linkquality',       'lqi',     0),
(5,  'SoilMoisture',      'Percent', 0),
(6,  'Dry',               NULL,      2),
(7,  'WaterLeak',         NULL,      2),
(8,  'BatteryLow',        NULL,      2),
(9,  'CarbonMonoxide',    NULL,      2),
(10, 'CO',                'ppm',     0),
(11, 'MoesSelfTestResult',NULL,      3),
(12, 'Silence',           NULL,      2),
(13, 'Voltage',           'mV',      0);

-- Seed cfg_device_types

-- CS-201Z: dry, temperature, humidity, soil_moisture, battery, linkquality
INSERT INTO cfg_device_types (id, vendor, name, model_id, definition) VALUES (
    1, 'COOLO', 'CS-201Z Soil Moisture Sensor', 'CS-201Z',
    '[{"key":"dry","metric":{"id":6,"name":"Dry","unit":null,"measurementTypeId":"Flag","metadata":null}},{"key":"temperature","metric":{"id":1,"name":"Temperature","unit":"Celsius","measurementTypeId":"Metric","metadata":null}},{"key":"humidity","metric":{"id":2,"name":"Humidity","unit":"Percent","measurementTypeId":"Metric","metadata":null}},{"key":"soil_moisture","metric":{"id":5,"name":"SoilMoisture","unit":"Percent","measurementTypeId":"Metric","metadata":null}},{"key":"battery","metric":{"id":3,"name":"Battery","unit":"Percent","measurementTypeId":"Metric","metadata":null}},{"key":"linkquality","metric":{"id":4,"name":"Linkquality","unit":"lqi","measurementTypeId":"Metric","metadata":null}}]'
);

-- ZC-HM: carbon_monoxide, co, self_test_result (+ values tag), battery, silence, linkquality
INSERT INTO cfg_device_types (id, vendor, name, model_id, definition) VALUES (
    2, 'Moes', 'ZC-HM CO Alarm', 'ZC-HM',
    '[{"key":"carbon_monoxide","metric":{"id":9,"name":"CarbonMonoxide","unit":null,"measurementTypeId":"Flag","metadata":null}},{"key":"co","metric":{"id":10,"name":"CO","unit":"ppm","measurementTypeId":"Metric","metadata":null}},{"key":"self_test_result","metric":{"id":11,"name":"MoesSelfTestResult","unit":null,"measurementTypeId":"Status","metadata":null},"tags":{"values":"checking|success|failure|others"}},{"key":"battery","metric":{"id":3,"name":"Battery","unit":"Percent","measurementTypeId":"Metric","metadata":null}},{"key":"silence","metric":{"id":12,"name":"Silence","unit":null,"measurementTypeId":"Flag","metadata":null}},{"key":"linkquality","metric":{"id":4,"name":"Linkquality","unit":"lqi","measurementTypeId":"Metric","metadata":null}}]'
);

-- TS0201: temperature, humidity, battery, voltage, linkquality
INSERT INTO cfg_device_types (id, vendor, name, model_id, definition) VALUES (
    3, 'Tuya', 'TS0201 Temp & Humidity Sensor', 'TS0201',
    '[{"key":"temperature","metric":{"id":1,"name":"Temperature","unit":"Celsius","measurementTypeId":"Metric","metadata":null}},{"key":"humidity","metric":{"id":2,"name":"Humidity","unit":"Percent","measurementTypeId":"Metric","metadata":null}},{"key":"battery","metric":{"id":3,"name":"Battery","unit":"Percent","measurementTypeId":"Metric","metadata":null}},{"key":"voltage","metric":{"id":13,"name":"Voltage","unit":"mV","measurementTypeId":"Metric","metadata":null}},{"key":"linkquality","metric":{"id":4,"name":"Linkquality","unit":"lqi","measurementTypeId":"Metric","metadata":null}}]'
);

-- SNZB-05P: water_leak, battery_low, battery, linkquality
INSERT INTO cfg_device_types (id, vendor, name, model_id, definition) VALUES (
    4, 'SONOFF', 'SNZB-05P Water Sensor', 'SNZB-05P',
    '[{"key":"water_leak","metric":{"id":7,"name":"WaterLeak","unit":null,"measurementTypeId":"Flag","metadata":null}},{"key":"battery_low","metric":{"id":8,"name":"BatteryLow","unit":null,"measurementTypeId":"Flag","metadata":null}},{"key":"battery","metric":{"id":3,"name":"Battery","unit":"Percent","measurementTypeId":"Metric","metadata":null}},{"key":"linkquality","metric":{"id":4,"name":"Linkquality","unit":"lqi","measurementTypeId":"Metric","metadata":null}}]'
);
