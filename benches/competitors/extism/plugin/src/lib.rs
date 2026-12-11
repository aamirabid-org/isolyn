//! The example workloads as Extism plugin exports, for the M5 comparison
//! (docs/records/m5/M5_C1_COMPETITORS.md). The logic is the same library the WASI
//! command binaries use; only the entry point differs.
use extism_pdk::{FnResult, WithReturnCode, plugin_fn};
use isolyn_example_workloads as workloads;

fn call(workload: fn(&[u8]) -> Result<Vec<u8>, String>, input: Vec<u8>) -> FnResult<Vec<u8>> {
    workload(&input).map_err(|message| WithReturnCode::new(extism_pdk::Error::msg(message), 2))
}

#[plugin_fn]
pub fn echo(input: Vec<u8>) -> FnResult<Vec<u8>> {
    call(workloads::echo, input)
}

#[plugin_fn]
pub fn csv_to_json(input: Vec<u8>) -> FnResult<Vec<u8>> {
    call(workloads::csv_to_json, input)
}

#[plugin_fn]
pub fn primes(input: Vec<u8>) -> FnResult<Vec<u8>> {
    call(workloads::primes, input)
}

#[plugin_fn]
pub fn order_router(input: Vec<u8>) -> FnResult<Vec<u8>> {
    call(workloads::order_router, input)
}

/// Never returns: checks that the host's deadline stops a running guest.
#[plugin_fn]
pub fn spin(_input: Vec<u8>) -> FnResult<Vec<u8>> {
    let mut n = 0u64;
    loop {
        n = std::hint::black_box(n.wrapping_add(1));
    }
}

/// Tries an outbound HTTP request through the host; the manifest allows no
/// hosts, so this must fail.
#[plugin_fn]
pub fn network(_input: Vec<u8>) -> FnResult<Vec<u8>> {
    let request = extism_pdk::HttpRequest::new("http://example.com/");
    let response = extism_pdk::http::request::<()>(&request, None)?;
    Ok(format!("status {}\n", response.status_code()).into_bytes())
}
