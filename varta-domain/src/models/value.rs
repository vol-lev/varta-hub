use std::fmt;

use serde::{Deserialize, Serialize};

/// Declares which kind of data a channel carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ValueType {
    Metric,
    Indicator,
    Status,
    Vector,
}

/// A concrete channel value with its type tag.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum ChannelValue {
    Metric(f64),
    Indicator(bool),
    Status(String),
    Vector(Vec<f64>),
}

impl ChannelValue {
    pub fn as_metric(&self) -> Option<f64> {
        match self {
            Self::Metric(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_indicator(&self) -> Option<bool> {
        match self {
            Self::Indicator(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_status(&self) -> Option<&str> {
        match self {
            Self::Status(v) => Some(v),
            _ => None,
        }
    }

    pub fn as_vector(&self) -> Option<&[f64]> {
        match self {
            Self::Vector(v) => Some(v),
            _ => None,
        }
    }
}

/// Physical or logical unit for metric channels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Unit {
    Celsius,
    Percent,
    Volts,
    Millivolts,
    Amps,
    Watts,
    Kwh,
    Lux,
    Ppm,
    Dbm,
    Hectopascal,
}

impl fmt::Display for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Celsius => "°C",
            Self::Percent => "%",
            Self::Volts => "V",
            Self::Millivolts => "mV",
            Self::Amps => "A",
            Self::Watts => "W",
            Self::Kwh => "kWh",
            Self::Lux => "lx",
            Self::Ppm => "ppm",
            Self::Dbm => "dBm",
            Self::Hectopascal => "hPa",
        };
        write!(f, "{label}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channel_value_accessors() {
        assert_eq!(ChannelValue::Metric(1.5).as_metric(), Some(1.5));
        assert_eq!(ChannelValue::Metric(1.5).as_indicator(), None);

        assert_eq!(ChannelValue::Indicator(true).as_indicator(), Some(true));
        assert_eq!(ChannelValue::Indicator(true).as_metric(), None);

        let s = ChannelValue::Status("on".into());
        assert_eq!(s.as_status(), Some("on"));
        assert_eq!(s.as_vector(), None);

        let v = ChannelValue::Vector(vec![1.0, 2.0]);
        assert_eq!(v.as_vector(), Some([1.0, 2.0].as_slice()));
        assert_eq!(v.as_status(), None);
    }

    #[test]
    fn unit_display() {
        assert_eq!(Unit::Celsius.to_string(), "°C");
        assert_eq!(Unit::Percent.to_string(), "%");
        assert_eq!(Unit::Volts.to_string(), "V");
        assert_eq!(Unit::Millivolts.to_string(), "mV");
        assert_eq!(Unit::Amps.to_string(), "A");
        assert_eq!(Unit::Watts.to_string(), "W");
        assert_eq!(Unit::Kwh.to_string(), "kWh");
        assert_eq!(Unit::Lux.to_string(), "lx");
        assert_eq!(Unit::Ppm.to_string(), "ppm");
        assert_eq!(Unit::Dbm.to_string(), "dBm");
        assert_eq!(Unit::Hectopascal.to_string(), "hPa");
    }
}
