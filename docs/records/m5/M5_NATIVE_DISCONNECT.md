# M5: intermittent native disconnect failure

Status: **root cause identified, corrected and verified** (§5). This was designated an M5 release blocker at checkpoint C1.

## 1. Symptom

Run [48698071331](https://github.com/aamirabid-org/isolyn/actions/runs/48698071331)
(revision `00aa311`) failed `native_http_matches_cli_and_cancels_on_disconnect`
with "capacity was not released": 10 s after the client disconnected from a
running native execution, `/v1/health` still reported `in_flight` 1. The same
test passed in the runs before and after it, and six times in run
[48700306392](https://github.com/aamirabid-org/isolyn/actions/runs/48700306392)
with capacity back in 22–34 ms
([log](../../benchmarks/m5-native-disconnect-repeats-linux-amd64-48700306392.log)).
The failing run predates the diagnostics, so its log
([excerpt](../../benchmarks/m5-native-disconnect-failure-linux-amd64-48698071331.log))
shows only the assertion.

## 2. Hypotheses examined

| Hypothesis | Finding |
|---|---|
| hyper does not report the disconnect | Read hyper 1.13.1 (`proto/h1/dispatch.rs`, `conn.rs`): once the request body is consumed, the connection is in `KeepAlive/Init`, `mid_message_detect_eof` registers a socket read, and end-of-file returns an error that drops the service future, which cancels the token. The only path that defers detection is unread bytes in the buffer, the documented pipelining limitation (L9); the test sends none. |
| A service thread blocks | The test harness drains server stderr continuously; the admission lock is never held across an execution; the two async workers make no blocking calls other than short log writes. |
| The launcher misses the token | Every wait in the launcher goes through `Monitor::check`, polled every 2 ms. Cleanup is bounded at about 7–8 s, so a full 10 s stall needed something else. |
| Cleanup fails and capacity stays charged | **Confirmed** (§3). |

The decisive evidence came from the startup-cancellation test added in
`ce1e167`. In run
[48702067893](https://github.com/aamirabid-org/isolyn/actions/runs/48702067893),
a cancellation 5 ms after submission ended
`CleanupFailed { original: Cancelled, cause: "native workload cgroup remained after delete" }`
([log](../../benchmarks/m5-native-startup-cancel-failure-linux-amd64-48702067893.log)).
The lifecycle diagnostics show the workload cgroup existing with
`populated 0` and no processes before the cgroup kill, and still present
after `runsc delete --force`.

## 3. Root cause

runsc creates the workload cgroup from the bundle's `cgroupsPath` early in
`runsc create`. A cancellation observed while `create` is running kills it
(`process::run_control` reaps the child). If that happens before runsc has
recorded the sandbox in its state directory, `runsc delete --force` has
nothing to delete, and the cgroup it created stays behind, empty.

Isolyn's cleanup then refused, correctly, to confirm cleanup: the cgroup
still existed. The execution ended `CleanupFailed`, the worker was retired
and its capacity stayed charged (the engine's lease keeps a slot charged on
any unconfirmed cleanup). Over HTTP that is exactly the observed symptom:
`in_flight` stays at 1. The disconnect test cancels as soon as the workload
cgroup is populated, which is during `runsc create`, so it hit the window
only occasionally.

Isolation was not weakened: no process escaped, and the failure was a
fail-closed refusal that cost capacity.

## 4. Correction and regression test

`09c738a`: after the runtime deletes, cleanup removes the per-execution
cgroup itself when it is unpopulated (`checks::remove_empty_group`, a plain
`rmdir`). Isolyn chose the path, which is unique per execution and checked
unused before start. The kernel refuses to remove a group that still holds
processes or child groups, so those cases still fail cleanup; the injected
child-group fault test (`managed_native_cgroup_removal_failure_retires_worker_and_retains_global_capacity`)
continues to expect `CleanupFailed`.

Tests:

- `native_cancellation_while_runsc_creates_the_cgroup_cleans_up` cancels 40
  executions the instant the workload cgroup appears, plus 0–1.4 ms. Each must
  end `Cancelled` within 3 s, leave no scratch or cgroup, and leave no process
  running the pinned runsc binary; the worker must then run a normal
  execution. Committed before the correction (`0d2e0d5`), it failed on its
  first iteration in run
  [48703249343](https://github.com/aamirabid-org/isolyn/actions/runs/48703249343)
  ([log](../../benchmarks/m5-native-cgroup-orphan-before-fix-linux-amd64-48703249343.log)).
- `native_disconnects_throughout_startup_release_capacity_and_spare_peers`
  abandons 120 HTTP requests at 0–119 ms (alternating fragmented and single
  writes), then 40 more while a peer execution runs on the second worker.
  Capacity must return within 3 s each time, the peer must succeed, nothing
  may be left behind, and the service log must show every abandoned
  execution cancelled, none timed out.
- `only_an_empty_workload_group_is_removed` (unit test).
- The service now logs `execution id=… cancelled: client disconnected` when a
  dropped request cancels its execution, and the Wasmtime disconnect test
  asserts that line.

## 5. Verification

Native run
[48705306765](https://github.com/aamirabid-org/isolyn/actions/runs/48705306765)
on `09c738a`
([result lines](../../benchmarks/m5-native-linux-amd64-48705306765-results.log)):

| Check | Result |
|---|---|
| Mechanism test, 40 cancellations as runsc creates the cgroup | 40/40 `Cancelled`; 38 landed while the cgroup had no process; no scratch, cgroup or runsc process left; the worker then served a normal execution |
| Startup cancellation at 0–160 ms (library) | all `Cancelled`, 16–187 ms, clean |
| HTTP sweep, 120 disconnects at 0–119 ms | capacity back in median 21.0 ms, max 26.7 ms |
| HTTP, 40 disconnects with a peer running | peer succeeded 40/40; capacity back in median 50.4 ms, max 85.0 ms |
| Service log | 160 of 160 abandoned executions cancelled; none timed out |
| Original disconnect test, 6 runs | released in 20.9–41.2 ms |
| Child-group fault (cleanup must still fail) | `CleanupFailed`, original `Cancelled`, worker retired, capacity retained |
| Every native suite | 17/17 engine tests, 3/3 interface tests, conformance, benchmarks: pass |

The fault test's cause changed from the cgroup check to
`runsc delete sandbox failed (exit status: 128)`: with a child group pinned,
runsc's own delete now reports the failure first. Both are fail-closed.

Residual risk: the window is narrow and timing-dependent. The mechanism
test reaches it 38 times in 40 on this runner; other kernels or runsc
releases could move it. The test stays in the native suite for every run.

## 6. A separate intermittent failure: health ahead of admission

Linux verification run
[48773902622](https://github.com/aamirabid-org/isolyn/actions/runs/48773902622)
on `a8db6bf` failed once in the Wasmtime test
`http::client_disconnect_cancels_execution_and_returns_capacity_after_cleanup`
([log](../../benchmarks/m5-linux-amd64-48773902622-health-slot-failure.log)). The
disconnect was detected, the execution was cancelled and capacity was
released; the follow-up request was rejected with `503` (`queue_full`).

Cause: `/v1/health` reported the engine's in-flight count, which drops when
the engine returns. The service's own execution slot is released a moment
later, after the result is logged on the blocking thread. The test waited for
health to show `in_flight` 0 and then sent its request inside that window.
No capacity leaked; health reported it free slightly before the service
could admit.

Correction: health now counts an execution until its service slot is
released (`in_flight` is the larger of the engine's count and the slots held
minus those queued). The unit test
`cli::http::tests::health_counts_an_execution_until_its_service_slot_is_released`
holds a slot with no engine execution and fails without the correction
(health reported 0) and passes with it. The integration test that failed is
unchanged. The [API reference](../../reference/api.md) states the counting rule. This is a
different mechanism from the native disconnect blocker in §3, which is
unaffected.

Final regression on `4a94c23`: Linux verification
[48779079501](https://github.com/aamirabid-org/isolyn/actions/runs/48779079501) passed on AMD64 and ARM64, including the new
unit test and the integration test that had failed; native verification
[48779087576](https://github.com/aamirabid-org/isolyn/actions/runs/48779087576) passed 17 of 17 native tests, cancelled 160
of 160 startup disconnects (release median 28.7 ms, maximum 608 ms) and
released capacity in 31.7–55.5 ms over the six disconnect repeats.

