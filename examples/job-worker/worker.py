"""A job-queue worker that runs each job through a local Isolyn service.

Standard library only. Worker threads take jobs from a queue and submit them
to `POST /v1/executions`. The service decides where each job runs: Wasmtime,
or a gVisor sandbox when the job requires one and the host provides it. The
worker decides what happens to the job afterwards:

  done                    the job succeeded
  requeue                 queue_full or admission_timed_out: the service is
                          at capacity; wait and submit again (backpressure)
  dead_letter:invalid_input  the workload rejected the input; retrying will not help
  dead_letter:limits      timed out or ran out of memory under its limits
  dead_letter:refused     policy refused the job before it ran, for example
                          because it requires gVisor and this host has none
  halt                    the service reports a problem with the host itself,
                          such as unconfirmed cleanup; stop and alert

    python3 worker.py --isolyn ../../target/release/isolyn \
        --config ../workloads/target/wasm32-wasip1/release/job-worker-portable.toml \
        --mode portable --check
"""

import argparse
import base64
import json
import os
import pathlib
import queue
import signal
import subprocess
import sys
import threading
import time
import urllib.error
import urllib.request

HERE = pathlib.Path(__file__).resolve().parent
URL = os.environ.get("ISOLYN_URL", "http://127.0.0.1:7343")
MAX_SUBMISSIONS = 12


def call(method, path, body=None, timeout=30):
    data = None if body is None else json.dumps(body).encode()
    request = urllib.request.Request(URL + path, data=data, method=method)
    if data is not None:
        request.add_header("Content-Type", "application/json")
    try:
        with urllib.request.urlopen(request, timeout=timeout) as response:
            return response.status, json.load(response)
    except urllib.error.HTTPError as error:
        return error.code, json.load(error)


def classify(status, result):
    """Maps one service response to the worker's next step."""
    if status == 200:
        outcome = result["outcome"]
        if outcome == "succeeded":
            return "done"
        if outcome == "guest_failed":
            return "dead_letter:invalid_input"
        if outcome in ("timed_out", "resource_exhausted"):
            return "dead_letter:limits"
        if outcome == "cancelled":
            return "requeue"
        # infrastructure_error, including cleanup_failed.
        return "halt"
    code = result["error"]["code"]
    if code in ("queue_full", "admission_timed_out"):
        return "requeue"
    if code in ("capacity_quarantined", "runtime_unavailable", "internal_error", "shutting_down"):
        return "halt"
    # no_eligible_runtime, conflicting_requirements, unknown_workload,
    # invalid_request and other rejections of the job itself.
    return "dead_letter:refused"


class Worker:
    def __init__(self, jobs, threads):
        self.pending = queue.Queue()
        for job in jobs:
            self.pending.put(job)
        self.threads = threads
        self.results = {}
        self.requeues = 0
        self.halted = threading.Event()
        self.lock = threading.Lock()

    def run(self):
        workers = [threading.Thread(target=self.loop) for _ in range(self.threads)]
        for thread in workers:
            thread.start()
        for thread in workers:
            thread.join()

    def loop(self):
        while not self.halted.is_set():
            try:
                job = self.pending.get_nowait()
            except queue.Empty:
                return
            self.process(job)

    def process(self, job):
        body = {
            "workload": job["workload"],
            "input_base64": base64.b64encode(job["input"].encode()).decode(),
            "limits": job.get("limits", {}),
            "requirements": job.get("requirements", {}),
        }
        for submission in range(1, MAX_SUBMISSIONS + 1):
            status, result = call("POST", "/v1/executions", body)
            disposition = classify(status, result)
            if disposition != "requeue":
                break
            with self.lock:
                self.requeues += 1
            # Back off with jitter-free exponential delay, capped at 1 s.
            time.sleep(min(1.0, 0.05 * 2 ** submission))
        else:
            disposition = "dead_letter:retries_exhausted"
        with self.lock:
            self.results[job["id"]] = (disposition, status, result, submission)
        if disposition == "halt":
            self.halted.set()


def start_service(binary, config):
    service = subprocess.Popen(
        [binary, "serve", "--config", config],
        env={"PATH": os.environ.get("PATH", "/usr/bin:/bin")},
        stderr=subprocess.PIPE,
        text=True,
    )
    deadline = time.monotonic() + 30
    while time.monotonic() < deadline:
        if service.poll() is not None:
            return None, service.returncode, service.stderr.read()
        try:
            status, health = call("GET", "/v1/health", timeout=1)
            if status == 200:
                return service, health, ""
        except OSError:
            time.sleep(0.1)
    service.kill()
    sys.exit("isolyn serve did not become healthy within 30 s")


def stop_service(service):
    service.send_signal(signal.SIGTERM)
    try:
        status = service.wait(timeout=60)
    except subprocess.TimeoutExpired:
        service.kill()
        return -1, service.stderr.read()
    return status, service.stderr.read()


def describe(status, result):
    if status != 200:
        line = f"HTTP {status} {result['error']['code']}"
        decision = result.get("decision")
        if decision:
            line += " (" + ", ".join(f"{c['runtime']}: {c['status']}" for c in decision["candidates"]) + ")"
        return line
    line = f"{result['outcome']} on {result['decision']['selected']}"
    if "elapsed_us" in result:
        line += f" in {result['elapsed_us'] / 1000:.1f} ms"
    stdout = base64.b64decode(result.get("stdout_base64", "")).decode("utf-8", "replace").strip()
    stderr = base64.b64decode(result.get("stderr_base64", "")).decode("utf-8", "replace").strip()
    if stdout:
        line += f": {stdout[:160]}"
    if stderr:
        line += f" [stderr: {stderr[:160]}]"
    return line


def check(job, mode, disposition, status, result):
    expect = job["expect"].get(mode, job["expect"])
    problems = []
    if disposition != expect["disposition"]:
        problems.append(f"disposition: expected {expect['disposition']}, got {disposition}")
    if "status" in expect and status != expect["status"]:
        problems.append(f"HTTP status: expected {expect['status']}, got {status}")
    if status == 200:
        if "runtime" in expect and result["decision"]["selected"] != expect["runtime"]:
            problems.append(f"runtime: expected {expect['runtime']}, got {result['decision']['selected']}")
        if "outcome" in expect and result["outcome"] != expect["outcome"]:
            problems.append(f"outcome: expected {expect['outcome']}, got {result['outcome']}")
        if "stdout" in expect:
            stdout = base64.b64decode(result.get("stdout_base64", "")).decode("utf-8", "replace")
            if stdout != expect["stdout"]:
                problems.append(f"stdout: expected {expect['stdout']!r}, got {stdout!r}")
    else:
        if "outcome" in expect and result["error"]["code"] != expect["outcome"]:
            problems.append(f"error code: expected {expect['outcome']}, got {result['error']['code']}")
        if "gvisor" in expect:
            candidates = {c["runtime"]: c["status"] for c in result.get("decision", {}).get("candidates", [])}
            if candidates.get("gvisor") != expect["gvisor"]:
                problems.append(f"gvisor candidate: expected {expect['gvisor']}, got {candidates.get('gvisor')}")
    return problems


def simulated_cleanup_failure():
    """SIMULATED. Unconfirmed cleanup cannot be produced safely by this
    example. This is the documented response shape, used only to show what
    the worker does with it; README.md links the real fault-injection runs."""
    simulated = {
        "execution_id": "simulated",
        "workload": "csv-to-json",
        "decision": {"selected": "gvisor", "candidates": []},
        "outcome": "infrastructure_error",
        "original_outcome": "timed_out",
        "error": {"code": "cleanup_failed", "message": "simulated for the example"},
        "admission_us": 0,
    }
    return classify(200, simulated)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--isolyn", required=True, help="path to the isolyn binary")
    parser.add_argument("--config", required=True, help="configuration from make-config.py")
    parser.add_argument("--mode", required=True, choices=["portable", "mixed"])
    parser.add_argument("--threads", type=int, default=6)
    parser.add_argument("--check", action="store_true", help="fail on any difference from jobs.json")
    arguments = parser.parse_args()

    jobs = json.loads((HERE / "jobs.json").read_text())["jobs"]
    service, health, log = start_service(arguments.isolyn, arguments.config)
    if service is None:
        print(f"isolyn serve refused to start (exit status {health}):\n{log.strip()}")
        sys.exit(1)
    runtimes = ", ".join(f"{r['runtime']} x{r['workers']}" for r in health["runtimes"])
    print(f"service: {health['status']}; {runtimes}; "
          f"{health['max_in_flight']} running + {health['max_queued']} queued at most")

    failures = 0
    try:
        started = time.monotonic()
        worker = Worker(jobs, arguments.threads)
        worker.run()
        print(f"{len(jobs)} jobs in {time.monotonic() - started:.1f} s with {arguments.threads} threads; "
              f"{worker.requeues} submissions met backpressure and were requeued\n")
        for job in jobs:
            if job["id"] not in worker.results:
                print(f"[{job['id']}] not processed: the worker halted")
                failures += 1
                continue
            disposition, status, result, submissions = worker.results[job["id"]]
            print(f"[{job['id']}] {disposition} after {submissions} submission(s): {describe(status, result)}")
            if arguments.check:
                for problem in check(job, arguments.mode, disposition, status, result):
                    failures += 1
                    print(f"    CHECK FAILED: {problem}")
        if arguments.check and worker.requeues == 0:
            failures += 1
            print("    CHECK FAILED: the burst of report jobs met no backpressure")

        status, health = call("GET", "/v1/health")
        print(f"\nafter the queue drained: {health['status']}, in_flight {health['in_flight']}, "
              f"queued {health['queued']}, quarantined {health['quarantined']}")
        if arguments.check and (health["status"], health["in_flight"], health["quarantined"]) != ("ok", 0, 0):
            failures += 1
            print("    CHECK FAILED: capacity was not fully released")
    finally:
        exit_status, log = stop_service(service)
    print(f"isolyn serve exited with status {exit_status} after SIGTERM")
    if arguments.check and exit_status != 0:
        failures += 1
        print(f"    CHECK FAILED: expected a clean shutdown\n{log}")

    simulated = simulated_cleanup_failure()
    print(f"\nSIMULATED, not produced by this run: cleanup_failed -> {simulated}")
    if arguments.check and simulated != "halt":
        failures += 1
        print("    CHECK FAILED: cleanup_failed must halt the worker")

    if arguments.check:
        print(f"\n{len(jobs)} jobs checked ({arguments.mode}), {failures} differences")
        sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
