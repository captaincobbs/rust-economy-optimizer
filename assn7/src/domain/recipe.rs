use crate::domain::Inventory;

#[derive(Debug, Clone, PartialEq)]
pub struct Recipe {
    pub inputs: Inventory,
    pub outputs: Inventory,
}
