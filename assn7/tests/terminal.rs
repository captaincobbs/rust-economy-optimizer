use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

fn run_session(configuration: &str, commands: &str) -> Output {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("configs")
        .join(configuration);
    let mut child = Command::new(env!("CARGO_BIN_EXE_assn7"))
        .arg(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    child
        .stdin
        .take()
        .unwrap()
        .write_all(commands.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn manual_session() {
    let output = run_session(
        "example.json",
        "help\nresources\nconsumers\ngoals\nbuy lumber_camp 1\ndeactivate lumber_camp 1\nactivate lumber_camp 1\ntick 2\nproducers\nstatus\nexit\n",
    );
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let text = String::from_utf8(output.stdout).unwrap();

    assert_eq!(text.lines().next(), Some("Elijah Rutherford"));
    assert!(text.contains("buy <producer> <count>"));
    assert!(text.contains("population: Population"));
    assert!(text.contains("food: production rate target 8"));
    assert!(text.contains("Executed: buy lumber_camp 1"));
    assert!(text.contains("Executed: deactivate lumber_camp 1"));
    assert!(text.contains("Executed: activate lumber_camp 1"));
    assert!(text.contains("lumber_camp: Lumber Camp (owned: 2, active: 2)"));
    assert!(text.contains("Time: 2"));
    assert!(text.contains("wood: 60 logs (Wood)"));
    assert!(text.contains("gold: 85 coins (Gold)"));
    assert!(text.contains("food: 28 units (Food)"));
}

#[test]
fn advisor_and_automatic_session() {
    let output = run_session(
        "example.json",
        "status\nrecommend\nstatus\nauto 2\nstatus\nexit\n",
    );
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let text = String::from_utf8(output.stdout).unwrap();

    assert_eq!(text.matches("Time: 0").count(), 2);
    assert_eq!(text.matches("Deficit: 3.000").count(), 2);
    assert!(text.contains("buy farm 1 (predicted deficit:"));
    assert!(text.contains("Executed: buy farm 1"));
    assert!(text.contains("Time: 2"));
    assert!(text.contains("Deficit: 1.300"));
}

#[test]
fn automatic_session_with_different_resources() {
    let output = run_session("data_center.json", "recommend\nauto 1\nstatus\nexit\n");
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let text = String::from_utf8(output.stdout).unwrap();

    assert!(text.contains("buy server 1 (predicted deficit: 1.000"));
    assert!(text.contains("Executed: buy server 1"));
    assert!(text.contains("data: 6 GB (Data)"));
    assert!(text.contains("coolant: 1 liters (Coolant)"));
    assert!(text.contains("Time: 1"));
}

#[test]
fn bad_commands_do_not_end_the_session() {
    let output = run_session(
        "example.json",
        "unknown\nbuy missing 1\nbuy lumber_camp 100\ntick -1\nstatus\nexit\n",
    );
    assert!(output.status.success());
    let errors = String::from_utf8(output.stderr).unwrap();
    let text = String::from_utf8(output.stdout).unwrap();

    assert!(errors.contains("Invalid command"));
    assert!(errors.contains("Unknown producer: missing"));
    assert!(errors.contains("Insufficient"));
    assert!(errors.contains("Invalid count: -1"));
    assert!(text.contains("Time: 0"));
    assert!(text.contains("wood: 50 logs (Wood)"));
}

#[test]
fn missing_configuration_fails_gracefully() {
    let output = Command::new(env!("CARGO_BIN_EXE_assn7")).output().unwrap();
    assert!(!output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().lines().next(),
        Some("Elijah Rutherford")
    );
    assert!(String::from_utf8(output.stderr).unwrap().contains("Usage:"));
}

#[test]
fn end_of_input_exits_successfully() {
    let output = run_session("example.json", "status\n");
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
}

#[test]
fn research_can_be_executed_from_terminal() {
    let output = run_session(
        "starcraft_inspired.json",
        "research\nresearch automated_extraction\nresearch\nresearch automated_extraction\ntick 1\nstatus\nexit\n",
    );
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    let errors = String::from_utf8(output.stderr).unwrap();
    assert!(text.contains("automated_extraction: Automated extraction (completed: false)"));
    assert!(text.contains("Executed: research automated_extraction"));
    assert!(text.contains("automated_extraction: Automated extraction (completed: true)"));
    assert!(errors.contains("Research already completed"));
    assert!(text.contains("Time: 1"));
}

#[test]
fn goals_can_change_during_session() {
    let output = run_session(
        "starcraft_inspired.json",
        "goal set supply quantity 50 9\ngoals\nrecommend\ngoal remove supply quantity\ngoals\nexit\n",
    );
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("Goal updated."));
    assert_eq!(
        text.matches("supply: quantity target 50 (priority 9)")
            .count(),
        1
    );
    assert!(text.contains("Goal removed."));
}
