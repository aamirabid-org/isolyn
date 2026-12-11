//! Workflow automation: route one order event to the actions a workflow
//! engine should take. The guest decides; the host application acts.
use std::process::ExitCode;

fn main() -> ExitCode {
    isolyn_example_workloads::run(isolyn_example_workloads::order_router)
}
