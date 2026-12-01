use std::path::Path;

use assn7::action::{Action, execute_action};
use assn7::config::{load_economy, parse_economy};
use assn7::error::EconomyError;
use assn7::evaluation::evaluate;
use assn7::simulation::tick;

#[test]
fn simulates_an_unrelated_economy_from_configuration() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("configs/data_center.json");
    let mut economy = load_economy(path).unwrap();

    assert_eq!(evaluate(&economy).unwrap(), 2.0);

    execute_action(
        &mut economy,
        &Action::PurchaseProducer {
            producer: "server".into(),
            count: 1,
        },
    )
    .unwrap();

    assert_eq!(evaluate(&economy).unwrap(), 1.0);
    tick(&mut economy).unwrap();
    assert_eq!(economy.inventory.get("data").value(), 6.0);
    assert_eq!(economy.inventory.get("coolant").value(), 1.0);
}

#[test]
fn rejects_goals_for_unknown_resources() {
    let result = parse_economy(
        r#"{
        "resources": {},
        "goals": [{"resource":"unknown","kind":"quantity","target":10,"priority":1}]
    }"#,
    );
    assert!(matches!(result, Err(EconomyError::UnknownResource(_))));
}
