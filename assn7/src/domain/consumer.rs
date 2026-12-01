use crate::domain::Inventory;
use serde::Deserialize;

pub type ConsumerId = String;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ConsumerDefinition {
    pub id: ConsumerId,
    pub name: String,
    pub description: Option<String>,
    pub demand: Inventory,
    pub priority: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ConsumerState {
    pub count: u32,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Consumer {
    pub definition: ConsumerDefinition,
    pub state: ConsumerState,
}
