//! Isolated computation: count the primes below N with a sieve of N bytes.
//! Large N exercises the memory limit; a short deadline exercises the timeout.
use std::io::{self, Read};
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).ok();
    let Ok(limit) = input.trim().parse::<usize>() else {
        eprintln!("expected a decimal integer, got {:?}", input.trim());
        return ExitCode::from(2);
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
    println!("{count}");
    ExitCode::SUCCESS
}
