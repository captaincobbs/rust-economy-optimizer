use crate::action::Action;
use crate::domain::{GoalKind, Quantity, ResourceGoal};
use crate::error::EconomyError;

#[derive(Debug, PartialEq)]
pub enum Command {
    Status,
    Resources,
    Producers,
    Consumers,
    Goals,
    SetGoal(ResourceGoal),
    RemoveGoal(String, GoalKind),
    Research,
    Action(Action),
    Tick(u64),
    Recommend,
    Auto(u64),
    Help,
    Exit,
}

pub fn parse_command(line: &str) -> Result<Command, EconomyError> {
    let words: Vec<_> = line.split_whitespace().collect();

    let command = match words.as_slice() {
        ["status"] => Command::Status,
        ["resources"] => Command::Resources,
        ["producers"] => Command::Producers,
        ["consumers"] => Command::Consumers,
        ["goals"] => Command::Goals,
        ["goal", "set", resource, kind, target, priority] => Command::SetGoal(ResourceGoal {
            resource: (*resource).into(),
            kind: parse_kind(kind)?,
            target: Quantity::new(parse_count(target)?)?,
            priority: Quantity::new(parse_count(priority)?)?,
        }),
        ["goal", "remove", resource, kind] => {
            Command::RemoveGoal((*resource).into(), parse_kind(kind)?)
        }
        ["research"] => Command::Research,
        ["research", identifier] => Command::Action(Action::Research {
            research: (*identifier).into(),
        }),
        ["recommend"] => Command::Recommend,
        ["help"] => Command::Help,
        ["exit"] => Command::Exit,
        ["tick", count] => Command::Tick(parse_count(count)?),
        ["auto", count] => Command::Auto(parse_count(count)?),
        ["buy", producer, count] => Command::Action(Action::PurchaseProducer {
            producer: (*producer).into(),
            count: parse_count(count)?,
        }),
        ["activate", producer, count] => Command::Action(Action::ActivateProducer {
            producer: (*producer).into(),
            count: parse_count(count)?,
        }),
        ["deactivate", producer, count] => Command::Action(Action::DeactivateProducer {
            producer: (*producer).into(),
            count: parse_count(count)?,
        }),
        _ => {
            return Err(EconomyError::InvalidArgument(
                "Invalid command. Type help for commands.".into(),
            ));
        }
    };

    Ok(command)
}

fn parse_kind(kind: &str) -> Result<GoalKind, EconomyError> {
    match kind {
        "quantity" => Ok(GoalKind::Quantity),
        "production_rate" => Ok(GoalKind::ProductionRate),
        _ => Err(EconomyError::InvalidArgument(format!(
            "Unknown goal kind: {kind}"
        ))),
    }
}

fn parse_count<T: std::str::FromStr>(count: &str) -> Result<T, EconomyError> {
    count
        .parse()
        .map_err(|_| EconomyError::InvalidArgument(format!("Invalid count: {count}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_actions() {
        assert_eq!(
            parse_command("buy machine 2").unwrap(),
            Command::Action(Action::PurchaseProducer {
                producer: "machine".into(),
                count: 2
            })
        );
    }

    #[test]
    fn parses_simulation_commands() {
        assert_eq!(parse_command("tick 5").unwrap(), Command::Tick(5));
        assert_eq!(parse_command("auto 10").unwrap(), Command::Auto(10));
    }

    #[test]
    fn rejects_invalid_commands() {
        assert!(parse_command("buy machine").is_err());
        assert!(parse_command("tick -1").is_err());
        assert!(parse_command("unknown").is_err());
    }
}
