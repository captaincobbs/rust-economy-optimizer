use serde::Deserialize;
use std::collections::HashMap;

use crate::domain::Economy;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Requirements {
    pub producers: HashMap<String, u32>,
    pub research: Vec<String>,
}

impl Requirements {
    pub fn met(&self, economy: &Economy) -> bool {
        self.producers.iter().all(|(identifier, count)| {
            economy
                .producers
                .get(identifier)
                .is_some_and(|producer| producer.state.owned >= *count)
        }) && self.research.iter().all(|identifier| {
            economy
                .research
                .get(identifier)
                .is_some_and(|project| project.completed)
        })
    }
}
