use std::fmt::Debug;
use std::time::Instant;

use sha2::{Digest, Sha256};

use super::*;
use crate::wasmtime::{CheckedWasmtimeError, WasmtimeError, WasmtimeExecutor};
use crate::wasmtime_backend::WasmtimeBackend;

fn echo() -> Vec<u8> {
    wat::parse_str(include_str!("../../tests/fixtures/echo.wat")).unwrap()
}

fn assert_execution_conformance<B>(mut backend: B, kind: ArtifactKind, bytes: &[u8])
where
    B: RuntimeBackend,
    B::PrepareError: Debug,
    B::StartError: Debug,
{
    let mut limits = backend.capabilities().limits;
    let (artifact, _) = backend.prepare(kind, bytes).unwrap();
    limits.output_bytes = 2;

    let cancelled = CancellationToken::default();
    cancelled.cancel();
    let timed_out = backend
        .execute(
            &artifact,
            Invocation {
                input: b"unread".to_vec(),
                limits,
                deadline: Instant::now(),
                cancellation: Some(&cancelled),
            },
        )
        .unwrap();
    assert_eq!(timed_out.outcome, Outcome::TimedOut);
    assert_eq!(timed_out.exit_code, None);
    assert!(timed_out.stdout.bytes.is_empty());

    for (input, cancellation, expected, stdout, truncated) in [
        (
            b"unread".as_slice(),
            Some(&cancelled),
            Outcome::Cancelled,
            b"".as_slice(),
            false,
        ),
        (b"abc", None, Outcome::Succeeded, b"ab", true),
        (b"xy", None, Outcome::Succeeded, b"xy", false),
    ] {
        let result = backend
            .execute(
                &artifact,
                Invocation {
                    input: input.to_vec(),
                    limits,
                    deadline: Instant::now() + limits.timeout,
                    cancellation,
                },
            )
            .unwrap();
        assert_eq!(result.outcome, expected);
        assert_eq!(
            result.exit_code,
            (expected == Outcome::Succeeded).then_some(0)
        );
        assert_eq!(result.stdout.bytes, stdout);
        assert_eq!(result.stdout.truncated, truncated);
        assert!(result.stderr.bytes.is_empty());
        assert!(!result.stderr.truncated);
        assert!(result.infrastructure_error.is_none());
    }
}

#[test]
fn wasmtime_conforms_to_the_blocking_backend_contract() {
    let backend = WasmtimeBackend::new().unwrap();
    assert_eq!(backend.capabilities().artifact, ArtifactKind::WasiPreview1);
    assert!(backend.prepare(ArtifactKind::OciBundle, &echo()).is_err());
    assert!(
        backend
            .prepare(ArtifactKind::WasiPreview1, b"invalid")
            .is_err()
    );
    assert_execution_conformance(backend, ArtifactKind::WasiPreview1, &echo());
}

#[test]
fn checked_executor_rejects_unsupported_requirements_before_execution() {
    let mut executor = WasmtimeExecutor::new().unwrap();
    let wasm = echo();
    executor
        .register("echo", &wasm, Sha256::digest(&wasm).into())
        .unwrap();
    let limits = Limits::default();
    for requirement in [
        Requirement::Artifact(ArtifactKind::OciBundle),
        Requirement::Isolation(IsolationBoundary::GvisorSandbox),
        Requirement::Memory(MemoryAccounting::HostResidentMemory),
        Requirement::Memory(MemoryAccounting::WorkloadCgroupMemory),
        Requirement::Deadline(Interruption::SupervisorEnforced),
        Requirement::Cancellation(Interruption::SupervisorEnforced),
        Requirement::Network(Access::Allowed),
        Requirement::HostFilesystem(Access::Allowed),
    ] {
        assert!(matches!(
            executor.execute_checked("echo", b"never run".to_vec(), limits, &[requirement], None),
            Err(CheckedWasmtimeError::UnsupportedRequirement(rejected)) if rejected == requirement
        ));
    }

    let required = [
        Requirement::Artifact(ArtifactKind::WasiPreview1),
        Requirement::Isolation(IsolationBoundary::InProcessWasm),
        Requirement::Memory(MemoryAccounting::GuestLinearMemory),
        Requirement::Deadline(Interruption::Cooperative),
        Requirement::Cancellation(Interruption::Cooperative),
        Requirement::Network(Access::Denied),
        Requirement::HostFilesystem(Access::Denied),
    ];
    assert!(
        required
            .iter()
            .all(|&requirement| executor.capabilities().supports(requirement))
    );
    let unsupported_limit = Limits {
        memory_bytes: limits.memory_bytes + 1,
        ..limits
    };
    assert!(matches!(
        executor.execute_checked("echo", vec![], unsupported_limit, &required, None),
        Err(CheckedWasmtimeError::Execution(
            WasmtimeError::InvalidLimits
        ))
    ));
    let result = executor
        .execute_checked("echo", b"run".to_vec(), limits, &required, None)
        .unwrap();
    assert_eq!(result.outcome, Outcome::Succeeded);
    assert_eq!(result.stdout.bytes, b"run");
}
