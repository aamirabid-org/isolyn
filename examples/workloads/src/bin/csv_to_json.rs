//! Data transformation: CSV with a header row on stdin, JSON array on stdout.
//! Quoted fields are rejected rather than parsed incorrectly.
use std::process::ExitCode;

fn main() -> ExitCode {
    isolyn_example_workloads::run(isolyn_example_workloads::csv_to_json)
}
