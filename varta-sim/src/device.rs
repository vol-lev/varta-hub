pub use varta_domain::zigbee::DeviceType;

use rand::Rng;
use serde_json::{Map, Value};

pub struct SimDevice {
    pub name: String,
    pub device_type: DeviceType,
    pub state: Map<String, Value>,
    pub publish_every_n_ticks: u32,
    pub ticks_since_publish: u32,
    pub flip_probability: f64,
}

impl SimDevice {
    pub fn new(
        name: String,
        device_type: DeviceType,
        publish_every_n_ticks: u32,
        flip_probability: f64,
    ) -> Self {
        let state = device_type.initial_state();
        Self {
            name,
            device_type,
            state,
            publish_every_n_ticks,
            ticks_since_publish: 0,
            flip_probability,
        }
    }
}

// Fields that never drift — battery %, setpoints
const STATIC_FIELDS: &[&str] = &[
    "battery",
    "current_heating_setpoint",
    "occupied_heating_setpoint",
    "linkquality",
];

// Binary boolean fields that can flip on publish
const BINARY_FIELDS: &[&str] = &[
    "gas",
    "tamper",
    "preheat",
    "carbon_monoxide",
    "smoke",
    "water_leak",
    "battery_low",
    "contact",
    "presence",
    "silence",
];

/// Advance simulation by one tick. Returns a JSON payload string when it's time to publish.
pub fn tick(device: &mut SimDevice, rng: &mut impl Rng) -> Option<String> {
    apply_drift(device, rng);

    device.ticks_since_publish += 1;
    if device.ticks_since_publish >= device.publish_every_n_ticks {
        device.ticks_since_publish = 0;
        apply_publish_changes(device, rng);
        Some(serde_json::to_string(&device.state).unwrap_or_default())
    } else {
        None
    }
}

fn apply_drift(device: &mut SimDevice, rng: &mut impl Rng) {
    let is_mains = device.device_type.is_mains_voltage();

    for (key, value) in device.state.iter_mut() {
        if STATIC_FIELDS.contains(&key.as_str()) {
            continue;
        }
        let Some(n) = value.as_f64() else {
            continue;
        };

        let new_val = match key.as_str() {
            "temperature" | "local_temperature" => {
                (n + rng.gen_range(-0.05..0.05)).clamp(-20.0, 50.0)
            }
            "humidity" => (n + rng.gen_range(-0.1..0.1)).clamp(0.0, 100.0),
            "voltage" if is_mains => (n + rng.gen_range(-1.0..1.0)).clamp(200.0, 250.0),
            "voltage" => (n + rng.gen_range(-1.0..1.0)).clamp(2500.0, 3300.0),
            "current" => (n + rng.gen_range(-0.1..0.1)).clamp(0.0, 100.0),
            "power" => (n + rng.gen_range(-5.0..5.0)).clamp(0.0, 15000.0),
            "energy" => n + rng.gen_range(0.0001..0.001),
            "carbon_monoxide_value" | "co" => {
                (n + rng.gen_range(-0.5..0.5)).clamp(0.0, 1000.0)
            }
            "illuminance" => (n + rng.gen_range(-5.0..5.0)).clamp(0.0, 10000.0),
            "pi_heating_demand" => (n + rng.gen_range(-1.0..1.0)).clamp(0.0, 100.0),
            _ => continue,
        };

        let rounded = (new_val * 10.0).round() / 10.0;
        if let Some(num) = serde_json::Number::from_f64(rounded) {
            *value = Value::Number(num);
        }
    }
}

fn apply_publish_changes(device: &mut SimDevice, rng: &mut impl Rng) {
    let flip_prob = device.flip_probability;
    let actions = device.device_type.actions();

    for (key, value) in device.state.iter_mut() {
        match value {
            Value::Bool(b) if BINARY_FIELDS.contains(&key.as_str()) => {
                if rng.gen_bool(flip_prob.min(1.0)) {
                    *b = !*b;
                }
            }
            Value::String(s) if key == "action" => {
                if rng.gen_bool((flip_prob * 2.0).min(1.0)) {
                    let idx = rng.gen_range(0..actions.len());
                    *s = actions[idx].to_string();
                } else {
                    s.clear();
                }
            }
            Value::String(s) if key == "state" => {
                if rng.gen_bool((flip_prob * 0.1).min(1.0)) {
                    *s = if s == "ON" {
                        "OFF".to_string()
                    } else {
                        "ON".to_string()
                    };
                }
            }
            Value::String(s) if key == "system_mode" => {
                if rng.gen_bool((flip_prob * 0.05).min(1.0)) {
                    let modes = ["heat", "auto", "off"];
                    let next = modes
                        .iter()
                        .position(|m| *m == s.as_str())
                        .map(|i| (i + 1) % modes.len())
                        .unwrap_or(0);
                    *s = modes[next].to_string();
                }
            }
            _ => {}
        }
    }
}
