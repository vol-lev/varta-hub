erDiagram
    cfg_meta_values ||--o{ cfg_device_types : "references"
    cfg_meta_values ||--o{ cfg_devices : "references"
    cfg_meta_values ||--o{ cfg_metric : "references"
    cfg_meta_values ||--o{ cfg_sensors : "effective_meta"
    cfg_meta_values ||--o{ telem_measurements : "event_meta"
    
    cfg_measurement_types ||--o{ telem_measurements : "defines"
    
    cfg_device_types ||--o{ cfg_devices : "defines"
    cfg_devices ||--o{ cfg_sensors : "hosts"
    cfg_metric ||--o{ cfg_sensors : "specifies"
    cfg_sensors ||--o{ telem_measurements : "produces"

    cfg_meta_values {
        int id PK
        blob hash UK
        text data "JSON"
        int created_at
    }

    cfg_measurement_types {
        int id PK
        text name UK
        text description
    }

    cfg_device_types {
        int id PK
        text type_key UK
        text definition_json
        int base_metavalue_id FK
    }

    cfg_devices {
        int id PK
        int device_type_id FK
        int device_metavalue_id FK
    }

    cfg_metric {
        int id PK
        text metric_type_key UK
        int metric_metavalue_id FK
    }

    cfg_sensors {
        int id PK
        int device_id FK
        int metric_id FK
        int sensor_metavalue_id FK
        int effective_metavalue_id FK
    }

    telem_measurements {
        int tick_ts
        int reading_ts
        int sensor_id FK
        int meta_value_id FK
        int measurement_type_id FK
        real val_int
        int val_bool
        text val_str
        text val_vec "JSON"
    }

    snap_instants {
        int tick_ts PK
        text data "JSON"
    }