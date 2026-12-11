//! Cross-interface conformance and HTTP service boundary tests. Each case runs
//! through the library engine, `isolyn run` and `isolyn serve`, and every
//! interface must agree with the same expectation.
#![cfg(unix)]

mod config;
mod conformance;
mod http;
#[cfg(target_os = "linux")]
mod native;
mod schema;
mod support;
