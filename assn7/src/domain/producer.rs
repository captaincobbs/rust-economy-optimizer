use crate::domain::{Inventory, Recipe, Requirements};

use serde::Deserialize;

pub type ProducerId = String;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ProducerDefinition {
    pub id: ProducerId,
    pub name: String,
    pub description: Option<String>,
    pub recipe: Recipe,
    #[serde(default)]
    pub purchase_cost: Inventory,
    #[serde(default)]
    pub purchase_grants: Inventory,
    #[serde(default)]
    pub activation_cost: Inventory,
    #[serde(default)]
    pub requirements: Requirements,
    #[serde(default)]
    pub purchase_limit: Option<u32>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct ProducerState {
    pub owned: u32,
    pub active: u32,
}

impl ProducerState {
    pub fn inactive(&self) -> u32 {
        self.owned - self.active
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Producer {
    pub definition: ProducerDefinition,
    #[serde(default)]
    pub state: ProducerState,
}
