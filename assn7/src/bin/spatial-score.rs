use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use assn7::config::load_economy;
use assn7::error::EconomyError;
use assn7::spatial::{AdjacencyRules, Board, Position, project_layout};
use assn7::spatial_search::PlacementProblem;
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
struct Scenario {
    economy: PathBuf,
    rows: usize,
    columns: usize,
    pieces: Vec<String>,
    #[serde(default)]
    fixed: Vec<FixedPlacement>,
    #[serde(default)]
    adjacency: AdjacencyRules,
}

#[derive(Deserialize)]
struct FixedPlacement {
    cell: usize,
    entity: String,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum ScoreRequest {
    Positions(Vec<usize>),
    Fill { entities: Vec<String> },
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("Usage: spatial-score <scenario.json>")?;
    let path = Path::new(&path);
    let scenario: Scenario = serde_json::from_str(&std::fs::read_to_string(path)?)?;
    let directory = path.parent().unwrap_or_else(|| Path::new("."));
    let economy = load_economy(directory.join(&scenario.economy))?;
    let cell_count = scenario
        .rows
        .checked_mul(scenario.columns)
        .filter(|count| *count > 0)
        .ok_or("Invalid board dimensions")?;
    let position = |cell| to_position(cell, scenario.columns, cell_count);

    let mut board = Board::new(scenario.rows, scenario.columns)?;
    for placement in &scenario.fixed {
        board.place(position(placement.cell)?, placement.entity.clone())?;
    }
    let pieces: Vec<_> = scenario.pieces.iter().map(String::as_str).collect();
    let spatial_entities: Vec<_> = pieces
        .iter()
        .copied()
        .chain(
            scenario
                .fixed
                .iter()
                .map(|placement| placement.entity.as_str()),
        )
        .collect();
    project_layout(&economy, &spatial_entities, &board, &scenario.adjacency)?;

    let problem = PlacementProblem {
        economy: &economy,
        spatial_entities: &spatial_entities,
        rules: &scenario.adjacency,
        board: &board,
        pieces: &pieces,
    };

    let mut output = io::BufWriter::new(io::stdout().lock());
    for line in io::stdin().lock().lines() {
        let response = match score_line(&line?, &problem, position) {
            Ok(deficit) => json!({ "deficit": deficit }),
            Err(error) => json!({ "error": error.to_string() }),
        };
        writeln!(output, "{response}")?;
        output.flush()?;
    }
    Ok(())
}

fn score_line(
    line: &str,
    problem: &PlacementProblem<'_>,
    position: impl Fn(usize) -> Result<Position, EconomyError>,
) -> Result<f64, Box<dyn std::error::Error>> {
    match serde_json::from_str(line)? {
        ScoreRequest::Positions(cells) => {
            let positions = cells
                .into_iter()
                .map(position)
                .collect::<Result<Vec<_>, _>>()?;
            Ok(problem.score_positions(&positions)?)
        }
        ScoreRequest::Fill { entities } => Ok(problem.score_fill(&entities)?),
    }
}

fn to_position(cell: usize, columns: usize, cell_count: usize) -> Result<Position, EconomyError> {
    if cell >= cell_count {
        return Err(EconomyError::InvalidArgument(format!(
            "Cell {cell} is outside the board"
        )));
    }
    Ok(Position {
        row: cell / columns,
        column: cell % columns,
    })
}
