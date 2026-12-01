use serde::Deserialize;
use std::collections::HashMap;

use crate::domain::{Consumer, ConsumerId, Inventory, Producer, ProducerId, Resource, ResourceId};

pub type SimulationTime = u64;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Economy {
    pub resources: HashMap<ResourceId, Resource>,
    #[serde(default)]
    pub inventory: Inventory,
    #[serde(default)]
    pub producers: HashMap<ProducerId, Producer>,
    #[serde(default)]
    pub consumers: HashMap<ConsumerId, Consumer>,
    #[serde(default)]
    pub time: SimulationTime,
}

impl Economy {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn snapshot(&self) -> Self {
        self.clone()
    }
}
