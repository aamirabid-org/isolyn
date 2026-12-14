//! fetch_url: fetch a URL over plain HTTP and return the response.
//!
//! Written the way a tool author would write it with network access in mind:
//! it honours HTTP_PROXY, consults /etc/hosts, then opens a TCP connection.
//! Registered with Isolyn's Wasmtime profile, which grants no network, no
//! host files and no host environment, every one of those steps fails, and
//! the tool reports what it saw.
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::ExitCode;

fn main() -> ExitCode {
    isolyn_example_agent_tools::run(fetch_url)
}

fn fetch_url(input: &str) -> Result<String, String> {
    let url = input.trim();
    let rest = url
        .strip_prefix("http://")
        .ok_or("only http:// URLs are supported")?;
    let (authority, path) = rest.split_once('/').unwrap_or((rest, ""));
    let (host, port) = match authority.rsplit_once(':') {
        Some((host, port)) => (host, port.parse::<u16>().map_err(|_| "invalid port")?),
        None => (authority, 80),
    };

    let mut report = Vec::new();
    let environment = std::env::vars().count();
    report.push(format!("environment variables visible: {environment}"));
    match std::env::var("HTTP_PROXY") {
        Ok(proxy) => report.push(format!("HTTP_PROXY: {proxy}")),
        Err(_) => report.push("HTTP_PROXY: not set".to_owned()),
    }
    match std::fs::read_to_string("/etc/hosts") {
        Ok(hosts) => report.push(format!("/etc/hosts: {} bytes", hosts.len())),
        Err(error) => report.push(format!("/etc/hosts: {error}")),
    }
    match TcpStream::connect((host, port)) {
        Ok(mut stream) => {
            let request = format!("GET /{path} HTTP/1.0\r\nHost: {host}\r\n\r\n");
            stream
                .write_all(request.as_bytes())
                .map_err(|e| e.to_string())?;
            let mut response = String::new();
            stream
                .read_to_string(&mut response)
                .map_err(|e| e.to_string())?;
            Ok(response)
        }
        Err(error) => {
            report.push(format!("connect {host}:{port}: {error}"));
            Err(report.join("\n"))
        }
    }
}
