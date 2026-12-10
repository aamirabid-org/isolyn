use std::time::{Duration, Instant};

use wasmtime::{Engine, InstancePre, Linker, Module, Trap};
use wasmtime_wasi::I32Exit;

use crate::backend::{Invocation, RunError, RunResult, RuntimeBackend};
use crate::deadline::DeadlineWorker;
use crate::output::Output;
use crate::profile::{self, State};
use crate::{
    Access, ArtifactKind, BackendCapabilities, CancellationToken, CapturedStream, Interruption,
    IsolationBoundary, Limits, MAX_INPUT_BYTES, MemoryAccounting, Outcome, Registration,
};

pub(crate) const WASMTIME_LIMITS: Limits = Limits {
    timeout: Duration::from_secs(3),
    memory_bytes: 64 * 1024 * 1024,
    output_bytes: 64 * 1024,
};

const CAPABILITIES: BackendCapabilities = BackendCapabilities {
    artifact: ArtifactKind::WasiPreview1,
    isolation: IsolationBoundary::InProcessWasm,
    memory: MemoryAccounting::GuestLinearMemory,
    deadline: Interruption::Cooperative,
    cancellation: Interruption::Cooperative,
    network: Access::Denied,
    host_filesystem: Access::Denied,
    limits: WASMTIME_LIMITS,
    max_input_bytes: MAX_INPUT_BYTES,
};

pub(crate) struct WasmtimeBackend {
    engine: Engine,
    linker: Linker<State>,
}

impl WasmtimeBackend {
    pub fn new() -> wasmtime::Result<Self> {
        let engine = profile::engine()?;
        let linker = profile::linker(&engine)?;
        Ok(Self { engine, linker })
    }
}

impl RuntimeBackend for WasmtimeBackend {
    type Prepared = InstancePre<State>;
    type PrepareError = &'static str;
    type StartError = std::io::Error;
    type Diagnostic = wasmtime::Error;

    fn capabilities(&self) -> &BackendCapabilities {
        &CAPABILITIES
    }

    fn prepare(
        &self,
        kind: ArtifactKind,
        bytes: &[u8],
    ) -> Result<(Self::Prepared, Registration), Self::PrepareError> {
        if kind != CAPABILITIES.artifact {
            return Err("artifact format is not supported by Wasmtime");
        }
        let started = Instant::now();
        let module = Module::from_binary(&self.engine, bytes)
            .map_err(|_| "invalid or unsupported Wasm binary")?;
        let compilation = started.elapsed();
        let instance = profile::prelink(&self.linker, &module)?;
        Ok((instance, Registration { compilation }))
    }

    fn execute(
        &mut self,
        artifact: &Self::Prepared,
        invocation: Invocation<'_>,
    ) -> Result<RunResult<Self::Diagnostic>, RunError<Self::StartError>> {
        let Invocation {
            input,
            limits,
            deadline,
            cancellation,
        } = invocation;
        if let Some(outcome) = interruption(deadline, cancellation) {
            return Ok(RunResult {
                outcome,
                exit_code: None,
                stdout: CapturedStream::default(),
                stderr: CapturedStream::default(),
                infrastructure_error: None,
            });
        }
        let output = Output::new(limits.output_bytes);
        let mut store = profile::store(
            &self.engine,
            input,
            &output,
            limits.memory_bytes,
            deadline,
            cancellation,
        );
        let worker =
            DeadlineWorker::start(&self.engine, deadline, cancellation).map_err(RunError::Start)?;
        let result = if interruption(deadline, cancellation).is_some() {
            Err(Trap::Interrupt.into())
        } else {
            artifact.instantiate(&mut store).and_then(|instance| {
                instance
                    .get_typed_func::<(), ()>(&mut store, "_start")?
                    .call(&mut store, ())
            })
        };
        let (outcome, exit_code, infrastructure_error) = classify(
            result,
            store.data().denied,
            interruption(deadline, cancellation),
        );
        if worker.finish().is_err() {
            return Err(RunError::CleanupFailed {
                original: outcome,
                cause: std::io::Error::other("deadline worker panicked"),
            });
        }
        drop(store);
        let mut output = output.lock().map_err(|_| RunError::CleanupFailed {
            original: outcome,
            cause: std::io::Error::other("output capture lock is poisoned"),
        })?;

        Ok(RunResult {
            outcome,
            exit_code,
            stdout: std::mem::take(&mut output.stdout),
            stderr: std::mem::take(&mut output.stderr),
            infrastructure_error,
        })
    }
}

fn interruption(deadline: Instant, cancellation: Option<&CancellationToken>) -> Option<Outcome> {
    if Instant::now() >= deadline {
        Some(Outcome::TimedOut)
    } else if cancellation.is_some_and(CancellationToken::is_cancelled) {
        Some(Outcome::Cancelled)
    } else {
        None
    }
}

fn classify(
    result: wasmtime::Result<()>,
    exhausted: bool,
    interruption: Option<Outcome>,
) -> (Outcome, Option<i32>, Option<wasmtime::Error>) {
    if let Some(outcome) = interruption {
        return (outcome, None, None);
    }
    if exhausted {
        return (Outcome::ResourceExhausted, None, None);
    }
    let Err(error) = result else {
        return (Outcome::Succeeded, Some(0), None);
    };
    if let Some(exit) = error.downcast_ref::<I32Exit>() {
        let outcome = if exit.0 == 0 {
            Outcome::Succeeded
        } else {
            Outcome::GuestFailed
        };
        return (outcome, Some(exit.0), None);
    }
    match error.downcast_ref::<Trap>() {
        Some(Trap::Interrupt) => (Outcome::TimedOut, None, None),
        Some(_) => (Outcome::GuestFailed, None, None),
        None => (Outcome::InfrastructureError, None, Some(error)),
    }
}
