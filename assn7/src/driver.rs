use std::io::{self, BufRead, Write};

use crate::action::{Action, execute_action};
use crate::command::{Command, parse_command};
use crate::domain::{Economy, GoalKind, Inventory};
use crate::error::EconomyError;
use crate::evaluation::evaluate;
use crate::optimizer::{GreedyOptimizer, Optimizer};
use crate::simulation::{advance, tick};

pub fn run(mut economy: Economy) -> io::Result<()> {
    let optimizer = GreedyOptimizer {
        lookahead_ticks: economy.lookahead_ticks,
    };
    println!("Economy loaded successfully. Type help for commands.");

    let mut input = io::stdin().lock();
    let mut line = String::new();

    loop {
        line.clear();
        print!("> ");
        io::stdout().flush()?;

        if input.read_line(&mut line)? == 0 {
            break;
        }
        if line.trim().is_empty() {
            continue;
        }

        match parse_command(&line) {
            Ok(Command::Exit) => break,
            Ok(command) => {
                if let Err(error) = execute_command(&mut economy, &optimizer, command) {
                    eprintln!("Error: {error}");
                }
            }
            Err(error) => eprintln!("Error: {error}"),
        }
    }

    Ok(())
}

fn execute_command(
    economy: &mut Economy,
    optimizer: &impl Optimizer,
    command: Command,
) -> Result<(), EconomyError> {
    match command {
        Command::Status => {
            println!("Time: {}", economy.time);
            print_resources(economy);
            println!("Deficit: {:.3}", evaluate(economy)?);
        }
        Command::Resources => print_resources(economy),
        Command::Producers => {
            let mut producers: Vec<_> = economy.producers.iter().collect();
            producers.sort_by_key(|(identifier, _)| *identifier);
            for (identifier, producer) in producers {
                println!(
                    "{identifier}: {} (owned: {}, active: {})",
                    producer.definition.name, producer.state.owned, producer.state.active
                );
                println!(
                    "  Cost: {}",
                    format_inventory(
                        &producer
                            .definition
                            .purchase_cost
                            .scaled(economy.research_effects().purchase_multiplier)?
                    )
                );
                println!(
                    "  Inputs: {}",
                    format_inventory(&producer.definition.recipe.inputs)
                );
                println!(
                    "  Outputs: {}",
                    format_inventory(&producer.definition.recipe.outputs)
                );
                if !producer.definition.purchase_grants.is_empty() {
                    println!(
                        "  Purchase grants: {}",
                        format_inventory(&producer.definition.purchase_grants)
                    );
                }
                if !producer.definition.activation_cost.is_empty() {
                    println!(
                        "  Activation reservation: {}",
                        format_inventory(&producer.definition.activation_cost)
                    );
                }
                if let Some(limit) = producer.definition.purchase_limit {
                    println!("  Purchase limit: {limit}");
                }
                println!(
                    "  Requirements met: {}",
                    producer.definition.requirements.met(economy)
                );
            }
        }
        Command::Consumers => {
            let mut consumers: Vec<_> = economy.consumers.iter().collect();
            consumers.sort_by_key(|(identifier, _)| *identifier);
            for (identifier, consumer) in consumers {
                println!(
                    "{identifier}: {} (count: {}, active: {}, priority: {})",
                    consumer.definition.name,
                    consumer.state.count,
                    consumer.state.active,
                    consumer.definition.priority
                );
                println!(
                    "  Demand: {}",
                    format_inventory(&consumer.definition.demand)
                );
            }
        }
        Command::Research => {
            let mut research: Vec<_> = economy.research.iter().collect();
            research.sort_by_key(|(identifier, _)| *identifier);
            for (identifier, project) in research {
                println!(
                    "{identifier}: {} (completed: {})",
                    project.name, project.completed
                );
                println!("  Cost: {}", format_inventory(&project.cost));
                println!(
                    "  Output x{}, input x{}, demand x{}, purchase x{}",
                    project.effects.output_multiplier,
                    project.effects.input_multiplier,
                    project.effects.demand_multiplier,
                    project.effects.purchase_multiplier
                );
                if !project.resource_output_multipliers.is_empty() {
                    println!(
                        "  Resource output multipliers: {}",
                        format_inventory(&project.resource_output_multipliers)
                    );
                }
                println!("  Requirements met: {}", project.requirements.met(economy));
            }
            if economy.research.is_empty() {
                println!("No research configured.");
            }
        }
        Command::SetGoal(goal) => {
            if !economy.resources.contains_key(&goal.resource) {
                return Err(EconomyError::UnknownResource(goal.resource));
            }
            economy.goals.retain(|existing| {
                existing.resource != goal.resource || existing.kind != goal.kind
            });
            economy.goals.push(goal);
            println!("Goal updated.");
        }
        Command::RemoveGoal(resource, kind) => {
            economy
                .goals
                .retain(|goal| goal.resource != resource || goal.kind != kind);
            println!("Goal removed.");
        }
        Command::Goals => {
            for goal in &economy.goals {
                let kind = match goal.kind {
                    GoalKind::Quantity => "quantity",
                    GoalKind::ProductionRate => "production rate",
                };
                println!(
                    "{}: {kind} target {} (priority {})",
                    goal.resource, goal.target, goal.priority
                );
            }
            if economy.goals.is_empty() {
                println!("No goals configured.");
            }
        }
        Command::Action(action) => {
            execute_action(economy, &action)?;
            println!("Executed: {}", describe_action(&action));
        }
        Command::Tick(count) => {
            advance(economy, count)?;
            println!("Time: {}", economy.time);
        }
        Command::Recommend => {
            let recommendations = optimizer.recommend(economy)?;
            if recommendations.is_empty() {
                println!("No beneficial actions.");
            }
            for recommendation in recommendations {
                println!(
                    "{} (predicted deficit: {:.3}, improvement: {:.3})",
                    describe_action(&recommendation.action),
                    recommendation.predicted_deficit,
                    recommendation.improvement
                );
            }
        }
        Command::Auto(count) => {
            for _ in 0..count {
                if let Some(recommendation) = optimizer.recommend(economy)?.first() {
                    execute_action(economy, &recommendation.action)?;
                    println!("Executed: {}", describe_action(&recommendation.action));
                }
                tick(economy)?;
            }
            println!("Time: {}", economy.time);
        }
        Command::Help => println!(
            "status | resources | producers | consumers | goals | research\n\
             buy <producer> <count> | activate <producer> <count> | deactivate <producer> <count>\n\
             goal set <resource> <quantity|production_rate> <target> <priority> | goal remove <resource> <kind>\n\
             research <identifier> | tick <count> | recommend | auto <ticks> | help | exit"
        ),
        Command::Exit => {}
    }

    Ok(())
}

fn print_resources(economy: &Economy) {
    let mut resources: Vec<_> = economy.resources.iter().collect();
    resources.sort_by_key(|(identifier, _)| *identifier);

    for (identifier, resource) in resources {
        println!(
            "{identifier}: {} {} ({})",
            economy.inventory.get(identifier),
            resource.unit,
            resource.name
        );
    }
}

fn format_inventory(inventory: &Inventory) -> String {
    let mut amounts: Vec<_> = inventory.iter().collect();
    amounts.sort_by_key(|(identifier, _)| *identifier);

    if amounts.is_empty() {
        return "none".into();
    }

    amounts
        .iter()
        .map(|(identifier, quantity)| format!("{identifier}: {quantity}"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn describe_action(action: &Action) -> String {
    match action {
        Action::Research { research } => format!("research {research}"),
        Action::PurchaseProducer { producer, count } => format!("buy {producer} {count}"),
        Action::ActivateProducer { producer, count } => format!("activate {producer} {count}"),
        Action::DeactivateProducer { producer, count } => format!("deactivate {producer} {count}"),
    }
}
