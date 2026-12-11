//! Data transformation: CSV with a header row on stdin, JSON array on stdout.
//! Quoted fields are rejected rather than parsed incorrectly.
use std::io::{self, Read, Write};
use std::process::ExitCode;

use serde_json::{Map, Value};

fn main() -> ExitCode {
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        eprintln!("input is not UTF-8");
        return ExitCode::from(2);
    }
    let mut lines = input.lines().filter(|line| !line.is_empty());
    let Some(header) = lines.next() else {
        eprintln!("missing header row");
        return ExitCode::from(2);
    };
    let columns: Vec<&str> = header.split(',').map(str::trim).collect();
    let mut rows = Vec::new();
    for (number, line) in lines.enumerate() {
        if line.contains('"') {
            eprintln!("row {}: quoted fields are not supported", number + 2);
            return ExitCode::from(2);
        }
        let fields: Vec<&str> = line.split(',').map(str::trim).collect();
        if fields.len() != columns.len() {
            eprintln!(
                "row {}: expected {} fields, found {}",
                number + 2,
                columns.len(),
                fields.len()
            );
            return ExitCode::from(2);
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
    let mut out = io::stdout().lock();
    serde_json::to_writer(&mut out, &rows).expect("stdout");
    out.write_all(b"\n").expect("stdout");
    ExitCode::SUCCESS
}
