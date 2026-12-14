"""Replays fixture tool calls through Isolyn, as an agent loop would.

Starts `isolyn serve` with the given configuration, sends every call in
fixtures/tool_calls.json through tool_runner.run_tool_call, prints what the
agent loop would do with each result, then stops the service and requires a
clean shutdown. With --check it also compares each result with the fixture's
expectations and exits 1 on any difference.

    python3 agent_demo.py --isolyn ../../target/release/isolyn \
        --config tools/target/wasm32-wasip1/release/isolyn.toml --check

No model is involved. FixtureModel below stands where a model's tool-call loop
plugs in; see README.md.
"""

import argparse
import json
import os
import pathlib
import signal
import subprocess
import sys
import time

import tool_runner

HERE = pathlib.Path(__file__).resolve().parent

# Set on the service process only, to show that tools do not inherit it.
SERVICE_ENVIRONMENT = {
    "HTTP_PROXY": "http://proxy.internal:3128",
    "AGENT_API_KEY": "example-secret-the-tools-never-see",
}


class FixtureModel:
    """Stands in for a model. A real integration implements the same two
    methods on top of its provider's tool-calling API: next_tool_call returns
    the model's next requested call (or None when it has answered), and
    observe passes back what the tool runner decided."""

    def __init__(self, calls):
        self.calls = list(calls)
        self.observations = []

    def next_tool_call(self):
        return self.calls.pop(0) if self.calls else None

    def observe(self, call, result):
        self.observations.append((call, result))


def expand(value):
    """Builds large fixture strings: {"repeat": S, "times": N}."""
    if isinstance(value, dict) and set(value) == {"repeat", "times"}:
        return value["repeat"] * value["times"]
    if isinstance(value, dict):
        return {key: expand(item) for key, item in value.items()}
    return value


def start_service(binary, config):
    environment = {"PATH": os.environ.get("PATH", "/usr/bin:/bin"), **SERVICE_ENVIRONMENT}
    service = subprocess.Popen(
        [binary, "serve", "--config", config],
        env=environment,
        stderr=subprocess.PIPE,
        text=True,
    )
    deadline = time.monotonic() + 15
    while time.monotonic() < deadline:
        if service.poll() is not None:
            sys.exit(f"isolyn serve exited with {service.returncode}:\n{service.stderr.read()}")
        try:
            status, health = tool_runner.call_isolyn("GET", "/v1/health", timeout=1)
            if status == 200:
                return service, health
        except OSError:
            time.sleep(0.1)
    service.kill()
    sys.exit("isolyn serve did not become healthy within 15 s")


def stop_service(service):
    service.send_signal(signal.SIGTERM)
    try:
        status = service.wait(timeout=30)
    except subprocess.TimeoutExpired:
        service.kill()
        return -1, service.stderr.read()
    return status, service.stderr.read()


def check(call, result):
    """Returns the list of differences from the fixture's expectations."""
    expect = call["expect"]
    detail = result.detail
    problems = []
    observed = {
        "status": result.status,
        "outcome": result.outcome,
        "action": result.action,
    }
    for key in ("status", "outcome", "action"):
        if key in expect and expect[key] != observed[key]:
            problems.append(f"{key}: expected {expect[key]!r}, got {observed[key]!r}")
    if "content_equals" in expect and result.content != expect["content_equals"]:
        problems.append(f"content: expected {expect['content_equals']!r}, got {result.content!r}")
    for fragment in expect.get("content_contains", []):
        if fragment not in result.content:
            problems.append(f"content does not contain {fragment!r}: {result.content!r}")
    if "stdout_truncated" in expect and detail.get("stdout_truncated", False) != expect["stdout_truncated"]:
        problems.append(f"stdout_truncated: expected {expect['stdout_truncated']}")
    if "stdout_bytes" in expect:
        import base64

        size = len(base64.b64decode(detail.get("stdout_base64", "")))
        if size != expect["stdout_bytes"]:
            problems.append(f"stdout bytes: expected {expect['stdout_bytes']}, got {size}")
    return problems


def simulated_cleanup_failure():
    """SIMULATED. A cleanup_failed result cannot be produced safely here; this
    is the documented response shape, used only to show how the runner maps
    it. Real fault-injection evidence is linked from README.md."""
    simulated = {
        "execution_id": "simulated",
        "workload": "html-to-text",
        "decision": {"selected": "wasmtime", "candidates": []},
        "outcome": "infrastructure_error",
        "original_outcome": "timed_out",
        "error": {"code": "cleanup_failed", "message": "simulated for the example"},
        "admission_us": 0,
    }
    return tool_runner.to_tool_result(200, simulated, tool_runner.TOOLS["html_to_text"])


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--isolyn", required=True, help="path to the isolyn binary")
    parser.add_argument("--config", required=True, help="operator configuration from make-config.py")
    parser.add_argument("--check", action="store_true", help="fail on any difference from the fixtures")
    arguments = parser.parse_args()

    fixtures = json.loads((HERE / "fixtures" / "tool_calls.json").read_text())["calls"]
    service, health = start_service(arguments.isolyn, arguments.config)
    print(f"service: {health['status']}, {health['max_in_flight']} slots, {health['max_queued']} queue positions")

    model = FixtureModel(fixtures)
    failures = 0
    try:
        while (call := model.next_tool_call()) is not None:
            started = time.monotonic()
            result = tool_runner.run_tool_call(call["tool"], expand(call["arguments"]))
            elapsed_ms = (time.monotonic() - started) * 1000
            model.observe(call, result)
            runtime = result.detail.get("decision", {}).get("selected") if result.status == 200 else None
            print(f"\n[{call['id']}] {call['tool']} -> HTTP {result.status or '-'} "
                  f"{result.outcome or '-'} -> {result.action}"
                  f"{f' on {runtime}' if runtime else ''} ({elapsed_ms:.0f} ms at the client)")
            excerpt = result.content if len(result.content) <= 300 else result.content[:300] + "..."
            for line in excerpt.splitlines():
                print(f"    {line}")
            if arguments.check:
                for problem in check(call, result):
                    failures += 1
                    print(f"    CHECK FAILED: {problem}")

        status, health = tool_runner.call_isolyn("GET", "/v1/health")
        print(f"\nafter the calls: {health['status']}, in_flight {health['in_flight']}, "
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
    print(f"\nSIMULATED, not produced by this run: cleanup_failed -> {simulated.action}: {simulated.content}")
    if arguments.check and simulated.action != "alert":
        failures += 1
        print("    CHECK FAILED: cleanup_failed must alert the operator")

    if arguments.check:
        print(f"\n{len(fixtures)} tool calls checked, {failures} differences")
        sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
