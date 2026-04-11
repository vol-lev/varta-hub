use nutype::nutype;
use serde::{Deserialize, Serialize};

use super::metric::UnitKey;

#[nutype(derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize))]
pub struct UnitId(i64);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Unit {
    id: UnitId,
    unit: UnitKey,
    name: Option<String>,
    symbol: Option<String>,
    description: Option<String>,
}

impl Unit {
    pub fn new(
        id: UnitId,
        unit: UnitKey,
        name: Option<String>,
        symbol: Option<String>,
        description: Option<String>,
    ) -> Self {
        Unit {
            id,
            unit,
            name,
            symbol,
            description,
        }
    }

    pub fn id(&self) -> UnitId {
        self.id
    }

    pub fn unit(&self) -> &UnitKey {
        &self.unit
    }

    pub fn name(&self) -> &str {
        self.name.as_deref().unwrap_or(self.unit.as_ref())
    }

    pub fn name_opt(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub fn symbol(&self) -> &str {
        self.symbol.as_deref().unwrap_or(self.unit.as_ref())
    }

    pub fn symbol_opt(&self) -> Option<&str> {
        self.symbol.as_deref()
    }

    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }
}
