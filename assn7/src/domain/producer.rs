use crate::domain::{Inventory, Recipe};

pub type ProducerId = String;

#[derive(Debug, Clone, PartialEq)]
pub struct ProducerDefinition {
    pub id: ProducerId,
    pub name: String,
    pub description: Option<String>,
    pub recipe: Recipe,
    pub purchase_cost: Inventory,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProducerState {
    pub owned: u32,
    pub active: u32,
}

impl ProducerState {
    pub fn inactive(&self) -> u32 {
        self.owned - self.active
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Producer {
    pub definition: ProducerDefinition,
    pub state: ProducerState,
}
