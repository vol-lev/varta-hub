use rand::Rng;
use serde_json::{Map, Value, json};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DeviceType {
    SonoffSnzb02p,
    AqaraW100,
    HeimanHs1cgE,
    NousE9,
    HeimanHs1caE,
    HeimanHs1saE,
    FrientSmszb120,
    TongouToQSa163,
    AqaraSjcgq11lm,
    SonoffSnzb05p,
    ZemismartSpm01,
    SonoffZbminiL2,
    AqaraT1Switch,
    AqaraZncz12lm,
    MoesZbtTrv01,
    DanfossAlly,
    AqaraH1Switch,
    Tuya4gangSwitch,
    AqaraFp2,
    SonoffSnzb04p,
    MoesZcHm,
}

impl DeviceType {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "sonoff-snzb-02p" => Some(Self::SonoffSnzb02p),
            "aqara-w100" => Some(Self::AqaraW100),
            "heiman-hs1cg-e" => Some(Self::HeimanHs1cgE),
            "nous-e9" => Some(Self::NousE9),
            "heiman-hs1ca-e" => Some(Self::HeimanHs1caE),
            "heiman-hs1sa-e" => Some(Self::HeimanHs1saE),
            "frient-smszb-120" => Some(Self::FrientSmszb120),
            "tongou-to-q-sa1-63" => Some(Self::TongouToQSa163),
            "aqara-sjcgq11lm" => Some(Self::AqaraSjcgq11lm),
            "sonoff-snzb-05p" => Some(Self::SonoffSnzb05p),
            "zemismart-spm-01" => Some(Self::ZemismartSpm01),
            "sonoff-zbmini-l2" => Some(Self::SonoffZbminiL2),
            "aqara-t1-switch" => Some(Self::AqaraT1Switch),
            "aqara-zncz12lm" => Some(Self::AqaraZncz12lm),
            "moes-zbt-trv-01" => Some(Self::MoesZbtTrv01),
            "danfoss-ally" => Some(Self::DanfossAlly),
            "aqara-h1-switch" => Some(Self::AqaraH1Switch),
            "tuya-4gang-switch" => Some(Self::Tuya4gangSwitch),
            "aqara-fp2" => Some(Self::AqaraFp2),
            "sonoff-snzb-04p" => Some(Self::SonoffSnzb04p),
            "moes-zc-hm" => Some(Self::MoesZcHm),
            _ => None,
        }
    }

    pub fn is_mains_voltage(&self) -> bool {
        matches!(
            self,
            Self::TongouToQSa163 | Self::ZemismartSpm01 | Self::AqaraZncz12lm
        )
    }

    pub fn actions(&self) -> &'static [&'static str] {
        match self {
            Self::AqaraH1Switch => &[
                "single_left",
                "double_left",
                "hold_left",
                "single_right",
                "double_right",
                "hold_right",
                "",
            ],
            Self::Tuya4gangSwitch => &[
                "1_single", "1_double", "1_hold", "2_single", "2_double", "2_hold",
                "3_single", "3_double", "3_hold", "4_single", "4_double", "4_hold",
                "",
            ],
            _ => &[""],
        }
    }

    pub fn initial_state(&self) -> Map<String, Value> {
        let v = match self {
            Self::SonoffSnzb02p => json!({
                "battery": 100,
                "humidity": 45.2,
                "linkquality": 110,
                "temperature": 21.5,
                "voltage": 3000
            }),
            Self::AqaraW100 => json!({
                "battery": 95,
                "humidity": 42.1,
                "linkquality": 85,
                "temperature": 22.8
            }),
            Self::HeimanHs1cgE => json!({
                "gas": false,
                "tamper": false,
                "linkquality": 90
            }),
            Self::NousE9 => json!({
                "gas": false,
                "preheat": false,
                "linkquality": 85
            }),
            Self::HeimanHs1caE => json!({
                "battery": 100,
                "carbon_monoxide": false,
                "carbon_monoxide_value": 0,
                "linkquality": 105
            }),
            Self::HeimanHs1saE => json!({
                "smoke": false,
                "battery_low": false,
                "linkquality": 95
            }),
            Self::FrientSmszb120 => json!({
                "smoke": false,
                "temperature": 23.5,
                "battery": 100,
                "linkquality": 120
            }),
            Self::TongouToQSa163 => json!({
                "state": "ON",
                "voltage": 235.0,
                "current": 4.5,
                "power": 1057.0,
                "energy": 156.4,
                "event": "normal"
            }),
            Self::AqaraSjcgq11lm => json!({
                "water_leak": false,
                "battery": 100,
                "linkquality": 102
            }),
            Self::SonoffSnzb05p => json!({
                "water_leak": false,
                "battery_low": false,
                "linkquality": 88
            }),
            Self::ZemismartSpm01 => json!({
                "voltage": 230.0,
                "power": 2200.0,
                "energy": 42.5,
                "current": 9.5
            }),
            Self::SonoffZbminiL2 => json!({
                "state": "OFF",
                "linkquality": 70
            }),
            Self::AqaraT1Switch => json!({
                "state": "ON",
                "power": 25.4,
                "energy": 1.2
            }),
            Self::AqaraZncz12lm => json!({
                "state": "OFF",
                "voltage": 230.0,
                "power": 0.0,
                "linkquality": 0
            }),
            Self::MoesZbtTrv01 => json!({
                "local_temperature": 19.5,
                "current_heating_setpoint": 21.0,
                "system_mode": "heat",
                "battery": 80
            }),
            Self::DanfossAlly => json!({
                "local_temperature": 21.2,
                "occupied_heating_setpoint": 22.0,
                "pi_heating_demand": 45.0
            }),
            Self::AqaraH1Switch => json!({
                "state": "OFF",
                "action": "",
                "linkquality": 110
            }),
            Self::Tuya4gangSwitch => json!({
                "action": "",
                "battery": 100,
                "linkquality": 95
            }),
            Self::AqaraFp2 => json!({
                "presence": true,
                "illuminance": 320.0,
                "linkquality": 110
            }),
            Self::SonoffSnzb04p => json!({
                "contact": true,
                "battery": 100,
                "linkquality": 105
            }),
            Self::MoesZcHm => json!({
                "battery": 98,
                "carbon_monoxide": false,
                "co": 0.0,
                "linkquality": 102,
                "self_test_result": "success",
                "silence": false
            }),
        };
        v.as_object().unwrap().clone()
    }
}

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
