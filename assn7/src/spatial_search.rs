use crate::domain::Economy;
use crate::error::EconomyError;
use crate::evaluation::evaluate;
use crate::simulation::advance;
use crate::spatial::{AdjacencyRules, Board, Position, project_layout};

const EVALUATION_LIMIT: usize = 100_000;

#[derive(Debug, Clone, Copy)]
pub enum PlacementSearch {
    Greedy,
    Exhaustive,
}

pub struct PlacementResult {
    /// Positions correspond to the input pieces in order.
    pub positions: Vec<Position>,
    pub deficit: f64,
    pub evaluations: usize,
}

pub struct PlacementProblem<'a> {
    pub economy: &'a Economy,
    pub spatial_entities: &'a [&'a str],
    pub rules: &'a AdjacencyRules,
    pub board: &'a Board,
    pub pieces: &'a [&'a str],
}

impl PlacementProblem<'_> {
    /// Scores one entity per open cell, in row-major order.
    pub fn score_fill(&self, entities: &[String]) -> Result<f64, EconomyError> {
        let positions: Vec<_> = self.board.empty_positions().collect();
        if positions.len() != entities.len() {
            return Err(EconomyError::InvalidArgument(format!(
                "Fill requires {} entities, received {}",
                positions.len(),
                entities.len()
            )));
        }

        let mut board = self.board.clone();
        for (position, entity) in positions.into_iter().zip(entities) {
            if !self.pieces.contains(&entity.as_str()) {
                return Err(EconomyError::InvalidArgument(format!(
                    "Entity is unavailable for fill: {entity}"
                )));
            }
            board.place(position, entity.clone())?;
        }
        self.deficit(&board)
    }

    /// Scores a layout that places a prefix of the configured piece list.
    pub fn score_positions(&self, positions: &[Position]) -> Result<f64, EconomyError> {
        if positions.len() > self.pieces.len() {
            return Err(EconomyError::InvalidArgument(
                "Too many positions for the configured pieces".into(),
            ));
        }

        let mut board = self.board.clone();
        for (&position, &piece) in positions.iter().zip(self.pieces) {
            board.place(position, piece.into())?;
        }
        self.deficit(&board)
    }

    pub fn solve(&self, strategy: PlacementSearch) -> Result<PlacementResult, EconomyError> {
        if self.board.empty_positions().take(self.pieces.len()).count() < self.pieces.len() {
            return Err(EconomyError::InvalidArgument(
                "Not enough free cells for the requested pieces".into(),
            ));
        }

        let mut evaluations = 0;
        let mut board = self.board.clone();
        let mut positions = Vec::new();
        let deficit = match strategy {
            PlacementSearch::Greedy if !self.pieces.is_empty() => {
                let mut deficit = 0.0;
                for &piece in self.pieces {
                    let mut best = None;
                    for position in board.empty_positions() {
                        let mut candidate = board.clone();
                        candidate.place(position, piece.into())?;
                        let score = self.score(&candidate, &mut evaluations)?;
                        if best.is_none_or(|(_, current)| score < current) {
                            best = Some((position, score));
                        }
                    }
                    let (position, score) = best.ok_or_else(no_placement)?;
                    board.place(position, piece.into())?;
                    positions.push(position);
                    deficit = score;
                }
                deficit
            }
            PlacementSearch::Greedy => self.score(&board, &mut evaluations)?,
            PlacementSearch::Exhaustive => {
                let mut best = None;
                self.explore(&board, &mut positions, &mut evaluations, &mut best)?;
                let (best_positions, deficit) = best.ok_or_else(no_placement)?;
                positions = best_positions;
                deficit
            }
        };

        Ok(PlacementResult {
            positions,
            deficit,
            evaluations,
        })
    }

    fn explore(
        &self,
        board: &Board,
        positions: &mut Vec<Position>,
        evaluations: &mut usize,
        best: &mut Option<(Vec<Position>, f64)>,
    ) -> Result<(), EconomyError> {
        let depth = positions.len();
        let Some(&piece) = self.pieces.get(depth) else {
            let deficit = self.score(board, evaluations)?;
            if best.as_ref().is_none_or(|(_, current)| deficit < *current) {
                *best = Some((positions.clone(), deficit));
            }
            return Ok(());
        };

        // Swapping identical pieces cannot change the resulting board.
        let previous = self.pieces[..depth]
            .iter()
            .rposition(|&identifier| identifier == piece)
            .map(|index| positions[index]);
        let remaining_copies = self.pieces[depth + 1..]
            .iter()
            .filter(|&&identifier| identifier == piece)
            .count();
        let available = board
            .empty_positions()
            .filter(|&position| previous.is_none_or(|previous| position > previous))
            .collect::<Vec<_>>();

        for &position in available
            .iter()
            .take(available.len().saturating_sub(remaining_copies))
        {
            let mut candidate = board.clone();
            candidate.place(position, piece.into())?;
            positions.push(position);
            self.explore(&candidate, positions, evaluations, best)?;
            positions.pop();
        }
        Ok(())
    }

    fn score(&self, board: &Board, evaluations: &mut usize) -> Result<f64, EconomyError> {
        if *evaluations >= EVALUATION_LIMIT {
            return Err(EconomyError::InvalidArgument(format!(
                "Placement search exceeded {EVALUATION_LIMIT} score evaluations"
            )));
        }

        *evaluations += 1;
        self.deficit(board)
    }

    fn deficit(&self, board: &Board) -> Result<f64, EconomyError> {
        let mut projected = project_layout(self.economy, self.spatial_entities, board, self.rules)?;
        let ticks = projected.lookahead_ticks;
        advance(&mut projected, ticks)?;
        let deficit = evaluate(&projected)?;
        if !deficit.is_finite() {
            return Err(EconomyError::InvalidArgument(
                "Layout deficit is not finite".into(),
            ));
        }
        Ok(deficit)
    }
}

fn no_placement() -> EconomyError {
    EconomyError::InvalidArgument("No legal placement found".into())
}
