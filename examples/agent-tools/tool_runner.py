"""Runs an agent's tool calls through a local Isolyn service.

Standard library only. The agent framework owns the tool definitions below:
which registered workload serves each tool, how arguments become the tool's
stdin, the limits for one call, and the guarantees the call relies on. Isolyn
owns enforcement: it refuses a call the operator's policy does not allow, runs
the pinned artifact in a fresh sandbox, and returns one result shape for every
outcome. This module turns that result into what the agent loop should do.
"""

import base64
import json
import os
import time
import urllib.error
import urllib.request
from dataclasses import dataclass, field

URL = os.environ.get("ISOLYN_URL", "http://127.0.0.1:7341")

# Guarantees every tool call states, whatever the operator configured. If the
# operator ever relaxed them, Isolyn would refuse the call rather than run it
# with less isolation.
BASELINE_REQUIREMENTS = {"network": "denied", "host_filesystem": "denied"}


@dataclass
class Tool:
    workload: str
    to_stdin: object  # function: arguments dict -> bytes
    limits: dict = field(default_factory=dict)
    requirements: dict = field(default_factory=dict)


TOOLS = {
    "html_to_text": Tool(
        workload="html-to-text",
        to_stdin=lambda args: args["html"].encode(),
        # Tool output goes back into the model's context: keep it small.
        limits={"timeout_ms": 1000, "output_bytes": 4096},
    ),
    "glob_grep": Tool(
        workload="glob-grep",
        to_stdin=lambda args: (args["pattern"] + "\n" + args["document"]).encode(),
        limits={"timeout_ms": 500, "output_bytes": 8192},
    ),
    "fetch_url": Tool(
        workload="fetch-url",
        to_stdin=lambda args: args["url"].encode(),
        limits={"timeout_ms": 1000},
    ),
    # The same artifact, declared by its author as needing the network. The
    # operator's policy denies network, so every call is refused before it
    # runs. The registry is where that mismatch belongs; the model never sees
    # a tool that could not run.
    "web_search": Tool(
        workload="fetch-url",
        to_stdin=lambda args: ("http://search.example/?q=" + args["query"]).encode(),
        requirements={"network": "allowed"},
    ),
}


@dataclass
class ToolResult:
    """What the agent loop does next.

    action is one of:
      respond   give content to the model as the tool's output
      tool_error give content to the model as an error; it may try other arguments
      give_up   tell the model the call failed; do not repeat the same call
      retry     a transient condition; the runner already retried and gave up
      refuse    the call can never run under this policy; tell the operator
      alert     Isolyn or the host needs attention; stop using this tool
    """

    action: str
    content: str
    outcome: str = ""  # Isolyn's outcome, or its error code for a rejection
    status: int = 0  # HTTP status; 0 when the runner refused the call itself
    detail: dict = field(default_factory=dict)


def call_isolyn(method, path, body=None, timeout=30):
    data = None if body is None else json.dumps(body).encode()
    request = urllib.request.Request(URL + path, data=data, method=method)
    if data is not None:
        request.add_header("Content-Type", "application/json")
    try:
        with urllib.request.urlopen(request, timeout=timeout) as response:
            return response.status, json.load(response)
    except urllib.error.HTTPError as error:
        return error.code, json.load(error)


def run_tool_call(name, arguments, retries=3):
    tool = TOOLS.get(name)
    if tool is None:
        # A model can name a tool that does not exist. Nothing reaches Isolyn.
        return ToolResult("tool_error", f"unknown tool {name!r}; available: {', '.join(TOOLS)}")
    try:
        stdin = tool.to_stdin(arguments)
    except (KeyError, TypeError, AttributeError) as error:
        return ToolResult("tool_error", f"invalid arguments for {name}: {error!r}")
    body = {
        "workload": tool.workload,
        "input_base64": base64.b64encode(stdin).decode(),
        "limits": tool.limits,
        "requirements": {**BASELINE_REQUIREMENTS, **tool.requirements},
    }
    for attempt in range(retries + 1):
        status, result = call_isolyn("POST", "/v1/executions", body)
        if status == 503 and result["error"]["code"] in ("queue_full", "admission_timed_out"):
            if attempt < retries:
                time.sleep(0.2 * 2**attempt)
                continue
        return to_tool_result(status, result, tool)
    raise AssertionError("unreachable")


def to_tool_result(status, result, tool):
    if status != 200:
        code = result["error"]["code"]
        message = result["error"]["message"]
        if code in ("queue_full", "admission_timed_out"):
            return ToolResult("retry", "the tool is busy; try again later", code, status, result)
        if code in ("conflicting_requirements", "no_eligible_runtime"):
            return ToolResult(
                "refuse",
                "this tool is not available under the current policy",
                code,
                status,
                result,
            )
        # unknown_workload, capacity_quarantined, runtime_unavailable and the
        # rest are deployment problems, not something the model can fix.
        return ToolResult("alert", f"tool unavailable ({code})", code, status, {"message": message, **result})

    outcome = result["outcome"]
    stdout = base64.b64decode(result.get("stdout_base64", "")).decode("utf-8", "replace")
    stderr = base64.b64decode(result.get("stderr_base64", "")).decode("utf-8", "replace")
    limit = tool.limits.get("timeout_ms")
    if outcome == "succeeded":
        if result.get("stdout_truncated"):
            stdout += f"\n[output truncated: the tool produced more than {len(stdout)} bytes]"
        return ToolResult("respond", stdout, outcome, status, result)
    if outcome == "guest_failed":
        return ToolResult("tool_error", stderr.strip() or "the tool failed", outcome, status, result)
    if outcome == "timed_out":
        return ToolResult("give_up", f"the tool was stopped at its {limit} ms deadline", outcome, status, result)
    if outcome == "resource_exhausted":
        return ToolResult("give_up", "the tool ran out of memory", outcome, status, result)
    if outcome == "cancelled":
        return ToolResult("give_up", "the tool call was cancelled", outcome, status, result)
    # infrastructure_error, including cleanup_failed: the result says nothing
    # about the tool's input, and the capacity it held may stay quarantined.
    code = result.get("error", {}).get("code", "")
    return ToolResult("alert", f"tool unavailable ({code or outcome})", code or outcome, status, result)
