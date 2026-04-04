# Zigbee Home Automation Devices Overview
Some selected devices from the list 
https://www.zigbee2mqtt.io/supported-devices/

---

## 1. SONOFF SNZB-02P
### Exposes
- `temperature`: Current temperature in °C.
- `humidity`: Current relative humidity in %.
- `battery`: Remaining battery percentage.
- `voltage`: Battery voltage in mV.

### Data sample
```json
{
  "battery": 100,
  "humidity": 45.2,
  "linkquality": 110,
  "temperature": 21.5,
  "voltage": 3000
}
```

---

## 2. Aqara W100 (Climate Sensor with LCD)
### Exposes
- `temperature`: Current temperature in °C.
- `humidity`: Current relative humidity in %.
- `battery`: Battery percentage.

### Data sample
```json
{
  "battery": 95,
  "humidity": 42.1,
  "linkquality": 85,
  "temperature": 22.8
}
```

---

## 3. Heiman HS1CG-E (Methane Gas Sensor)
### Exposes
- `gas`: Binary (true/false) gas detection status.
- `tamper`: Indicates if the device casing is opened.

### Data sample
```json
{
  "gas": false,
  "tamper": false,
  "linkquality": 90
}
```

---

## 4. Nous E9 (LPG/Propane-Butane Gas Sensor)
### Exposes
- `gas`: Binary detection for combustible gases.
- `preheat`: Status of the sensor warm-up phase.

### Data sample
```json
{
  "gas": false,
  "preheat": false,
  "linkquality": 85
}
```

---

## 5. Heiman HS1CA-E (Carbon Monoxide Detector)
### Exposes
- `carbon_monoxide`: Binary detection state.
- `carbon_monoxide_value`: Concentration in Parts Per Million (PPM).
- `battery`: Remaining power percentage.

### Data sample
```json
{
  "battery": 100,
  "carbon_monoxide": false,
  "carbon_monoxide_value": 0,
  "linkquality": 105
}
```

---

## 6. Heiman HS1SA-E (Smoke Detector)
### Exposes
- `smoke`: Binary smoke alarm status.
- `battery_low`: Alert for low battery power.

### Data sample
```json
{
  "smoke": false,
  "battery_low": false,
  "linkquality": 95
}
```

---

## 7. Develco/Frient SMSZB-120 (Smoke & Siren)
### Exposes
- `smoke`: Binary smoke detection.
- `temperature`: Integrated ambient temperature.
- `alarm`: Commands to start/stop the internal siren.

### Data sample
```json
{
  "smoke": false,
  "temperature": 23.5,
  "battery": 100,
  "linkquality": 120
}
```

---

## 8. Tongou TO-Q-SA1-63 (DIN Rail Electrical Protector)
### Exposes
- `state`: Remote control ON/OFF.
- `voltage`: Real-time mains voltage (V).
- `current`: Amperage (A).
- `power`: Active power (W).
- `event`: Notifications for over-voltage or under-voltage trips.

### Data sample
```json
{
  "state": "ON",
  "voltage": 235,
  "current": 4.5,
  "power": 1057,
  "energy": 156.4,
  "event": "normal"
}
```

---

## 9. Aqara SJCGQ11LM (Water Leak Detector)
### Exposes
- `water_leak`: Binary leak detection.
- `battery`: Remaining battery percentage.

### Data sample
```json
{
  "water_leak": false,
  "battery": 100,
  "linkquality": 102
}
```

---

## 10. SONOFF SNZB-05P (Water Leak Sensor)
### Exposes
- `water_leak`: Binary leak detection.
- `battery_low`: Low voltage warning.

### Data sample
```json
{
  "water_leak": false,
  "battery_low": false,
  "linkquality": 88
}
```

---

## 11. Zemismart SPM-01 (Single Channel DIN Energy Meter)
### Exposes
- `voltage`: Current voltage.
- `power`: Instantaneous power consumption.
- `energy`: Cumulative kWh.

### Data sample
```json
{
  "voltage": 230,
  "power": 2200,
  "energy": 42.5,
  "current": 9.5
}
```

---

## 12. SONOFF ZBMini-L2 (Switch - No Neutral Required)
### Exposes
- `state`: Light circuit ON/OFF status.
- `power_on_behavior`: Configures state after power restoration.

### Data sample
```json
{
  "state": "OFF",
  "linkquality": 70
}
```

---

## 13. Aqara T1 Single Switch Module (With Neutral & Energy)
### Exposes
- `state`: ON/OFF status.
- `power`: Active load monitoring.
- `energy`: Total energy consumed.

### Data sample
```json
{
  "state": "ON",
  "power": 25.4,
  "energy": 1.2
}
```

---

## 14. Aqara Smart Plug (ZNCZ12LM - Power Outage Monitor)
### Exposes
- `state`: Relay status.
- `voltage`: Used to detect Grid vs EcoFlow transitions (0V = Outage).
- `power`: Real-time load.

### Data sample (During Power Outage)
```json
{
  "state": "OFF",
  "voltage": 0,
  "power": 0,
  "linkquality": 0
}
```

---

## 15. Moes ZBT-TRV-01 (Radiator Thermostat)
### Exposes
- `local_temperature`: Sensor reading at the radiator.
- `current_heating_setpoint`: Target set temperature.
- `system_mode`: Operation mode (heat, auto, off).

### Data sample
```json
{
  "local_temperature": 19.5,
  "current_heating_setpoint": 21.0,
  "system_mode": "heat",
  "battery": 80
}
```

---

## 16. Danfoss Ally (Premium Radiator TRV)
### Exposes
- `local_temperature`: High-precision room temperature.
- `occupied_heating_setpoint`: Target comfort temperature.
- `pi_heating_demand`: Valve opening percentage (0-100%).

### Data sample
```json
{
  "local_temperature": 21.2,
  "occupied_heating_setpoint": 22.0,
  "pi_heating_demand": 45
}
```

---

## 17. Aqara H1 Wall Switch (Light Control)
### Exposes
- `state`: Manual or remote ON/OFF.
- `action`: Triggers for single, double, or hold clicks (for scenes).

### Data sample
```json
{
  "state": "OFF",
  "action": "single_left",
  "linkquality": 110
}
```

---

## 18. Tuya 4-gang Scene Switch (Wireless Control)
### Exposes
- `action`: Specific button click identifiers (1_single, 2_double, etc.).
- `battery`: Battery life.

### Data sample
```json
{
  "action": "1_double",
  "battery": 100,
  "linkquality": 95
}
```

---

## 19. Aqara Presence Sensor FP2 (mmWave Human Presence)
### Exposes
- `presence`: Binary detection (works while standing still).
- `illuminance`: Ambient light level in Lux.

### Data sample
```json
{
  "presence": true,
  "illuminance": 320,
  "linkquality": 110
}
```

---

## 20. SONOFF SNZB-04P (Door/Window Contact Sensor)
### Exposes
- `contact`: Binary (true = closed, false = open).
- `battery`: Power status.

### Data sample
```json
{
  "contact": true,
  "battery": 100,
  "linkquality": 105
}
```

## Moes ZC-HM Carbon Monoxide Alarm
The Moes ZC-HM is a dedicated Zigbee Carbon Monoxide (CO) alarm. It is a battery-powered safety device (typically using 2xAA batteries) that provides both local audible/visual alerts and high-fidelity telemetry to Zigbee2MQTT. It is particularly valuable for your setup because it reports real-time CO concentration in PPM, allowing for granular historical logging.

## Exposes
- `carbon_monoxide`: Binary (true/false) indicating if CO is detected.
- `co`: Numeric value representing the measured CO concentration in **ppm**.
- `self_test_result`: Enum indicating the status of the device's internal health check (`checking`, `success`, `failure`, `others`).
- `battery`: Remaining battery percentage (0-100%).
- `silence`: Binary (settable) used to remotely hush the alarm siren.
- `linkquality`: Signal strength of the Zigbee connection.

## Data sample
```json
{
  "battery": 98,
  "carbon_monoxide": false,
  "co": 0,
  "linkquality": 102,
  "self_test_result": "success",
  "silence": false
}