use std::collections::{HashMap, HashSet};

use serde::Deserialize;

use crate::domain::Economy;
use crate::error::EconomyError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Position {
    pub row: usize,
    pub column: usize,
}

#[derive(Debug, Clone)]
pub struct Board {
    rows: usize,
    columns: usize,
    placements: HashMap<Position, String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(transparent)]
pub struct AdjacencyRules(HashMap<String, HashMap<String, f64>>);

impl AdjacencyRules {
    pub fn multiplier_at(&self, board: &Board, position: Position) -> Option<f64> {
        let entity = board.entity_at(position)?;
        let Some(modifiers) = self.0.get(entity) else {
            return Some(1.0);
        };

        let adjustment: f64 = board
            .neighbors(position)
            .filter_map(|neighbor| board.entity_at(neighbor))
            .filter_map(|neighbor| modifiers.get(neighbor))
            .sum();

        Some((1.0 + adjustment).max(0.0))
    }
}

impl Board {
    pub fn new(rows: usize, columns: usize) -> Result<Self, EconomyError> {
        if rows == 0 || columns == 0 {
            return Err(EconomyError::InvalidArgument(
                "Board dimensions must be positive".into(),
            ));
        }

        Ok(Self {
            rows,
            columns,
            placements: HashMap::new(),
        })
    }

    pub fn place(&mut self, position: Position, entity: String) -> Result<(), EconomyError> {
        if !self.contains(position) {
            return Err(EconomyError::InvalidArgument(format!(
                "Position is outside the board: {position:?}"
            )));
        }

        match self.placements.entry(position) {
            std::collections::hash_map::Entry::Vacant(cell) => {
                cell.insert(entity);
                Ok(())
            }
            std::collections::hash_map::Entry::Occupied(_) => Err(EconomyError::InvalidArgument(
                format!("Position is occupied: {position:?}"),
            )),
        }
    }

    pub fn entity_at(&self, position: Position) -> Option<&str> {
        self.placements.get(&position).map(String::as_str)
    }

    pub fn empty_positions(&self) -> impl Iterator<Item = Position> {
        (0..self.rows)
            .flat_map(|row| (0..self.columns).map(move |column| Position { row, column }))
            .filter(|position| self.entity_at(*position).is_none())
    }

    pub fn neighbors(&self, position: Position) -> impl Iterator<Item = Position> {
        let Position { row, column } = position;
        let above = row.checked_sub(1).map(|row| Position { row, column });
        let below = row.checked_add(1).map(|row| Position { row, column });
        let left = column.checked_sub(1).map(|column| Position { row, column });
        let right = column.checked_add(1).map(|column| Position { row, column });

        [above, below, left, right]
            .into_iter()
            .flatten()
            .filter(move |neighbor| self.contains(position) && self.contains(*neighbor))
    }

    fn contains(&self, position: Position) -> bool {
        position.row < self.rows && position.column < self.columns
    }
}

pub fn project_layout(
    economy: &Economy,
    spatial_entities: &[&str],
    board: &Board,
    rules: &AdjacencyRules,
) -> Result<Economy, EconomyError> {
    let spatial_entities: HashSet<_> = spatial_entities.iter().copied().collect();
    let mut projected = economy.snapshot();

    for identifier in &spatial_entities {
        match (
            projected.producers.remove(*identifier),
            projected.consumers.remove(*identifier),
        ) {
            (Some(_), None) | (None, Some(_)) => {}
            _ => {
                return Err(EconomyError::InvalidDefinition(format!(
                    "Expected one producer or consumer template for spatial entity: {identifier}"
                )));
            }
        }
    }

    for (&position, identifier) in &board.placements {
        if !spatial_entities.contains(identifier.as_str()) {
            return Err(EconomyError::InvalidArgument(format!(
                "Entity is not a spatial template: {identifier}"
            )));
        }

        let multiplier = rules.multiplier_at(board, position).unwrap_or(1.0);
        let instance = format!("{identifier}@{},{}", position.row, position.column);
        let collision = if let Some(template) = economy.producers.get(identifier) {
            let mut producer = template.clone();
            producer.definition.id = instance.clone();
            producer.state.owned = 1;
            producer.state.active = 1;
            producer.definition.recipe.outputs =
                producer.definition.recipe.outputs.scaled(multiplier)?;
            projected
                .producers
                .insert(instance.clone(), producer)
                .is_some()
        } else {
            let mut consumer = economy.consumers[identifier].clone();
            consumer.definition.id = instance.clone();
            consumer.state.count = 1;
            consumer.state.active = true;
            consumer.definition.demand = consumer.definition.demand.scaled(multiplier)?;
            projected
                .consumers
                .insert(instance.clone(), consumer)
                .is_some()
        };

        if collision {
            return Err(EconomyError::InvalidDefinition(format!(
                "Spatial instance identifier already exists: {instance}"
            )));
        }
    }

    Ok(projected)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_boards() {
        assert!(Board::new(0, 2).is_err());
        assert!(Board::new(2, 0).is_err());
    }

    #[test]
    fn places_one_entity_per_in_bounds_cell() {
        let mut board = Board::new(2, 3).unwrap();
        let cell = Position { row: 1, column: 2 };

        board.place(cell, "tree".into()).unwrap();
        assert!(board.place(cell, "mill".into()).is_err());
        assert_eq!(board.entity_at(cell), Some("tree"));

        let outside = Position { row: 1, column: 3 };
        assert!(board.place(outside, "tree".into()).is_err());
        assert_eq!(board.entity_at(outside), None);
    }

    #[test]
    fn neighbors_are_cardinal_and_respect_boundaries() {
        let board = Board::new(3, 3).unwrap();

        let corner = Position { row: 0, column: 0 };
        let neighbors: Vec<_> = board.neighbors(corner).collect();
        assert_eq!(
            neighbors,
            [
                Position { row: 1, column: 0 },
                Position { row: 0, column: 1 }
            ]
        );

        assert_eq!(board.neighbors(Position { row: 1, column: 1 }).count(), 4);
        assert_eq!(board.neighbors(Position { row: 3, column: 1 }).count(), 0);
    }
}
