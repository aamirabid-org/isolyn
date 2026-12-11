//! The isolyn command: validate an operator configuration, run one request
//! in-process, or serve the loopback HTTP API. All three use the same
//! engine construction and JSON contract.

mod cli;
#[cfg(test)]
#[path = "test_rng.rs"]
mod test_rng;

use std::io::{Read, Write};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use cli::{config, http, wire};
use isolyn::CancellationToken;
use serde_json::{Map, Value, json};

const USAGE: &str = "\
usage:
  isolyn --version | --help
  isolyn check --config FILE
  isolyn run --config FILE --request FILE|-
  isolyn run --config FILE --workload NAME [--runtime auto|wasmtime|gvisor]
             [--timeout-ms N] [--memory-bytes N] [--output-bytes N]
             [--require KEY=VALUE]...
             (the guest input is read from standard input)
  isolyn serve --config FILE [--listen ADDRESS:PORT]

exit status: 0 succeeded, 1 the guest or execution did not succeed,
2 usage or configuration error, 3 request rejected before execution";

const EXIT_FAILED: u8 = 1;
const EXIT_USAGE: u8 = 2;
const EXIT_REJECTED: u8 = 3;

enum Command {
    Check,
    Run(RunSource),
    Serve(Option<SocketAddr>),
}

enum RunSource {
    Request(String),
    Flags(Map<String, Value>),
}

fn parse(args: &[String]) -> Result<(PathBuf, Command), String> {
    let (command, mut rest) = match args.split_first() {
        Some((command, rest)) => (command.as_str(), rest),
        None => return Err("missing command".to_owned()),
    };
    let mut config = None;
    let mut request = None;
    let mut listen = None;
    let mut flags = Map::new();
    let mut limits = Map::new();
    let mut requirements = Map::new();
    while let Some((flag, tail)) = rest.split_first() {
        let (value, tail) = tail
            .split_first()
            .ok_or_else(|| format!("{flag} needs a value"))?;
        rest = tail;
        let duplicate = || format!("{flag} given twice");
        let number = || {
            value
                .parse::<u64>()
                .map(Value::from)
                .map_err(|_| format!("{flag} needs a non-negative integer"))
        };
        let previous = match (command, flag.as_str()) {
            (_, "--config") => config.replace(PathBuf::from(value)).map(|_| ()),
            ("run", "--request") => request.replace(value.clone()).map(|_| ()),
            ("run", "--workload") => flags.insert("workload".into(), json!(value)).map(|_| ()),
            ("run", "--runtime") => flags.insert("runtime".into(), json!(value)).map(|_| ()),
            ("run", "--timeout-ms") => limits.insert("timeout_ms".into(), number()?).map(|_| ()),
            ("run", "--memory-bytes") => {
                limits.insert("memory_bytes".into(), number()?).map(|_| ())
            }
            ("run", "--output-bytes") => {
                limits.insert("output_bytes".into(), number()?).map(|_| ())
            }
            ("run", "--require") => {
                let (key, value) = value
                    .split_once('=')
                    .ok_or_else(|| "--require needs KEY=VALUE".to_owned())?;
                requirements.insert(key.into(), json!(value)).map(|_| ())
            }
            ("serve", "--listen") => {
                let address = value
                    .parse()
                    .map_err(|_| format!("--listen {value:?} is not an IP address and port"))?;
                listen.replace(address).map(|_| ())
            }
            _ => return Err(format!("unknown option {flag} for {command}")),
        };
        if previous.is_some() {
            return Err(duplicate());
        }
    }
    let config = config.ok_or_else(|| "--config is required".to_owned())?;
    let command = match command {
        "check" => Command::Check,
        "serve" => Command::Serve(listen),
        "run" => match (
            request,
            flags.is_empty() && limits.is_empty() && requirements.is_empty(),
        ) {
            (Some(request), true) => Command::Run(RunSource::Request(request)),
            (None, false) => {
                if !limits.is_empty() {
                    flags.insert("limits".into(), Value::Object(limits));
                }
                if !requirements.is_empty() {
                    flags.insert("requirements".into(), Value::Object(requirements));
                }
                Command::Run(RunSource::Flags(flags))
            }
            _ => return Err("run needs either --request or --workload".to_owned()),
        },
        other => return Err(format!("unknown command {other}")),
    };
    Ok((config, command))
}

/// Text for `--version` or `--help` given alone, which print and exit 0.
fn informational(args: &[String]) -> Option<String> {
    match args {
        [flag] if flag == "--version" => Some(format!("isolyn {}", env!("CARGO_PKG_VERSION"))),
        [flag] if flag == "--help" => Some(USAGE.to_owned()),
        _ => None,
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(text) = informational(&args) {
        println!("{text}");
        return ExitCode::SUCCESS;
    }
    let (path, command) = match parse(&args) {
        Ok(parsed) => parsed,
        Err(message) => {
            eprintln!("isolyn: {message}\n{USAGE}");
            return ExitCode::from(EXIT_USAGE);
        }
    };
    let workers = match command {
        Command::Run(_) => config::Workers::One,
        Command::Check | Command::Serve(_) => config::Workers::Configured,
    };
    let config = match config::load(&path, workers) {
        Ok(config) => config,
        Err(message) => {
            eprintln!("isolyn: configuration rejected: {message}");
            return ExitCode::from(EXIT_USAGE);
        }
    };
    match command {
        Command::Check => {
            print_json(&check_json(&config));
            ExitCode::SUCCESS
        }
        Command::Run(source) => run(&config, source),
        Command::Serve(listen) => match http::serve(config, listen) {
            Ok(true) => ExitCode::SUCCESS,
            Ok(false) => ExitCode::from(EXIT_FAILED),
            Err(message) => {
                eprintln!("isolyn: {message}");
                ExitCode::from(EXIT_USAGE)
            }
        },
    }
}

fn check_json(config: &config::Config) -> Value {
    let runtimes: Vec<Value> = config
        .runtimes
        .iter()
        .map(|(runtime, workers, profile)| {
            json!({
                "runtime": wire::runtime_name(*runtime),
                "workers": workers,
                "max_input_bytes": profile.max_input_bytes,
                "max_timeout_ms": profile.limits.timeout.as_millis() as u64,
                "max_memory_bytes": profile.limits.memory_bytes,
                "max_output_bytes": profile.limits.output_bytes,
            })
        })
        .collect();
    let mut summary = config::workloads_json(config);
    summary["runtimes"] = json!(runtimes);
    summary["max_request_bytes"] = json!(wire::max_request_bytes(config.max_input_bytes()));
    summary["max_response_bytes"] = json!(wire::max_response_bytes(config.ceilings.output_bytes));
    summary
}

fn print_json(value: &Value) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{value}");
}

fn read_limited(reader: impl Read, limit: usize) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    reader.take(limit as u64 + 1).read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn run(config: &config::Config, source: RunSource) -> ExitCode {
    let id = wire::Ids::new().next();
    let reject = |rejection: wire::Rejection| {
        print_json(&wire::rejection_json(Some(&id), &rejection));
        ExitCode::from(EXIT_REJECTED)
    };
    let max_body = wire::max_request_bytes(config.max_input_bytes());
    let body = match source {
        RunSource::Request(name) => {
            let read = if name == "-" {
                read_limited(std::io::stdin().lock(), max_body)
            } else {
                std::fs::File::open(Path::new(&name)).and_then(|file| read_limited(file, max_body))
            };
            match read {
                Ok(body) => body,
                Err(error) => {
                    eprintln!("isolyn: {name}: {error}");
                    return ExitCode::from(EXIT_USAGE);
                }
            }
        }
        RunSource::Flags(mut fields) => {
            // One byte past the limit is enough for the engine to reject it.
            let input = match read_limited(std::io::stdin().lock(), config.max_input_bytes()) {
                Ok(input) => input,
                Err(error) => {
                    eprintln!("isolyn: standard input: {error}");
                    return ExitCode::from(EXIT_USAGE);
                }
            };
            fields.insert("input_base64".into(), json!(BASE64.encode(input)));
            Value::Object(fields).to_string().into_bytes()
        }
    };
    if body.len() > max_body {
        return reject(wire::Rejection::new(
            wire::Code::PayloadTooLarge,
            format!("request exceeds {max_body} bytes"),
        ));
    }
    let prepared = match wire::ExecutionRequest::parse(&body)
        .and_then(|request| request.prepare(config.defaults))
    {
        Ok(prepared) => prepared,
        Err(rejection) => return reject(rejection),
    };

    let token = CancellationToken::default();
    let interrupt = token.clone();
    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .build();
        if let Ok(runtime) = runtime
            && runtime.block_on(tokio::signal::ctrl_c()).is_ok()
        {
            interrupt.cancel();
        }
    });

    let workload = prepared.workload.clone();
    match prepared.execute(&config.engine, &token) {
        Ok(report) => {
            print_json(&wire::report_json(&id, &workload, &report));
            if report.outcome() == isolyn::Outcome::Succeeded {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(EXIT_FAILED)
            }
        }
        Err(rejection) => reject(rejection),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn run_flags_build_a_request_document() {
        let (path, command) = parse(&args(&[
            "run",
            "--config",
            "c.toml",
            "--workload",
            "echo",
            "--runtime",
            "wasmtime",
            "--timeout-ms",
            "250",
            "--require",
            "network=denied",
        ]))
        .unwrap();
        assert_eq!(path, PathBuf::from("c.toml"));
        let Command::Run(RunSource::Flags(fields)) = command else {
            panic!("expected flag form");
        };
        assert_eq!(
            Value::Object(fields),
            json!({
                "workload": "echo",
                "runtime": "wasmtime",
                "limits": { "timeout_ms": 250 },
                "requirements": { "network": "denied" },
            })
        );
    }

    #[test]
    fn version_and_help_stand_alone() {
        assert_eq!(
            informational(&args(&["--version"])),
            Some(format!("isolyn {}", env!("CARGO_PKG_VERSION")))
        );
        assert_eq!(informational(&args(&["--help"])), Some(USAGE.to_owned()));
        for other in [
            &[][..],
            &["--version", "--help"],
            &["check", "--version"],
            &["-V"],
        ] {
            assert_eq!(informational(&args(other)), None, "{other:?}");
        }
    }

    #[test]
    fn invalid_arguments_are_rejected() {
        for bad in [
            &[][..],
            &["run", "--config", "c.toml"],
            &[
                "run",
                "--config",
                "c.toml",
                "--request",
                "-",
                "--workload",
                "echo",
            ],
            &[
                "run",
                "--config",
                "c.toml",
                "--workload",
                "a",
                "--workload",
                "b",
            ],
            &[
                "run",
                "--config",
                "c.toml",
                "--workload",
                "a",
                "--require",
                "x",
            ],
            &[
                "run",
                "--config",
                "c.toml",
                "--workload",
                "a",
                "--timeout-ms",
                "-1",
            ],
            &[
                "run",
                "--config",
                "c.toml",
                "--workload",
                "a",
                "--require",
                "network=denied",
                "--require",
                "network=allowed",
            ],
            &["serve", "--config", "c.toml", "--listen", "localhost:80"],
            &["serve", "--config", "c.toml", "--workload", "a"],
            &["check"],
            &["check", "--config"],
            &["deploy", "--config", "c.toml"],
        ] {
            assert!(parse(&args(bad)).is_err(), "{bad:?}");
        }
    }
}
