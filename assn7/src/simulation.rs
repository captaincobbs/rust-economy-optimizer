use crate::domain::{Economy, Inventory};
use crate::error::EconomyError;

pub fn tick(economy: &mut Economy) -> Result<(), EconomyError> {
    let time = economy
        .time
        .checked_add(1)
        .ok_or_else(|| EconomyError::InvalidArgument("Simulation time exceeds maximum".into()))?;
    let mut inventory = economy.inventory.clone();
    let effects = economy.research_effects();

    let mut producers: Vec<_> = economy.producers.iter().collect();
    producers.sort_by_key(|(identifier, _)| *identifier);

    for (_, producer) in producers {
        let recipe = &producer.definition.recipe;
        let inputs = recipe.inputs.scaled(effects.input_multiplier)?;
        let count = affordable_count(&inventory, &inputs, producer.state.active);

        if count == 0 {
            continue;
        }

        inventory.withdraw(&inputs.scaled(f64::from(count))?)?;
        for (resource, quantity) in recipe.outputs.iter() {
            let multiplier = f64::from(count)
                * effects.output_multiplier
                * economy.resource_output_multiplier(resource);
            inventory.add(resource, quantity.checked_mul(multiplier)?)?;
        }
    }

    let mut consumers: Vec<_> = economy.consumers.iter().collect();
    consumers.sort_by(|(left_id, left), (right_id, right)| {
        right
            .definition
            .priority
            .cmp(&left.definition.priority)
            .then_with(|| left_id.cmp(right_id))
    });

    for (_, consumer) in consumers {
        if !consumer.state.active {
            continue;
        }

        let demand = consumer
            .definition
            .demand
            .scaled(effects.demand_multiplier)?;
        let count = affordable_count(&inventory, &demand, consumer.state.count);
        inventory.withdraw(&demand.scaled(f64::from(count))?)?;
    }

    economy.inventory = inventory;
    economy.time = time;
    Ok(())
}

pub fn advance(economy: &mut Economy, ticks: u64) -> Result<(), EconomyError> {
    for _ in 0..ticks {
        tick(economy)?;
    }

    Ok(())
}

fn affordable_count(inventory: &Inventory, required: &Inventory, maximum: u32) -> u32 {
    required
        .iter()
        .filter(|(_, quantity)| !quantity.is_zero())
        .map(|(resource, quantity)| {
            (inventory.get(resource).value() / quantity.value()).floor() as u32
        })
        .fold(maximum, u32::min)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::parse_economy;
    use crate::domain::Quantity;

    fn example_economy() -> Economy {
        parse_economy(include_str!("../configs/example.json")).unwrap()
    }

    fn set_producer_count(economy: &mut Economy, identifier: &str, count: u32) {
        let state = &mut economy.producers.get_mut(identifier).unwrap().state;
        state.owned = count;
        state.active = count;
    }

    #[test]
    fn producers_generate_resources() {
        let mut economy = example_economy();
        economy.consumers.clear();

        tick(&mut economy).unwrap();

        assert_eq!(economy.inventory.get("wood").value(), 55.0);
        assert_eq!(economy.inventory.get("food").value(), 28.0);
        assert_eq!(economy.time, 1);
    }

    #[test]
    fn producers_consume_recipe_inputs() {
        let mut economy = example_economy();
        set_producer_count(&mut economy, "sawmill", 2);

        tick(&mut economy).unwrap();

        assert_eq!(economy.inventory.get("wood").value(), 51.0);
        assert_eq!(economy.inventory.get("planks").value(), 10.0);
    }

    #[test]
    fn producers_operate_at_reduced_capacity() {
        let mut economy = example_economy();
        set_producer_count(&mut economy, "lumber_camp", 0);
        set_producer_count(&mut economy, "sawmill", 5);
        economy
            .inventory
            .set("wood".into(), Quantity::new(7.0).unwrap());

        tick(&mut economy).unwrap();

        assert_eq!(economy.inventory.get("wood").value(), 1.0);
        assert_eq!(economy.inventory.get("planks").value(), 15.0);
    }

    #[test]
    fn inactive_producers_do_nothing() {
        let mut economy = example_economy();
        economy
            .producers
            .get_mut("lumber_camp")
            .unwrap()
            .state
            .active = 0;

        tick(&mut economy).unwrap();

        assert_eq!(economy.inventory.get("wood").value(), 50.0);
    }

    #[test]
    fn consumers_consume_resources() {
        let mut economy = example_economy();
        economy.producers.clear();

        tick(&mut economy).unwrap();

        assert_eq!(economy.inventory.get("food").value(), 16.0);
    }

    #[test]
    fn higher_priority_consumers_go_first() {
        let mut economy = example_economy();
        economy.producers.clear();
        economy
            .inventory
            .set("food".into(), Quantity::new(4.0).unwrap());

        let mut secondary = economy.consumers["population"].clone();
        secondary.definition.id = "secondary".into();
        secondary.definition.priority = 0;
        secondary
            .definition
            .demand
            .set("gold".into(), Quantity::ONE);
        economy.consumers.insert("secondary".into(), secondary);

        tick(&mut economy).unwrap();

        assert_eq!(economy.inventory.get("food"), Quantity::ZERO);
        assert_eq!(economy.inventory.get("gold").value(), 100.0);
    }

    #[test]
    fn consumers_operate_at_reduced_capacity() {
        let mut economy = example_economy();
        economy.producers.clear();
        economy
            .inventory
            .set("food".into(), Quantity::new(3.0).unwrap());

        tick(&mut economy).unwrap();

        assert_eq!(economy.inventory.get("food").value(), 1.0);
    }

    #[test]
    fn advances_multiple_ticks() {
        let mut economy = example_economy();

        advance(&mut economy, 3).unwrap();

        assert_eq!(economy.time, 3);
        assert_eq!(economy.inventory.get("wood").value(), 65.0);
        assert_eq!(economy.inventory.get("food").value(), 32.0);
    }
}
