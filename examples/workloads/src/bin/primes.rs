//! Isolated computation: count the primes below N with a sieve of N bytes.
//! Large N exercises the memory limit; a short deadline exercises the timeout.
use std::process::ExitCode;

fn main() -> ExitCode {
    isolyn_example_workloads::run(isolyn_example_workloads::primes)
}
