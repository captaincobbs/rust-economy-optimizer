use std::path::Path;

use assn7::config::load_economy;

#[test]
fn loads_example_economy() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("configs/example.json");
    let economy = load_economy(path).unwrap();

    assert_eq!(economy.resources.len(), 5);
    assert_eq!(economy.producers.len(), 4);
    assert_eq!(economy.consumers.len(), 1);
    assert_eq!(economy.inventory.get("wood").value(), 50.0);

    let producer = &economy.producers["lumber_camp"];
    assert_eq!(producer.state.owned, 1);
    assert_eq!(producer.state.active, 1);
}
