use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::Value;

#[test]
fn scorer_handles_multiple_queries_and_recovers_from_invalid_input() {
    let scenario = Path::new(env!("CARGO_MANIFEST_DIR")).join("configs/spatial/orchard.json");
    let mut process = Command::new(env!("CARGO_BIN_EXE_spatial-score"))
        .arg(scenario)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    process
        .stdin
        .take()
        .unwrap()
        .write_all(
            b"[]\n[1]\n[1,0]\n[0,0]\n[3]\n[6]\n[0,1,2]\ninvalid\n[0,2]\n\
            {\"entities\":[\"tree\",\"tree\"]}\n\
            {\"entities\":[\"tree\",\"companion\",\"tree\"]}\n\
            {\"entities\":[\"tree\",\"tree\",\"tree\"]}\n",
        )
        .unwrap();

    let output = process.wait_with_output().unwrap();
    assert!(output.status.success());
    let responses: Vec<Value> = std::str::from_utf8(&output.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(responses.len(), 12);
    assert_eq!(responses[0]["deficit"], 1.0);
    assert_eq!(responses[1]["deficit"], 0.4);
    assert_eq!(responses[2]["deficit"], 0.5);
    for response in &responses[3..8] {
        assert!(response["error"].is_string());
    }
    assert_eq!(responses[8]["deficit"], 0.0);
    assert!(responses[9]["error"].is_string());
    assert!(responses[10]["error"].is_string());
    assert!((responses[11]["deficit"].as_f64().unwrap() - 0.6).abs() < 1e-10);
}
