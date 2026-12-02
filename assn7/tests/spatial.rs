use assn7::config::parse_economy;
use assn7::simulation::tick;
use assn7::spatial::{AdjacencyRules, Board, Position, project_layout};

fn orchard() -> assn7::domain::Economy {
    parse_economy(
        r#"{
            "resources": {"fruit": {"id": "fruit", "name": "Fruit", "unit": "fruit"}},
            "inventory": {"fruit": 40},
            "producers": {
                "tree": {"definition": {"id": "tree", "name": "Tree", "recipe": {"outputs": {"fruit": 10}}}}
            },
            "consumers": {
                "kitchen": {
                    "definition": {"id": "kitchen", "name": "Kitchen", "demand": {"fruit": 6}, "priority": 1},
                    "state": {"active": false, "count": 0}
                }
            }
        }"#,
    )
    .unwrap()
}

fn cell(column: usize) -> Position {
    Position { row: 0, column }
}

#[test]
fn compares_two_tree_layouts() {
    let economy = orchard();
    let rules: AdjacencyRules = serde_json::from_str(r#"{"tree":{"tree":-0.5}}"#).unwrap();
    let mut first = Board::new(1, 3).unwrap();
    first.place(cell(0), "tree".into()).unwrap();
    let mut adjacent = first.clone();
    adjacent.place(cell(1), "tree".into()).unwrap();
    let mut separated = first;
    separated.place(cell(2), "tree".into()).unwrap();

    for (name, board, expected) in [("Adjacent", adjacent, 10.0), ("Separated", separated, 20.0)] {
        let mut projected = project_layout(&economy, &["tree"], &board, &rules).unwrap();
        tick(&mut projected).unwrap();
        let output =
            projected.inventory.get("fruit").value() - economy.inventory.get("fruit").value();
        println!("{name} trees produce {output} fruit per tick");
        assert_eq!(output, expected);
    }
    assert_eq!(economy.inventory.get("fruit").value(), 40.0);
}

#[test]
fn adjacency_reduces_consumer_demand_and_keeps_unplaced_templates_inactive() {
    let economy = orchard();
    let rules: AdjacencyRules = serde_json::from_str(r#"{"kitchen":{"tree":-0.5}}"#).unwrap();
    let mut adjacent = Board::new(1, 3).unwrap();
    adjacent.place(cell(0), "tree".into()).unwrap();
    let mut separated = adjacent.clone();
    adjacent.place(cell(1), "kitchen".into()).unwrap();
    separated.place(cell(2), "kitchen".into()).unwrap();

    for (board, expected) in [(adjacent, 47.0), (separated, 44.0)] {
        let mut projected = project_layout(&economy, &["tree", "kitchen"], &board, &rules).unwrap();
        tick(&mut projected).unwrap();
        assert_eq!(projected.inventory.get("fruit").value(), expected);
    }

    let empty = Board::new(1, 3).unwrap();
    let projected = project_layout(&economy, &["tree", "kitchen"], &empty, &rules).unwrap();
    assert!(projected.producers.is_empty());
    assert!(projected.consumers.is_empty());
}

#[test]
fn compares_greedy_and_exhaustive_on_the_orchard() {
    use assn7::spatial_search::{PlacementProblem, PlacementSearch};

    let mut economy = orchard();
    economy.goals.push(
        serde_json::from_str(
            r#"{"resource":"fruit","kind":"production_rate","target":20,"priority":1}"#,
        )
        .unwrap(),
    );

    // The bottom row is occupied. Only its middle tile contains a companion
    // plant, represented by the kitchen template with its demand cleared.
    economy
        .consumers
        .get_mut("kitchen")
        .unwrap()
        .definition
        .demand = Default::default();
    let mut fence = economy.consumers["kitchen"].clone();
    fence.definition.id = "fence".into();
    economy.consumers.insert("fence".into(), fence);
    let mut board = Board::new(2, 3).unwrap();
    for (column, entity) in ["fence", "kitchen", "fence"].into_iter().enumerate() {
        board
            .place(Position { row: 1, column }, entity.into())
            .unwrap();
    }
    let rules = serde_json::from_str(r#"{"tree":{"tree":-0.6,"kitchen":0.2}}"#).unwrap();
    let problem = PlacementProblem {
        economy: &economy,
        spatial_entities: &["tree", "kitchen", "fence"],
        rules: &rules,
        board: &board,
        pieces: &["tree", "tree"],
    };

    for (strategy, positions, deficit, evaluations) in [
        (PlacementSearch::Greedy, [cell(1), cell(0)], 0.5, 5),
        (PlacementSearch::Exhaustive, [cell(0), cell(2)], 0.0, 3),
    ] {
        let result = problem.solve(strategy).unwrap();
        println!(
            "{strategy:?}: {:?}, deficit {:.2}, {} score evaluations",
            result.positions, result.deficit, result.evaluations
        );
        assert_eq!(result.positions, positions);
        assert!((result.deficit - deficit).abs() < 1e-10);
        assert_eq!(result.evaluations, evaluations);
    }
    assert_eq!(board.empty_positions().count(), 3);
}
