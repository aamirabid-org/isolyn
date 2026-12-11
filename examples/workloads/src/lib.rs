//! The logic of the example workloads, shared by the WASI and native
//! command binaries in `src/bin` and by the Extism plugins used for the M5
//! competitor comparison. Each function maps the whole input to the whole
//! output; `Err` carries the diagnostic a binary writes to stderr before
//! exiting with status 2.
use std::io::{self, Read, Write};
use std::process::ExitCode;

use serde_json::{Map, Value, json};

/// Runs a workload as a command: stdin in, stdout out, status 2 on error.
pub fn run(workload: fn(&[u8]) -> Result<Vec<u8>, String>) -> ExitCode {
    let mut input = Vec::new();
    if let Err(error) = io::stdin().read_to_end(&mut input) {
        eprintln!("cannot read stdin: {error}");
        return ExitCode::from(2);
    }
    match workload(&input) {
        Ok(output) => {
            let mut out = io::stdout().lock();
            out.write_all(&output).expect("stdout");
            out.flush().expect("stdout");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

/// Returns the input unchanged.
pub fn echo(input: &[u8]) -> Result<Vec<u8>, String> {
    Ok(input.to_vec())
}

/// Isolated computation: count the primes below N with a sieve of N bytes.
/// Large N exercises the memory limit; a short deadline exercises the timeout.
pub fn primes(input: &[u8]) -> Result<Vec<u8>, String> {
    let input = std::str::from_utf8(input).unwrap_or("");
    let Ok(limit) = input.trim().parse::<usize>() else {
        return Err(format!(
            "expected a decimal integer, got {:?}",
            input.trim()
        ));
    };
    let mut composite = vec![false; limit];
    let mut count = 0u64;
    for n in 2..limit {
        if !composite[n] {
            count += 1;
            for multiple in (n.saturating_mul(n)..limit).step_by(n) {
                composite[multiple] = true;
            }
        }
    }
    Ok(format!("{count}\n").into_bytes())
}

/// Data transformation: CSV with a header row in, JSON array out.
/// Quoted fields are rejected rather than parsed incorrectly.
pub fn csv_to_json(input: &[u8]) -> Result<Vec<u8>, String> {
    let Ok(input) = std::str::from_utf8(input) else {
        return Err("input is not UTF-8".to_owned());
    };
    let mut lines = input.lines().filter(|line| !line.is_empty());
    let Some(header) = lines.next() else {
        return Err("missing header row".to_owned());
    };
    let columns: Vec<&str> = header.split(',').map(str::trim).collect();
    let mut rows = Vec::new();
    for (number, line) in lines.enumerate() {
        if line.contains('"') {
            return Err(format!(
                "row {}: quoted fields are not supported",
                number + 2
            ));
        }
        let fields: Vec<&str> = line.split(',').map(str::trim).collect();
        if fields.len() != columns.len() {
            return Err(format!(
                "row {}: expected {} fields, found {}",
                number + 2,
                columns.len(),
                fields.len()
            ));
        }
        let row: Map<String, Value> = columns
            .iter()
            .zip(fields)
            .map(|(column, field)| {
                let value = field
                    .parse::<f64>()
                    .ok()
                    .and_then(serde_json::Number::from_f64)
                    .map_or_else(|| Value::from(field), Value::Number);
                ((*column).to_owned(), value)
            })
            .collect();
        rows.push(Value::Object(row));
    }
    let mut out = serde_json::to_vec(&rows).map_err(|error| error.to_string())?;
    out.push(b'\n');
    Ok(out)
}

/// Workflow automation: route one order event to the actions a workflow
/// engine should take. The guest decides; the host application acts.
pub fn order_router(input: &[u8]) -> Result<Vec<u8>, String> {
    let order: Value = match serde_json::from_slice(input) {
        Ok(order @ Value::Object(_)) => order,
        Ok(_) => return Err("invalid order event: expected a JSON object".to_owned()),
        Err(error) => return Err(format!("invalid order event: {error}")),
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
    Ok(format!("{}\n", json!({"order_id": order["id"], "actions": actions})).into_bytes())
}
