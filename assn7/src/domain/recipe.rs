use crate::domain::Inventory;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Recipe {
    #[serde(default)]
    pub inputs: Inventory,
    pub outputs: Inventory,
}
