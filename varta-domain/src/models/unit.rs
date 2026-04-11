use serde::{Deserialize, Serialize};

use super::metric::UnitKey;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Unit {
    unit: UnitKey,
    name: Option<String>,
    symbol: Option<String>,
    description: Option<String>,
}

impl Unit {
    pub fn new(
        unit: UnitKey,
        name: Option<String>,
        symbol: Option<String>,
        description: Option<String>,
    ) -> Self {
        Unit {
            unit,
            name,
            symbol,
            description,
        }
    }

    pub fn unit(&self) -> &UnitKey {
        &self.unit
    }

    pub fn name(&self) -> &str {
        self.name.as_deref().unwrap_or(self.unit.as_ref())
    }

    pub fn symbol(&self) -> &str {
        self.symbol.as_deref().unwrap_or(self.unit.as_ref())
    }

    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }
}
