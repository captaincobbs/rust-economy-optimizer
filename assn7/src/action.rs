use crate::domain::{Economy, ProducerId};
use crate::error::EconomyError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    PurchaseProducer { producer: ProducerId, count: u32 },
    ActivateProducer { producer: ProducerId, count: u32 },
    DeactivateProducer { producer: ProducerId, count: u32 },
    Research { research: String },
}

pub fn execute_action(economy: &mut Economy, action: &Action) -> Result<(), EconomyError> {
    let (identifier, count) = match action {
        Action::Research { research } => return complete_research(economy, research),
        Action::PurchaseProducer { producer, count }
        | Action::ActivateProducer { producer, count }
        | Action::DeactivateProducer { producer, count } => (producer, *count),
    };

    if count == 0 {
        return Err(EconomyError::InvalidArgument(
            "Count must be positive".into(),
        ));
    }

    let producer = economy
        .producers
        .get(identifier)
        .ok_or_else(|| EconomyError::UnknownProducer(identifier.clone()))?;
    let definition = &producer.definition;
    let mut state = producer.state.clone();
    let mut inventory = economy.inventory.clone();
    let reservation = definition.activation_cost.scaled(f64::from(count))?;

    match action {
        Action::Research { .. } => unreachable!("Research handled above"),
        Action::PurchaseProducer { .. } => {
            if !definition.requirements.met(economy) {
                return Err(EconomyError::InvalidArgument(format!(
                    "Requirements not met: {identifier}"
                )));
            }
            let owned = state.owned.checked_add(count).ok_or_else(|| {
                EconomyError::InvalidArgument("Producer count exceeds maximum".into())
            })?;
            if definition.purchase_limit.is_some_and(|limit| owned > limit) {
                return Err(EconomyError::InvalidArgument(format!(
                    "Purchase limit reached: {identifier}"
                )));
            }
            let cost = definition
                .purchase_cost
                .scaled(f64::from(count) * economy.research_effects().purchase_multiplier)?;
            inventory.withdraw(&cost)?;
            inventory.withdraw(&reservation)?;
            inventory.deposit(&definition.purchase_grants.scaled(f64::from(count))?)?;
            state.owned = owned;
            state.active += count;
        }
        Action::ActivateProducer { .. } => {
            if count > state.inactive() {
                return Err(EconomyError::InvalidArgument(format!(
                    "Not enough inactive {identifier} producers"
                )));
            }
            inventory.withdraw(&reservation)?;
            state.active += count;
        }
        Action::DeactivateProducer { .. } => {
            if count > state.active {
                return Err(EconomyError::InvalidArgument(format!(
                    "Not enough active {identifier} producers"
                )));
            }
            inventory.deposit(&reservation)?;
            state.active -= count;
        }
    }

    economy.inventory = inventory;
    economy
        .producers
        .get_mut(identifier)
        .expect("Producer exists")
        .state = state;
    Ok(())
}

fn complete_research(economy: &mut Economy, identifier: &str) -> Result<(), EconomyError> {
    let research = economy
        .research
        .get(identifier)
        .ok_or_else(|| EconomyError::InvalidArgument(format!("Unknown research: {identifier}")))?;

    if research.completed {
        return Err(EconomyError::InvalidArgument(format!(
            "Research already completed: {identifier}"
        )));
    }
    if !research.requirements.met(economy) {
        return Err(EconomyError::InvalidArgument(format!(
            "Requirements not met: {identifier}"
        )));
    }

    economy.inventory.withdraw(&research.cost)?;
    economy
        .research
        .get_mut(identifier)
        .expect("Research exists")
        .completed = true;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::parse_economy;

    fn example_economy() -> Economy {
        parse_economy(include_str!("../configs/example.json")).unwrap()
    }

    #[test]
    fn purchases_producers() {
        let mut economy = example_economy();

        execute_action(
            &mut economy,
            &Action::PurchaseProducer {
                producer: "lumber_camp".into(),
                count: 2,
            },
        )
        .unwrap();

        let state = &economy.producers["lumber_camp"].state;
        assert_eq!(state.owned, 3);
        assert_eq!(state.active, 3);
        assert_eq!(economy.inventory.get("wood").value(), 30.0);
        assert_eq!(economy.inventory.get("gold").value(), 70.0);
    }

    #[test]
    fn rejects_unaffordable_purchase() {
        let mut economy = example_economy();
        let original = economy.clone();

        let result = execute_action(
            &mut economy,
            &Action::PurchaseProducer {
                producer: "lumber_camp".into(),
                count: 10,
            },
        );

        assert!(matches!(
            result,
            Err(EconomyError::InsufficientResources { .. })
        ));
        assert_eq!(economy, original);
    }

    #[test]
    fn activates_inactive_producers() {
        let mut economy = example_economy();
        economy
            .producers
            .get_mut("lumber_camp")
            .unwrap()
            .state
            .active = 0;

        execute_action(
            &mut economy,
            &Action::ActivateProducer {
                producer: "lumber_camp".into(),
                count: 1,
            },
        )
        .unwrap();

        assert_eq!(economy.producers["lumber_camp"].state.active, 1);
    }

    #[test]
    fn deactivates_producers_without_removing_them() {
        let mut economy = example_economy();

        execute_action(
            &mut economy,
            &Action::DeactivateProducer {
                producer: "lumber_camp".into(),
                count: 1,
            },
        )
        .unwrap();

        let state = &economy.producers["lumber_camp"].state;
        assert_eq!(state.owned, 1);
        assert_eq!(state.active, 0);
    }

    #[test]
    fn rejects_activation_beyond_owned_count() {
        let mut economy = example_economy();
        let original = economy.clone();

        assert!(
            execute_action(
                &mut economy,
                &Action::ActivateProducer {
                    producer: "lumber_camp".into(),
                    count: 1,
                }
            )
            .is_err()
        );

        assert_eq!(economy, original);
    }
}
