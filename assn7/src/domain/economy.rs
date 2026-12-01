use std::collections::HashMap;

use crate::domain::{Consumer, ConsumerId, Inventory, Producer, ProducerId, Resource, ResourceId};

pub type SimulationTime = u64;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Economy {
    pub resources: HashMap<ResourceId, Resource>,
    pub inventory: Inventory,
    pub producers: HashMap<ProducerId, Producer>,
    pub consumers: HashMap<ConsumerId, Consumer>,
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
