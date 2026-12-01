use assn7::action::{Action, execute_action};
use assn7::config::{load_economy, parse_economy};
use assn7::domain::Economy;
use assn7::optimizer::{GreedyOptimizer, Optimizer};
use assn7::simulation::tick;
use std::path::Path;

fn fixture() -> Economy {
    parse_economy(r#"{
        "resources": {
            "credit": {"id":"credit","name":"Credit","unit":"units"},
            "material": {"id":"material","name":"Material","unit":"units"},
            "product": {"id":"product","name":"Product","unit":"units"}
        },
        "inventory": {"credit": 100, "material": 10},
        "producers": {
            "machine": {"definition":{"id":"machine","name":"Machine","recipe":{"inputs":{"material":4},"outputs":{"product":5}},"purchase_cost":{"credit":20}},"state":{"owned":2,"active":2}}
        },
        "consumers": {
            "upkeep": {"definition":{"id":"upkeep","name":"Upkeep","demand":{"credit":4},"priority":1},"state":{"count":1,"active":true}}
        },
        "research": {
            "boost": {"name":"Boost","cost":{"credit":10},"effects":{"output_multiplier":2,"input_multiplier":0.5,"demand_multiplier":0.5,"purchase_multiplier":0.5}},
            "extra": {"name":"Extra","cost":{"credit":10},"effects":{"output_multiplier":1.5}},
            "expensive": {"name":"Expensive","cost":{"credit":1000},"effects":{"output_multiplier":10}}
        },
        "goals": [{"resource":"product","kind":"production_rate","target":25,"priority":1}]
    }"#).unwrap()
}

#[test]
fn research_is_single_purchase_and_stacks() {
    let mut economy = fixture();
    let action = Action::Research {
        research: "boost".into(),
    };
    execute_action(&mut economy, &action).unwrap();
    assert_eq!(economy.inventory.get("credit").value(), 90.0);
    let original = economy.clone();
    assert!(execute_action(&mut economy, &action).is_err());
    assert_eq!(economy, original);

    execute_action(
        &mut economy,
        &Action::Research {
            research: "extra".into(),
        },
    )
    .unwrap();
    assert_eq!(economy.research_effects().output_multiplier, 3.0);
    execute_action(
        &mut economy,
        &Action::PurchaseProducer {
            producer: "machine".into(),
            count: 1,
        },
    )
    .unwrap();
    assert_eq!(economy.inventory.get("credit").value(), 70.0);
    tick(&mut economy).unwrap();
    assert_eq!(economy.inventory.get("material").value(), 4.0);
    assert_eq!(economy.inventory.get("product").value(), 45.0);
    assert_eq!(economy.inventory.get("credit").value(), 68.0);
}

#[test]
fn research_is_recommended_and_unaffordable_research_is_excluded() {
    let mut economy = fixture();
    let optimizer = GreedyOptimizer { lookahead_ticks: 0 };
    let original = economy.clone();
    let recommendations = optimizer.recommend(&economy).unwrap();
    assert_eq!(
        recommendations[0].action,
        Action::Research {
            research: "boost".into()
        }
    );
    assert_eq!(economy, original);
    assert!(
        execute_action(
            &mut economy,
            &Action::Research {
                research: "expensive".into()
            }
        )
        .is_err()
    );
    assert_eq!(economy, original);
    execute_action(&mut economy, &recommendations[0].action).unwrap();
    assert!(
        optimizer
            .recommend(&economy)
            .unwrap()
            .iter()
            .all(|recommendation| recommendation.action != recommendations[0].action)
    );
}

#[test]
fn all_new_configurations_can_run_automatically() {
    for file in [
        "starcraft_inspired.json",
        "warcraft_inspired.json",
        "balatro_inspired.json",
    ] {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("configs")
            .join(file);
        let mut economy = load_economy(path).unwrap();
        let optimizer = GreedyOptimizer {
            lookahead_ticks: economy.lookahead_ticks,
        };
        for _ in 0..10 {
            if let Some(recommendation) = optimizer.recommend(&economy).unwrap().first() {
                execute_action(&mut economy, &recommendation.action).unwrap();
            }
            tick(&mut economy).unwrap();
        }
        assert_eq!(economy.time, 10);
    }
}
