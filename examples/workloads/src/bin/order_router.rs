//! Workflow automation: route one order event to the actions a workflow
//! engine should take. The guest decides; the host application acts.
use std::io::{self, Read};
use std::process::ExitCode;

use serde_json::{Value, json};

fn main() -> ExitCode {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).ok();
    let order: Value = match serde_json::from_slice(&input) {
        Ok(order @ Value::Object(_)) => order,
        Ok(_) => {
            eprintln!("invalid order event: expected a JSON object");
            return ExitCode::from(2);
        }
        Err(error) => {
            eprintln!("invalid order event: {error}");
            return ExitCode::from(2);
        }
    };
    let total = order["total"].as_f64().unwrap_or(0.0);
    let country = order["country"].as_str().unwrap_or("");
    let mut actions = Vec::new();
    if total >= 1000.0 {
        actions.push(json!({"action": "require_approval", "queue": "finance"}));
    }
    if !["US", "CA"].contains(&country) {
        actions.push(json!({"action": "customs_check", "country": country}));
    }
    if order["items"]
        .as_array()
        .is_some_and(|items| items.iter().any(|i| i["hazmat"] == true))
    {
        actions.push(json!({"action": "hazmat_review"}));
    }
    if actions.is_empty() {
        actions.push(json!({"action": "auto_fulfil"}));
    }
    println!("{}", json!({"order_id": order["id"], "actions": actions}));
    ExitCode::SUCCESS
}
