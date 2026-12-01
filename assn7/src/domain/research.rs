use serde::Deserialize;

use crate::domain::{Inventory, Requirements};

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Research {
    pub name: String,
    #[serde(default)]
    pub cost: Inventory,
    #[serde(default)]
    pub completed: bool,
    #[serde(default)]
    pub effects: ResearchEffects,
    #[serde(default)]
    pub requirements: Requirements,
    #[serde(default)]
    pub resource_output_multipliers: Inventory,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(default)]
pub struct ResearchEffects {
    pub output_multiplier: f64,
    pub input_multiplier: f64,
    pub demand_multiplier: f64,
    pub purchase_multiplier: f64,
}

impl Default for ResearchEffects {
    fn default() -> Self {
        Self {
            output_multiplier: 1.0,
            input_multiplier: 1.0,
            demand_multiplier: 1.0,
            purchase_multiplier: 1.0,
        }
    }
}

impl ResearchEffects {
    pub fn combine(self, other: Self) -> Self {
        Self {
            output_multiplier: self.output_multiplier * other.output_multiplier,
            input_multiplier: self.input_multiplier * other.input_multiplier,
            demand_multiplier: self.demand_multiplier * other.demand_multiplier,
            purchase_multiplier: self.purchase_multiplier * other.purchase_multiplier,
        }
    }
}
