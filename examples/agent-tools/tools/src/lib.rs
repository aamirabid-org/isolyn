//! Shared plumbing for the agent tools: read all of stdin, write the result
//! to stdout, and report a tool error on stderr with exit status 1.
use std::io::{self, Read, Write};
use std::process::ExitCode;

pub fn run(tool: fn(&str) -> Result<String, String>) -> ExitCode {
    let mut input = String::new();
    if let Err(error) = io::stdin().read_to_string(&mut input) {
        eprintln!("cannot read the tool input as UTF-8: {error}");
        return ExitCode::FAILURE;
    }
    match tool(&input) {
        Ok(output) => {
            let mut out = io::stdout().lock();
            // A closed or full stdout is the host's business, not the tool's.
            let _ = out.write_all(output.as_bytes());
            let _ = out.flush();
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
