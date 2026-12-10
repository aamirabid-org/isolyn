# M1 security review

## WASI Preview 1 host calls

Reviewed the `wasmtime-wasi` 48.0.11 Preview 1 implementation and configuration. Registration rejects imports outside the Preview 1 namespace, unresolved imports and `poll_oneoff`. Each store exposes memory-backed stdio and starts without inherited arguments, environment, directories, files or sockets. The engine disables component execution, GC, multiple linear memories and 64-bit memories. Wasmtime's threads feature is absent. [Pinned WASI implementation](https://github.com/bytecodealliance/wasmtime/blob/v48.0.11/crates/wasi/src/p1.rs)

| Operations | Reachable work and limits |
|---|---|
| `args_*`, `environ_*` | Report empty vectors and perform bounded writes to guest memory. |
| `clock_res_get`, `clock_time_get` | Read native clock data. `poll_oneoff`, the interface's blocking clock and descriptor wait, is unavailable. |
| `fd_read`, `fd_write` | Scan guest iovecs and use in-memory streams. Input is at most 1 MiB. The adapter processes writes in chunks and capture retains at most 64 KiB across both streams. Guest iovec traversal and runtime buffering take work even if output is discarded. |
| `fd_close`, `fd_renumber`, `fd_fdstat_*`, `fd_filestat_*` | Inspect, change or close existing descriptors. With this builder the only resources available to those operations are the three memory-backed streams. File-only suboperations fail. |
| `fd_advise`, `fd_allocate`, `fd_datasync`, `fd_pread`, `fd_pwrite`, `fd_prestat_*`, `fd_readdir`, `fd_seek`, `fd_sync`, `fd_tell`, `path_*` | No file or directory descriptors are supplied. These operations can still validate or copy guest arguments before rejecting unavailable descriptors. |
| `sock_accept`, `sock_recv`, `sock_send`, `sock_shutdown` | The pinned Preview 1 implementations return descriptor or socket errors. There is no socket creation or connect import in this interface. TCP, UDP and name lookup are also disabled in the context. |
| `random_get` | Native randomness and guest-memory writes, capped at 64 KiB per request. |
| `proc_exit`, `proc_raise`, `sched_yield` | A valid `proc_exit` returns the guest status. `proc_raise` is unsupported and `sched_yield` is a no-op in this implementation. |

Store hooks check deadline and cancellation on host-call entry and return, the output writer checks each chunk, and an engine epoch interrupts running Wasm at Wasmtime interruption points. None of these mechanisms can forcibly stop an in-flight native host call, a compiler pass, a runtime task or an OS stall. Trace subscribers and the host scheduler can add time. The Windows, macOS and Linux runtime behavior of every host call has not been independently tested.

## Compilation, cleanup and process isolation

The source size, artifact count and aggregate source budget limit what an operator can register. Wasmtime performs binary validation and JIT compilation together before Isolyn checks command metadata and import compatibility. Wasm source bytes cannot predict generated code size, compiler peak memory or compile time. The in-process registry retains compiled artifacts for the executor lifetime. Operators should keep registration away from untrusted upload paths.

After interruption or a trap, the call joins the deadline worker and drops the guest store. Wasmtime also owns an ambient Tokio runtime shared by synchronous calls. Dropping stream resources requests abort of their internal adapter tasks. The library cannot individually reap those tasks or reclaim the ambient runtime. Registered code and inactive engines remain available for later executions. Each concurrently active executor can allocate its own guest memory and host resources.

Hard host-level guarantees require a separate, supervisor-owned process boundary. On Linux a worker could run with cgroup v2 memory, swap, PID and CPU limits, an external wall-clock watchdog, and kill and reap confirmation. Compilation would need to run within a separately measured bound too. A process boundary would contain guest-triggered crashes in that process, subject to the host kernel and sandbox configuration. M1 implements the in-process profile only. Hard RSS and native-code deadline guarantees are unsupported.

## Dependencies

Cargo resolves 189 packages including Isolyn across locked targets. Direct Wasmtime features are `cranelift` and `call-hook`. The former compiles modules and the latter provides the host-call checks. The WASI `p1` feature requires `p2` and brings in Wasmtime's component, async, runtime and standard-library support. Tokio is used for the capture adapter's `AsyncWrite`; Isolyn enables no Tokio defaults.

RustSec cargo-audit 0.23.0 exited successfully with zero findings against the December 10, 2026 advisory database snapshot below. The Cargo metadata license inventory had no missing declarations. It includes MIT, Apache-2.0, Apache-2.0 with LLVM exception, BSD-2-Clause, BSD-3-Clause, Unicode-3.0 and Zlib declarations. `r-efi` offers MIT or Apache-2.0 alongside LGPL-2.1-or-later. `encoding_rs` declares a BSD-3-Clause obligation alongside its Apache-2.0 or MIT choice. Distribution notices and a release review remain pending. [RustSec database snapshot](https://github.com/RustSec/advisory-db/tree/b6bd079d7ce4e1ea314929f0f34728f9a4bef488)

```sh
cargo audit --db /path/to/advisory-db --no-fetch
cargo metadata --locked --format-version 1
cargo tree --locked -e features -i wasmtime
```
