use std::env;
use std::process::ExitCode;

use assn7::config::load_economy;

fn main() -> ExitCode {
    println!("Elijah Rutherford");

    let Some(path) = env::args().nth(1) else {
        eprintln!("Usage: assn7 <configuration file>");
        return ExitCode::FAILURE;
    };

    match load_economy(path) {
        Ok(economy) => {
            println!("Economy loaded successfully");
            println!("Resources: {}", economy.resources.len());
            println!("Producers: {}", economy.producers.len());
            println!("Consumers: {}", economy.consumers.len());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}
