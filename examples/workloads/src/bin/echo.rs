//! Returns its input unchanged. Used as the minimal workload in comparisons.
use std::process::ExitCode;

fn main() -> ExitCode {
    isolyn_example_workloads::run(isolyn_example_workloads::echo)
}
