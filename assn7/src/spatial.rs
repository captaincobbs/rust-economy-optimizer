use std::collections::HashMap;

use crate::error::EconomyError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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