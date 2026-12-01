use crate::domain::{Economy, GoalKind};
use crate::error::EconomyError;
use crate::simulation::tick;

/// Returns the total weighted deficit
pub fn evaluate(economy: &Economy) -> Result<f64, EconomyError> {
    let mut projected = economy.snapshot();

    if economy
        .goals
        .iter()
        .any(|goal| goal.kind == GoalKind::ProductionRate)
    {
        tick(&mut projected)?;
    }

    Ok(economy
        .goals
        .iter()
        .map(|goal| {
            let current = economy.inventory.get(&goal.resource).value();
            let actual = match goal.kind {
                GoalKind::Quantity => current,
                GoalKind::ProductionRate => {
                    projected.inventory.get(&goal.resource).value() - current
                }
            };

            let target = goal.target.value();
            let deficit = (target - actual).max(0.0);
            deficit / target.max(1.0) * goal.priority.value()
        })
        .sum())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::parse_economy;

    #[test]
    fn evaluates_quantity_and_rate_goals() {
        let economy = parse_economy(include_str!("../configs/example.json")).unwrap();
        // Wood: 50 of 100, weight 2; food: net 4 of 8, weight 4.
        assert_eq!(evaluate(&economy).unwrap(), 3.0);
    }

    #[test]
    fn evaluates_without_mutating_economy() {
        let economy = parse_economy(include_str!("../configs/example.json")).unwrap();
        let original = economy.clone();
        evaluate(&economy).unwrap();
        assert_eq!(economy, original);
    }

    #[test]
    fn no_goals_means_no_deficit() {
        assert_eq!(evaluate(&Economy::new()).unwrap(), 0.0);
    }
}
