use assn7::action::{Action, execute_action};
use assn7::config::parse_economy;
use assn7::optimizer::{GreedyOptimizer, Optimizer};
use assn7::simulation::tick;

#[test]
fn immediate_purchases_reservations_and_requirements() {
    let mut economy = parse_economy(include_str!("../configs/starcraft_inspired.json")).unwrap();
    let buy = |producer: &str| Action::PurchaseProducer {
        producer: producer.into(),
        count: 1,
    };
    let deactivate = |producer: &str| Action::DeactivateProducer {
        producer: producer.into(),
        count: 1,
    };
    let activate = |producer: &str| Action::ActivateProducer {
        producer: producer.into(),
        count: 1,
    };

    execute_action(&mut economy, &buy("mineral_worker")).unwrap();
    assert_eq!(economy.inventory.get("workers").value(), 0.0);
    let before = economy.clone();
    assert!(execute_action(&mut economy, &buy("gas_worker")).is_err());
    assert_eq!(economy, before);
    execute_action(&mut economy, &deactivate("mineral_worker")).unwrap();
    assert_eq!(economy.inventory.get("workers").value(), 1.0);
    execute_action(&mut economy, &buy("gas_worker")).unwrap();
    assert!(execute_action(&mut economy, &activate("mineral_worker")).is_err());
    execute_action(&mut economy, &buy("worker")).unwrap();
    assert_eq!(economy.inventory.get("supply").value(), 3.0);
    execute_action(&mut economy, &activate("mineral_worker")).unwrap();
    execute_action(&mut economy, &buy("supply_depot")).unwrap();
    assert_eq!(economy.inventory.get("supply").value(), 11.0);
    assert_eq!(economy.time, 0);
    tick(&mut economy).unwrap();
    assert_eq!(economy.inventory.get("supply").value(), 11.0);
}

#[test]
fn limits_and_targeted_research() {
    let mut economy = parse_economy(include_str!("../configs/starcraft_inspired.json")).unwrap();
    let research = Action::Research {
        research: "gas_efficiency".into(),
    };
    assert!(execute_action(&mut economy, &research).is_err());
    economy
        .producers
        .get_mut("engineering_center")
        .unwrap()
        .state
        .owned = 1;
    assert!(
        execute_action(
            &mut economy,
            &Action::PurchaseProducer {
                producer: "engineering_center".into(),
                count: 1
            }
        )
        .is_err()
    );
    execute_action(&mut economy, &research).unwrap();
    let before = economy.inventory.clone();
    tick(&mut economy).unwrap();
    assert_eq!(
        economy.inventory.get("minerals").value() - before.get("minerals").value(),
        32.0
    );
    assert_eq!(
        economy.inventory.get("gas").value() - before.get("gas").value(),
        9.0
    );
}

#[test]
fn optimizer_skips_unavailable_actions() {
    let economy = parse_economy(include_str!("../configs/starcraft_inspired.json")).unwrap();
    let recommendations = GreedyOptimizer { lookahead_ticks: 0 }
        .recommend(&economy)
        .unwrap();
    assert!(!recommendations.is_empty());
    for recommendation in recommendations {
        execute_action(&mut economy.clone(), &recommendation.action).unwrap();
    }
}
