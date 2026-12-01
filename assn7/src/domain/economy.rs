use serde::Deserialize;
use std::collections::HashMap;

use crate::domain::{
    Consumer, ConsumerId, Inventory, Producer, ProducerId, Research, ResearchEffects, Resource,
    ResourceGoal, ResourceId,
};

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
    #[serde(default)]
    pub goals: Vec<ResourceGoal>,
    #[serde(default)]
    pub lookahead_ticks: u64,
    #[serde(default)]
    pub research: HashMap<String, Research>,
}

impl Economy {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn research_effects(&self) -> ResearchEffects {
        let mut completed: Vec<_> = self
            .research
            .iter()
            .filter(|(_, research)| research.completed)
            .collect();
        completed.sort_by_key(|(identifier, _)| *identifier);
        completed
            .iter()
            .fold(ResearchEffects::default(), |effects, (_, research)| {
                effects.combine(research.effects)
            })
    }

    pub fn snapshot(&self) -> Self {
        self.clone()
    }
}
