use crate::action::{Action, execute_action};
use crate::domain::Economy;
use crate::error::EconomyError;
use crate::evaluation::evaluate;
use crate::simulation::advance;

pub trait Optimizer {
    fn recommend(&self, economy: &Economy) -> Result<Vec<Recommendation>, EconomyError>;
}

#[derive(Debug, Clone)]
pub struct Recommendation {
    pub action: Action,
    pub predicted_deficit: f64,
    pub improvement: f64,
}

pub struct GreedyOptimizer {
    pub lookahead_ticks: u64,
}

impl Optimizer for GreedyOptimizer {
    fn recommend(&self, economy: &Economy) -> Result<Vec<Recommendation>, EconomyError> {
        let mut baseline = economy.snapshot();
        advance(&mut baseline, self.lookahead_ticks)?;
        let baseline_deficit = evaluate(&baseline)?;

        let mut recommendations = Vec::new();

        for action in candidate_actions(economy)? {
            let mut projected = economy.snapshot();
            match execute_action(&mut projected, &action) {
                Ok(()) => {}
                Err(
                    EconomyError::InvalidArgument(_) | EconomyError::InsufficientResources { .. },
                ) => continue,
                Err(error) => return Err(error),
            }
            advance(&mut projected, self.lookahead_ticks)?;

            let predicted_deficit = evaluate(&projected)?;
            let improvement = baseline_deficit - predicted_deficit;

            if improvement > 0.0 {
                recommendations.push(Recommendation {
                    action,
                    predicted_deficit,
                    improvement,
                });
            }
        }

        recommendations.sort_by(|left, right| right.improvement.total_cmp(&left.improvement));
        Ok(recommendations)
    }
}

fn candidate_actions(economy: &Economy) -> Result<Vec<Action>, EconomyError> {
    let mut actions = Vec::new();
    let multiplier = economy.research_effects().purchase_multiplier;
    let mut producers: Vec<_> = economy.producers.iter().collect();
    producers.sort_by_key(|(identifier, _)| *identifier);

    for (identifier, producer) in producers {
        if producer.state.owned < u32::MAX
            && economy
                .inventory
                .contains(&producer.definition.purchase_cost.scaled(multiplier)?)
        {
            actions.push(Action::PurchaseProducer {
                producer: identifier.clone(),
                count: 1,
            });
        }

        if producer.state.inactive() > 0 {
            actions.push(Action::ActivateProducer {
                producer: identifier.clone(),
                count: 1,
            });
        }

        if producer.state.active > 0 {
            actions.push(Action::DeactivateProducer {
                producer: identifier.clone(),
                count: 1,
            });
        }
    }

    let mut research: Vec<_> = economy.research.iter().collect();
    research.sort_by_key(|(identifier, _)| *identifier);
    for (identifier, project) in research {
        if !project.completed && economy.inventory.contains(&project.cost) {
            actions.push(Action::Research {
                research: identifier.clone(),
            });
        }
    }

    Ok(actions)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::parse_economy;
    use crate::domain::Quantity;

    fn example_economy() -> Economy {
        parse_economy(include_str!("../configs/example.json")).unwrap()
    }

    #[test]
    fn ranks_beneficial_actions() {
        let economy = example_economy();
        let optimizer = GreedyOptimizer {
            lookahead_ticks: economy.lookahead_ticks,
        };
        let recommendations = optimizer.recommend(&economy).unwrap();

        assert_eq!(
            recommendations[0].action,
            Action::PurchaseProducer {
                producer: "farm".into(),
                count: 1,
            }
        );
        assert!(
            recommendations
                .iter()
                .all(|recommendation| recommendation.improvement > 0.0)
        );
        assert!(
            recommendations
                .windows(2)
                .all(|pair| pair[0].improvement >= pair[1].improvement)
        );
        assert_eq!(recommendations.len(), 2);
    }

    #[test]
    fn excludes_unaffordable_actions() {
        let mut economy = example_economy();
        economy.inventory.set("gold".into(), Quantity::ZERO);
        let optimizer = GreedyOptimizer { lookahead_ticks: 3 };

        assert!(optimizer.recommend(&economy).unwrap().is_empty());
    }

    #[test]
    fn does_not_modify_the_economy() {
        let economy = example_economy();
        let original = economy.clone();
        GreedyOptimizer { lookahead_ticks: 3 }
            .recommend(&economy)
            .unwrap();
        assert_eq!(economy, original);
    }

    #[test]
    fn recommends_activation_when_it_improves_goals() {
        let mut economy = example_economy();
        economy.producers.get_mut("farm").unwrap().state.active = 0;
        let recommendations = GreedyOptimizer { lookahead_ticks: 3 }
            .recommend(&economy)
            .unwrap();

        assert!(
            recommendations
                .iter()
                .any(|recommendation| recommendation.action
                    == Action::ActivateProducer {
                        producer: "farm".into(),
                        count: 1
                    })
        );
    }

    #[test]
    fn recommends_deactivation_when_it_improves_goals() {
        let mut economy = example_economy();
        let state = &mut economy.producers.get_mut("sawmill").unwrap().state;
        state.owned = 1;
        state.active = 1;
        let recommendations = GreedyOptimizer { lookahead_ticks: 3 }
            .recommend(&economy)
            .unwrap();

        assert!(
            recommendations
                .iter()
                .any(|recommendation| recommendation.action
                    == Action::DeactivateProducer {
                        producer: "sawmill".into(),
                        count: 1
                    })
        );
    }

    #[test]
    fn no_goals_produce_no_recommendations() {
        let mut economy = example_economy();
        economy.goals.clear();

        assert!(
            GreedyOptimizer { lookahead_ticks: 3 }
                .recommend(&economy)
                .unwrap()
                .is_empty()
        );
    }
}
