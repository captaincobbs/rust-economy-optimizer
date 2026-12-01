use serde::Deserialize;
use std::collections::HashMap;

use crate::domain::{Quantity, ResourceId};
use crate::error::EconomyError;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(transparent)]
pub struct Inventory {
    resources: HashMap<ResourceId, Quantity>,
}

impl Inventory {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, resource: &str) -> Quantity {
        self.resources
            .get(resource)
            .copied()
            .unwrap_or(Quantity::ZERO)
    }

    pub fn set(&mut self, resource: ResourceId, quantity: Quantity) {
        if quantity.is_zero() {
            self.resources.remove(&resource);
        } else {
            self.resources.insert(resource, quantity);
        }
    }

    pub fn add(&mut self, resource: &str, quantity: Quantity) -> Result<(), EconomyError> {
        let updated = self.get(resource).checked_add(quantity)?;

        self.set(resource.to_owned(), updated);
        Ok(())
    }

    pub fn remove(&mut self, resource: &str, quantity: Quantity) -> Result<(), EconomyError> {
        let available = self.get(resource);

        if available < quantity {
            return Err(EconomyError::InsufficientResources {
                resource: resource.to_owned(),
                required: quantity.value(),
                available: available.value(),
            });
        }

        self.set(resource.to_owned(), available.checked_sub(quantity)?);

        Ok(())
    }

    pub fn iter(&self) -> impl Iterator<Item = (&ResourceId, &Quantity)> {
        self.resources.iter()
    }

    pub fn is_empty(&self) -> bool {
        self.resources.is_empty()
    }

    pub fn contains(&self, required: &Self) -> bool {
        required
            .iter()
            .all(|(resource, quantity)| self.get(resource) >= *quantity)
    }

    pub fn deposit(&mut self, inventory: &Self) -> Result<(), EconomyError> {
        let mut updated = self.clone();

        for (resource, quantity) in inventory.iter() {
            updated.add(resource, *quantity)?;
        }

        *self = updated;
        Ok(())
    }

    pub fn withdraw(&mut self, inventory: &Self) -> Result<(), EconomyError> {
        let mut updated = self.clone();

        for (resource, quantity) in inventory.iter() {
            updated.remove(resource, *quantity)?;
        }

        *self = updated;
        Ok(())
    }

    pub fn scaled(&self, multiplier: f64) -> Result<Self, EconomyError> {
        Quantity::new(multiplier)?;

        let resources = self
            .iter()
            .map(|(resource, quantity)| Ok((resource.clone(), quantity.checked_mul(multiplier)?)))
            .collect::<Result<HashMap<_, _>, EconomyError>>()?;

        Ok(Self {
            resources: resources
                .into_iter()
                .filter(|(_, quantity)| !quantity.is_zero())
                .collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quantity(value: f64) -> Quantity {
        Quantity::new(value).expect("Valid test quantity")
    }

    #[test]
    fn missing_resource_returns_zero() {
        let inventory = Inventory::new();

        assert_eq!(inventory.get("wood"), Quantity::ZERO);
    }

    #[test]
    fn adds_resources() {
        let mut inventory = Inventory::new();

        inventory.add("wood", quantity(10.0)).unwrap();
        inventory.add("wood", quantity(5.0)).unwrap();

        assert_eq!(inventory.get("wood"), quantity(15.0));
    }

    #[test]
    fn removes_resources() {
        let mut inventory = Inventory::new();

        inventory.add("wood", quantity(10.0)).unwrap();
        inventory.remove("wood", quantity(4.0)).unwrap();

        assert_eq!(inventory.get("wood"), quantity(6.0));
    }

    #[test]
    fn rejects_insufficient_resources() {
        let mut inventory = Inventory::new();

        inventory.add("wood", quantity(5.0)).unwrap();

        assert!(inventory.remove("wood", quantity(10.0)).is_err());
        assert_eq!(inventory.get("wood"), quantity(5.0));
    }

    #[test]
    fn withdrawal_is_atomic() {
        let mut inventory = Inventory::new();

        inventory.add("wood", quantity(10.0)).unwrap();

        let mut required = Inventory::new();

        required.add("wood", quantity(5.0)).unwrap();
        required.add("stone", quantity(5.0)).unwrap();

        assert!(inventory.withdraw(&required).is_err());

        assert_eq!(inventory.get("wood"), quantity(10.0));
        assert_eq!(inventory.get("stone"), Quantity::ZERO);
    }

    #[test]
    fn scales_resources() {
        let mut inventory = Inventory::new();

        inventory.add("wood", quantity(5.0)).unwrap();
        inventory.add("stone", quantity(10.0)).unwrap();

        let scaled = inventory.scaled(2.0).unwrap();

        assert_eq!(scaled.get("wood"), quantity(10.0));
        assert_eq!(scaled.get("stone"), quantity(20.0));
    }
}
