"""Calls a running `isolyn serve` using only the Python standard library."""

import base64
import json
import os
import urllib.error
import urllib.request

URL = os.environ.get("ISOLYN_URL", "http://127.0.0.1:7340")


def call(method, path, body=None):
    """Returns (HTTP status, decoded JSON) for success and rejection alike."""
    data = None if body is None else json.dumps(body).encode()
    request = urllib.request.Request(URL + path, data=data, method=method)
    if data is not None:
        request.add_header("Content-Type", "application/json")
    try:
        with urllib.request.urlopen(request, timeout=30) as response:
            return response.status, json.load(response)
    except urllib.error.HTTPError as error:
        return error.code, json.load(error)


def execute(workload, stdin=b"", **fields):
    status, result = call(
        "POST",
        "/v1/executions",
        {"workload": workload, "input_base64": base64.b64encode(stdin).decode(), **fields},
    )
    if status != 200:
        raise RuntimeError(f"{status} {result['error']['code']}: {result['error']['message']}")
    return result


status, health = call("GET", "/v1/health")
print("health", status, health["status"], "in_flight", health["in_flight"])

result = execute("echo", b"hello from python", limits={"timeout_ms": 500})
print(
    result["outcome"],
    "exit", result.get("exit_code"),
    "runtime", result["decision"]["selected"],
    "stdout", base64.b64decode(result["stdout_base64"]),
)

try:
    execute("echo", runtime="gvisor")
except RuntimeError as rejected:
    print("rejected:", rejected)
