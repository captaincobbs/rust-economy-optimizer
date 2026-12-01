use serde::Deserialize;

use crate::domain::{Quantity, ResourceId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GoalKind {
    Quantity,
    ProductionRate,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ResourceGoal {
    pub resource: ResourceId,
    pub kind: GoalKind,
    pub target: Quantity,
    pub priority: Quantity,
}
