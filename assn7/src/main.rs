use std::env;
use std::process::ExitCode;

use assn7::{config::load_economy, driver};

fn main() -> ExitCode {
    println!("Elijah Rutherford");

    let Some(path) = env::args_os().nth(1) else {
        eprintln!("Usage: assn7 <configuration file>");
        return ExitCode::FAILURE;
    };

    match load_economy(path) {
        Ok(economy) => match driver::run(economy) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("Error: {error}");
                ExitCode::FAILURE
            }
        },
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}
