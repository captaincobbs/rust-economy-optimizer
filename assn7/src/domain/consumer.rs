use crate::domain::Inventory;

pub type ConsumerId = String;

#[derive(Debug, Clone, PartialEq)]
pub struct ConsumerDefinition {
    pub id: ConsumerId,
    pub name: String,
    pub description: Option<String>,
    pub demand: Inventory,
    pub priority: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsumerState {
    pub count: u32,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Consumer {
    pub definition: ConsumerDefinition,
    pub state: ConsumerState,
}
