//! misbehave: a deliberately badly behaved plugin for the demonstration.
//! The first word of its input picks what it does:
//!   state  count calls in a static and look at the host environment
//!   alloc  allocate memory until something stops it
//!   spin   loop forever
//!   flood  write far more output than any caller wants
use std::io::{Read, Write};
use std::sync::atomic::{AtomicUsize, Ordering};

static CALLS: AtomicUsize = AtomicUsize::new(0);

fn main() {
    let mut input = String::new();
    let _ = std::io::stdin().read_to_string(&mut input);
    match input.split_whitespace().next().unwrap_or("") {
        "state" => {
            let calls = CALLS.fetch_add(1, Ordering::SeqCst) + 1;
            println!("calls seen by this instance: {calls}");
            println!("environment variables: {}", std::env::vars().count());
            match std::fs::read_to_string("/etc/passwd") {
                Ok(text) => println!("/etc/passwd: read {} bytes", text.len()),
                Err(error) => println!("/etc/passwd: {error}"),
            }
            match std::fs::read_dir(".") {
                Ok(entries) => println!("current directory: {} entries", entries.count()),
                Err(error) => println!("current directory: {error}"),
            }
        }
        "alloc" => {
            let mut hoard: Vec<Vec<u8>> = Vec::new();
            loop {
                hoard.push(vec![1; 1 << 20]);
            }
        }
        "spin" => {
            let mut n: u64 = 0;
            loop {
                n = std::hint::black_box(n.wrapping_add(1));
            }
        }
        "flood" => {
            let line = [b'x'; 1023];
            let mut out = std::io::stdout().lock();
            for _ in 0..4096 {
                if out
                    .write_all(&line)
                    .and_then(|()| out.write_all(b"\n"))
                    .is_err()
                {
                    break;
                }
            }
        }
        other => {
            eprintln!("unknown mode {other:?}");
            std::process::exit(1);
        }
    }
}
