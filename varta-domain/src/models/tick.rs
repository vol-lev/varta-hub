use std::fmt;

use serde::{Deserialize, Serialize};

use crate::error::{DomainError, DomainResult};

/// 2026-01-01T00:00:00Z in milliseconds since Unix epoch.
pub const VARTA_EPOCH_MILLIS: u64 = 1_767_225_600_000;

/// Absolute tick offset from [`VARTA_EPOCH_MILLIS`].
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub struct TickId(u64);

impl TickId {
    pub fn new(value: u64) -> Self {
        Self(value)
    }

    pub fn from_unix_millis(millis: u64) -> DomainResult<Self> {
        millis
            .checked_sub(VARTA_EPOCH_MILLIS)
            .map(Self)
            .ok_or_else(|| {
                DomainError::Validation(format!(
                    "unix millis {millis} is before Varta epoch ({VARTA_EPOCH_MILLIS})"
                ))
            })
    }

    pub fn value(&self) -> u64 {
        self.0
    }

    pub fn to_unix_millis(&self) -> u64 {
        VARTA_EPOCH_MILLIS + self.0
    }
}

impl fmt::Display for TickId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "tick#{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_and_value_roundtrip() {
        let t = TickId::new(42);
        assert_eq!(t.value(), 42);
    }

    #[test]
    fn from_unix_millis_valid() {
        let millis = VARTA_EPOCH_MILLIS + 1000;
        let t = TickId::from_unix_millis(millis).unwrap();
        assert_eq!(t.value(), 1000);
        assert_eq!(t.to_unix_millis(), millis);
    }

    #[test]
    fn from_unix_millis_before_epoch_fails() {
        assert!(TickId::from_unix_millis(VARTA_EPOCH_MILLIS - 1).is_err());
    }

    #[test]
    fn default_is_zero() {
        assert_eq!(TickId::default().value(), 0);
    }

    #[test]
    fn display() {
        assert_eq!(TickId::new(99).to_string(), "tick#99");
    }
}
