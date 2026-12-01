use std::fs;
use std::path::Path;

use crate::domain::{Economy, Inventory};
use crate::error::EconomyError;

pub fn load_economy(path: impl AsRef<Path>) -> Result<Economy, EconomyError> {
    let contents = fs::read_to_string(path)
        .map_err(|error| EconomyError::ConfigurationRead(error.to_string()))?;

    parse_economy(&contents)
}

pub fn parse_economy(contents: &str) -> Result<Economy, EconomyError> {
    let economy: Economy = serde_json::from_str(contents)
        .map_err(|error| EconomyError::ConfigurationParse(error.to_string()))?;

    validate_economy(&economy)?;
    Ok(economy)
}

fn validate_economy(economy: &Economy) -> Result<(), EconomyError> {
    validate_inventory(economy, &economy.inventory)?;

    for research in economy.research.values() {
        validate_inventory(economy, &research.cost)?;
        validate_inventory(economy, &research.resource_output_multipliers)?;
        validate_requirements(economy, &research.requirements)?;
        let effects = research.effects;
        for multiplier in [
            effects.output_multiplier,
            effects.input_multiplier,
            effects.demand_multiplier,
            effects.purchase_multiplier,
        ] {
            crate::domain::Quantity::new(multiplier)?;
        }
    }

    for goal in &economy.goals {
        if !economy.resources.contains_key(&goal.resource) {
            return Err(EconomyError::UnknownResource(goal.resource.clone()));
        }
    }

    for (identifier, resource) in &economy.resources {
        if identifier != &resource.id {
            return Err(EconomyError::InvalidDefinition(format!(
                "Mismatched resource identifier: {identifier}"
            )));
        }
    }

    for (identifier, producer) in &economy.producers {
        if identifier != &producer.definition.id {
            return Err(EconomyError::InvalidDefinition(format!(
                "Mismatched producer identifier: {identifier}"
            )));
        }

        if producer.state.active > producer.state.owned {
            return Err(EconomyError::InvalidDefinition(format!(
                "{identifier} has more active producers than owned"
            )));
        }

        validate_inventory(economy, &producer.definition.purchase_cost)?;
        validate_inventory(economy, &producer.definition.purchase_grants)?;
        validate_inventory(economy, &producer.definition.activation_cost)?;
        validate_requirements(economy, &producer.definition.requirements)?;
        if producer
            .definition
            .purchase_limit
            .is_some_and(|limit| producer.state.owned > limit)
        {
            return Err(EconomyError::InvalidDefinition(format!(
                "Purchase limit exceeded: {identifier}"
            )));
        }
        validate_inventory(economy, &producer.definition.recipe.inputs)?;
        validate_inventory(economy, &producer.definition.recipe.outputs)?;
    }

    for (identifier, consumer) in &economy.consumers {
        if identifier != &consumer.definition.id {
            return Err(EconomyError::InvalidDefinition(format!(
                "Mismatched consumer identifier: {identifier}"
            )));
        }

        validate_inventory(economy, &consumer.definition.demand)?;
    }

    Ok(())
}

fn validate_requirements(
    economy: &Economy,
    requirements: &crate::domain::Requirements,
) -> Result<(), EconomyError> {
    for identifier in requirements.producers.keys() {
        if !economy.producers.contains_key(identifier) {
            return Err(EconomyError::UnknownProducer(identifier.clone()));
        }
    }
    for identifier in &requirements.research {
        if !economy.research.contains_key(identifier) {
            return Err(EconomyError::InvalidDefinition(format!(
                "Unknown research: {identifier}"
            )));
        }
    }
    Ok(())
}

fn validate_inventory(economy: &Economy, inventory: &Inventory) -> Result<(), EconomyError> {
    for (resource, _) in inventory.iter() {
        if !economy.resources.contains_key(resource) {
            return Err(EconomyError::UnknownResource(resource.clone()));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_valid_configuration() {
        let economy = parse_economy(
            r#"{
            "resources": {"wood": {"id": "wood", "name": "Wood", "unit": "logs"}},
            "inventory": {"wood": 10}
        }"#,
        )
        .unwrap();

        assert_eq!(economy.resources.len(), 1);
        assert_eq!(economy.inventory.get("wood").value(), 10.0);
    }

    #[test]
    fn rejects_unknown_resource() {
        assert!(matches!(
            parse_economy(r#"{"resources": {}, "inventory": {"wood": 10}}"#),
            Err(EconomyError::UnknownResource(_))
        ));
    }

    #[test]
    fn rejects_negative_quantity() {
        assert!(
            parse_economy(
                r#"{
            "resources": {"wood": {"id": "wood", "name": "Wood", "unit": "logs"}},
            "inventory": {"wood": -10}
        }"#
            )
            .is_err()
        );
    }
}
