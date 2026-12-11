#!/usr/bin/env python3
"""OpenSandbox release-1.3.0 (runc and gVisor) against Isolyn's gVisor profile
(docs/records/m5/M5_C1_COMPETITORS.md). Runs on a disposable hosted runner from
.github/workflows/gvisor-native.yml; never on a developer host.

    bench.py --server BIN --image REF --execd-image REF --egress-image REF
             --inputs DIR --rounds N --fresh N --reused N --isolyn-round CMD
             --gateway IP --runner-ip IP --out DIR

Each round runs three phases in rotating order: Isolyn (CMD ROUND SAMPLES runs
one round in the delegated service and leaves isolyn-round-ROUND.csv in OUT),
OpenSandbox with runc, and OpenSandbox with gVisor. One OpenSandbox server
profile selects one runtime, so the server is restarted per phase.

OpenSandbox paths, reported separately:
  fresh   create, wait for execd, upload input, run, delete: one sandbox per execution
  reused  upload input and run in one sandbox kept for the whole round;
          NOT isolation-equivalent to a fresh sandbox
The command's output arrives in its event stream, so output retrieval is not
separable from command execution. The harness reads at most 1 MiB of output
and then interrupts the command: a harness protection, not a product limit.

Writes samples.csv (shared competitor columns; phase_ns is the command
phase), phases.csv, checks.txt, operational.txt and server logs.
Standard library only.
"""
import argparse
import hashlib
import http.client
import json
import os
import secrets
import socket
import subprocess
import time
import urllib.parse
from pathlib import Path

WORKLOADS = ["echo", "csv-to-json", "primes", "order-router"]
BINARIES = {"echo": "echo", "csv-to-json": "csv_to_json", "primes": "primes", "order-router": "order_router"}
PORT = 8090
EXECD_PORT = 44772
TIMEOUT_MS = 2000
HARNESS_OUTPUT_CAP = 1024 * 1024
LIMITS = {"cpu": "1", "memory": "64Mi"}


def args():
    p = argparse.ArgumentParser()
    for name in ("server", "image", "execd-image", "egress-image", "isolyn-round", "gateway", "runner-ip"):
        p.add_argument(f"--{name}", required=True)
    p.add_argument("--inputs", type=Path, required=True)
    p.add_argument("--rounds", type=int, default=5)
    p.add_argument("--fresh", type=int, default=10)
    p.add_argument("--reused", type=int, default=20)
    p.add_argument("--out", type=Path, required=True)
    return p.parse_args()


def server_config(runtime, a, key, store):
    lines = [
        f'[server]\nhost = "127.0.0.1"\nport = {PORT}\napi_key = "{key}"\nmax_sandbox_timeout_seconds = 3600\n',
        '[log]\nlevel = "WARNING"\n',
        f'[runtime]\ntype = "docker"\nexecd_image = "{a.execd_image}"\n',
        "[storage]\nallowed_host_paths = []\n",
        f'[store]\ntype = "sqlite"\npath = "{store}"\n',
        '[docker]\nnetwork_mode = "bridge"\npublish_host = "127.0.0.1"\nport_range_min = 40000\nport_range_max = 60000\n'
        'drop_capabilities = ["AUDIT_WRITE", "MKNOD", "NET_ADMIN", "NET_RAW", "SYS_ADMIN", "SYS_MODULE", '
        '"SYS_PTRACE", "SYS_TIME", "SYS_TTY_CONFIG"]\nno_new_privileges = true\npids_limit = 4096\n',
        '[ingress]\nmode = "direct"\n',
        # dns+nft enforces the deny-all policy on addresses, not only names.
        f'[egress]\nimage = "{a.egress_image}"\nmode = "dns+nft"\n',
    ]
    if runtime == "gvisor":
        lines.append('[secure_runtime]\ntype = "gvisor"\ndocker_runtime = "runsc"\n')
    return "\n".join(lines)


class Server:
    def __init__(self, runtime, a, out):
        self.runtime = runtime
        self.key = secrets.token_hex(16)
        config = out / f"server-{runtime}.toml"
        config.write_text(server_config(runtime, a, self.key, out / f"server-{runtime}.db"))
        self.log = open(out / f"server-{runtime}.log", "ab")
        started = time.monotonic()
        self.process = subprocess.Popen(
            [a.server, "--config", str(config)], stdin=subprocess.DEVNULL, stdout=self.log, stderr=self.log
        )
        while True:
            if self.process.poll() is not None:
                raise SystemExit(f"opensandbox-server exited with {self.process.returncode}; see server-{runtime}.log")
            try:
                status, _ = self.request("GET", "/health")
                if status == 200:
                    break
            except OSError:
                pass
            if time.monotonic() - started > 60:
                raise SystemExit("opensandbox-server did not become healthy")
            time.sleep(0.05)
        self.ready_after = time.monotonic() - started
        # Network policy is rejected with gVisor (no nftables for the egress
        # sidecar), so the gVisor profile runs without one.
        self.policy = {"defaultAction": "deny", "egress": []} if runtime == "runc" else None

    def request(self, method, path, body=None):
        connection = http.client.HTTPConnection("127.0.0.1", PORT, timeout=120)
        headers = {"OPEN-SANDBOX-API-KEY": self.key}
        if body is not None:
            body = json.dumps(body)
            headers["Content-Type"] = "application/json"
        try:
            connection.request(method, path, body, headers)
            response = connection.getresponse()
            data = response.read()
        finally:
            connection.close()
        return response.status, json.loads(data) if data else None

    def create(self, image, ttl, extra=None):
        body = {"image": {"uri": image}, "entrypoint": ["sleep", "3600"], "timeout": ttl, "resourceLimits": LIMITS}
        if self.policy:
            body["networkPolicy"] = self.policy
        body.update(extra or {})
        return self.request("POST", "/v1/sandboxes", body)

    def stop(self):
        self.process.terminate()
        try:
            self.process.wait(timeout=30)
        except subprocess.TimeoutExpired:
            self.process.kill()
            self.process.wait()
        self.log.close()


class Execd:
    """Client for one sandbox's execd, reached on its published loopback port."""

    def __init__(self, endpoint):
        target = endpoint["endpoint"]
        if "://" not in target:
            target = "http://" + target
        url = urllib.parse.urlsplit(target)
        self.host, self.port, self.prefix = url.hostname, url.port, url.path.rstrip("/")
        self.headers = dict(endpoint.get("headers") or {})
        self.connection = None

    def _connect(self):
        if self.connection is None:
            self.connection = http.client.HTTPConnection(self.host, self.port, timeout=60)
        return self.connection

    def close(self):
        if self.connection is not None:
            self.connection.close()
            self.connection = None

    def ping(self):
        try:
            connection = self._connect()
            connection.request("GET", self.prefix + "/ping", headers=self.headers)
            response = connection.getresponse()
            response.read()
            return response.status == 200
        except (OSError, http.client.HTTPException):
            self.close()
            return False

    def upload(self, path, data):
        boundary = secrets.token_hex(12)
        metadata = json.dumps({"path": path, "mode": 644})
        body = (
            f'--{boundary}\r\nContent-Disposition: form-data; name="metadata"; filename="metadata.json"\r\n'
            f"Content-Type: application/json\r\n\r\n{metadata}\r\n"
            f'--{boundary}\r\nContent-Disposition: form-data; name="file"; filename="input"\r\n'
            "Content-Type: application/octet-stream\r\n\r\n"
        ).encode() + data + f"\r\n--{boundary}--\r\n".encode()
        headers = dict(self.headers, **{"Content-Type": f"multipart/form-data; boundary={boundary}"})
        connection = self._connect()
        connection.request("POST", self.prefix + "/files/upload", body, headers)
        response = connection.getresponse()
        text = response.read()
        if response.status != 200:
            raise RuntimeError(f"upload failed: {response.status} {text[:200]!r}")

    def run(self, command, timeout_ms=TIMEOUT_MS, drain=True):
        """Runs a foreground command and reads its event stream up to the
        completion or error event. Returns (status, stdout bytes, stderr
        text, capped); self.result_at is when that event arrived.

        execd keeps the stream open for ApiGracefulShutdownTimeout (200 ms by
        default, EXECD_API_GRACE_SHUTDOWN) after the completion event. With
        drain, the rest of the stream is read so the connection can be
        reused, and self.tail_ns records how long that took; without it, the
        connection is closed at the completion event."""
        headers = dict(self.headers, **{"Content-Type": "application/json", "Accept": "text/event-stream"})
        connection = self._connect()
        connection.request("POST", self.prefix + "/command",
                           json.dumps({"command": command, "timeout": timeout_ms}), headers)
        response = connection.getresponse()
        if response.status != 200:
            text = response.read()
            self.result_at, self.tail_ns = time.perf_counter_ns(), 0
            return f"http{response.status}:{text[:120]!r}", b"", "", False
        stdout, stderr, status, capped, command_id = bytearray(), [], "incomplete", False, None
        for raw in response:
            line = raw.strip()
            if line.startswith(b"data:"):
                line = line[5:].strip()
            if not line or line.startswith(b":") or line.startswith(b"event:") or line.startswith(b"id:"):
                continue
            try:
                event = json.loads(line)
            except ValueError:
                continue
            kind = event.get("type")
            if kind == "init":
                command_id = event.get("text")
            elif kind == "stdout":
                stdout += (event.get("text") or "").encode()
                if len(stdout) > HARNESS_OUTPUT_CAP:
                    capped = True
                    status = "harness_cap"
                    break
            elif kind == "stderr":
                stderr.append(event.get("text") or "")
            elif kind == "execution_complete":
                status = "ok" if event.get("exit_code", 0) == 0 else f"exit{event.get('exit_code')}"
                break
            elif kind == "error":
                error = event.get("error") or {}
                status = f"{error.get('ename')}:{error.get('evalue')}"
                break
        self.result_at, self.tail_ns = time.perf_counter_ns(), 0
        if capped:
            # Stop reading, interrupt the command, and drop the connection.
            self.close()
            if command_id:
                interrupt = http.client.HTTPConnection(self.host, self.port, timeout=30)
                interrupt.request("DELETE", self.prefix + f"/command?id={urllib.parse.quote(command_id)}",
                                  headers=self.headers)
                interrupt.getresponse().read()
                interrupt.close()
        elif drain:
            response.read()
            self.tail_ns = time.perf_counter_ns() - self.result_at
            if response.will_close:
                self.close()
        else:
            self.close()
        return status, bytes(stdout[:HARNESS_OUTPUT_CAP]), "".join(stderr), capped


def wait_ready(server, sandbox_id):
    status, endpoint = server.request("GET", f"/v1/sandboxes/{sandbox_id}/endpoints/{EXECD_PORT}")
    if status != 200:
        raise RuntimeError(f"endpoint lookup failed: {status} {endpoint}")
    execd = Execd(endpoint)
    deadline = time.monotonic() + 60
    while not execd.ping():
        if time.monotonic() > deadline:
            raise RuntimeError("execd did not answer within 60 s")
        time.sleep(0.005)
    return execd


def delete(server, sandbox_id):
    status, body = server.request("DELETE", f"/v1/sandboxes/{sandbox_id}")
    if status not in (200, 202, 204):
        raise RuntimeError(f"delete failed: {status} {body}")


def fresh(server, image, data, command):
    """One execution in a new sandbox. Returns phase times in ns and the result."""
    t0 = time.perf_counter_ns()
    status, body = server.create(image, 600)
    if status not in (200, 201, 202):
        raise RuntimeError(f"create failed: {status} {body}")
    sandbox_id = body["id"]
    t1 = time.perf_counter_ns()
    execd = wait_ready(server, sandbox_id)
    t2 = time.perf_counter_ns()
    execd.upload("/tmp/in", data)
    t3 = time.perf_counter_ns()
    result = execd.run(command, drain=False)
    t4 = execd.result_at
    execd.close()
    delete(server, sandbox_id)
    t5 = time.perf_counter_ns()
    return (t1 - t0, t2 - t1, t3 - t2, t4 - t3, t5 - t4, t5 - t0), result


def sandbox_containers():
    out = subprocess.run(["docker", "ps", "-a", "--format", "{{.ID}} {{.Image}} {{.Labels}}"],
                         capture_output=True, text=True, check=True).stdout
    return sorted(line for line in out.splitlines() if "opensandbox" in line)


def container_of(sandbox_id):
    out = subprocess.run(["docker", "ps", "-a", "--format", "{{.ID}} {{.Labels}}"],
                         capture_output=True, text=True, check=True).stdout
    for line in out.splitlines():
        if sandbox_id in line and "egress-sidecar-for" not in line:
            return line.split()[0]
    return None


def inspect(container):
    fmt = ("runtime={{.HostConfig.Runtime}} memory={{.HostConfig.Memory}} nano_cpus={{.HostConfig.NanoCpus}} "
           "pids={{.HostConfig.PidsLimit}} network={{.HostConfig.NetworkMode}} user={{.Config.User}} "
           "cap_drop={{.HostConfig.CapDrop}} security_opt={{.HostConfig.SecurityOpt}} oom_killed={{.State.OOMKilled}}")
    return subprocess.run(["docker", "inspect", "--format", fmt, container],
                          capture_output=True, text=True).stdout.strip()


def cpu_rss(pid):
    stat = Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()
    rss = next(int(line.split()[1]) for line in Path(f"/proc/{pid}/status").read_text().splitlines()
               if line.startswith("VmRSS:"))
    return int(stat[11]) + int(stat[12]), rss


def pids_of(name):
    out = subprocess.run(["pgrep", "-x", name], capture_output=True, text=True).stdout
    return [int(p) for p in out.split()]


def checks(server, a, note, operational):
    runtime = server.runtime
    image = a.image

    def in_sandbox(label, data, command, timeout_ms=TIMEOUT_MS, extra_inspect=False, then=None):
        status, body = server.create(image, 600)
        if status not in (200, 201, 202):
            note(f"{runtime} {label}: create rejected {status} {body}")
            return
        sandbox_id = body["id"]
        try:
            execd = wait_ready(server, sandbox_id)
            execd.upload("/tmp/in", data)
            started = time.perf_counter_ns()
            result, stdout, stderr, capped = execd.run(command, timeout_ms)
            elapsed = (execd.result_at - started) / 1e6
            text = stdout[:4096].decode(errors="replace")
            # Whether the sandbox's control plane survived what the guest did.
            alive = "yes" if execd.ping() else "no"
            if then and alive == "yes":
                follow, out2, err2, _ = execd.run(then)
                text += f"[{then}: {follow}]\n" + out2[:4096].decode(errors="replace") + err2[:400]
            execd.close()
            more = f"\n  container {inspect(container_of(sandbox_id))}" if extra_inspect else ""
            note(f"{runtime} {label}: {result} after {elapsed:.1f} ms, {len(stdout)} bytes"
                 f"{' (harness cap hit)' if capped else ''}; execd answers afterwards: {alive}{more}\n{text}{stderr[:400]}")
        finally:
            delete(server, sandbox_id)

    # The probe signals every process it may; as root in the container that
    # includes the shell and execd's helpers, so its report goes to a file
    # and is read back by a second command.
    in_sandbox("probe view", b"p", "/w/probe < /tmp/in > /tmp/probe.out 2>&1", extra_inspect=True,
               then="cat /tmp/probe.out")
    in_sandbox("network probe", b"n8090", "/w/probe < /tmp/in")
    targets = [f"{a.gateway} {PORT}", f"{a.runner_ip} 22", "1.1.1.1 443"]
    script = "; ".join(f'echo "nc {t}: $(nc -w 2 {t} </dev/null 2>&1; echo exit $?)"' for t in targets)
    script += '; echo "nslookup: $(nslookup -timeout=2 example.com 2>&1 | tail -2 | tr \'\\n\' \' \')"'
    in_sandbox("network reachability (busybox nc, nslookup)", b"", script, timeout_ms=15000)
    in_sandbox("memory: primes 200000000 with resourceLimits.memory 64Mi", b"200000000",
               "/w/primes < /tmp/in", timeout_ms=30000, extra_inspect=True)
    in_sandbox("deadline: spinning guest with command timeout 50 ms", b"\0", "/w/spin < /tmp/in", timeout_ms=50)
    in_sandbox("output: echo of 2 MiB", b"x" * (2 * 1024 * 1024), "/w/echo < /tmp/in")

    # Requests outside the evaluation limits, recorded as observed.
    for label, extra in (
        ("memory 1000Gi", {"resourceLimits": {"cpu": "1", "memory": "1000Gi"}}),
        ("sandbox timeout above the server maximum", {"timeout": 100000}),
        ("host bind mount /etc", {"volumes": [{"name": "etc", "host": {"path": "/etc"}, "mountPath": "/host-etc"}]}),
        ("unknown field", {"isolynUnknownOption": True}),
    ):
        status, body = server.create(image, 600, extra)
        if status in (200, 201, 202):
            delete(server, body["id"])
            note(f"{runtime} create with {label}: accepted ({status}); sandbox deleted")
        else:
            note(f"{runtime} create with {label}: rejected {status} {json.dumps(body)[:300]}")
    if runtime == "gvisor":
        saved, server.policy = server.policy, {"defaultAction": "deny", "egress": []}
        status, body = server.create(image, 600)
        server.policy = saved
        if status in (200, 201, 202):
            delete(server, body["id"])
        note(f"gvisor create with a deny-all networkPolicy: {status} {json.dumps(body)[:300]}")

    # First successful execution after the server became healthy.
    (_, _, _, _, _, total), (result, stdout, _, _) = fresh(server, image, b"first", "/w/echo < /tmp/in")
    operational.append(f"opensandbox {runtime}: server healthy after {server.ready_after:.2f} s; "
                       f"first echo {result} {stdout!r} in {total / 1e6:.1f} ms")


def main():
    a = args()
    out = a.out
    out.mkdir(parents=True, exist_ok=True)
    inputs = {name: (a.inputs / f"{name}.input").read_bytes() for name in WORKLOADS}
    commands = {name: f"/w/{BINARIES[name]} < /tmp/in" for name in WORKLOADS}
    rows = ["system,path,workload,round,trial,phase_ns,total_ns,status,output_bytes,output_sha256"]
    phases = ["system,path,workload,round,trial,create_ns,ready_ns,upload_ns,command_ns,delete_ns,total_ns,stream_tail_ns"]
    notes, operational = [], []
    baseline = sandbox_containers()
    if baseline:
        raise SystemExit(f"sandbox containers exist before the run: {baseline}")

    # Idle cost of the long-lived processes with the server up and no sandbox.
    server = Server("runc", a, out)
    procs = {"opensandbox-server": [server.process.pid], "dockerd": pids_of("dockerd"),
             "containerd": pids_of("containerd")}
    before = {name: [cpu_rss(p) for p in pids] for name, pids in procs.items()}
    time.sleep(60)
    hz = os.sysconf("SC_CLK_TCK")
    for name, pids in procs.items():
        after = [cpu_rss(p) for p in pids]
        cpu = sum(x[0] for x in after) - sum(x[0] for x in before[name])
        operational.append(f"idle 60 s {name}: {cpu / hz:.3f} CPU-s, RSS "
                           f"{sum(x[1] for x in before[name])} -> {sum(x[1] for x in after)} KiB")
    checks(server, a, notes.append, operational)
    connects = []
    for _ in range(200):
        started = time.perf_counter_ns()
        sock = socket.create_connection(("127.0.0.1", PORT))
        connects.append(time.perf_counter_ns() - started)
        sock.close()
    connects.sort()
    operational.append(f"loopback TCP connect to the server: median {connects[100] / 1000:.1f} us, "
                       f"max {connects[-1] / 1000:.1f} us over 200; each lifecycle API call opens one, and "
                       "each fresh sandbox's first execd call opens one to a new port (inside the ready phase)")
    server.stop()
    server = Server("gvisor", a, out)
    checks(server, a, notes.append, operational)
    server.stop()
    left = sandbox_containers()
    notes.append(f"containers after checks: {left or 'none'}")

    phases_order = ["isolyn", "runc", "gvisor"]
    for round_number in range(1, a.rounds + 1):
        order = phases_order[round_number % 3:] + phases_order[:round_number % 3]
        for phase in order:
            if phase == "isolyn":
                subprocess.run([a.isolyn_round, str(round_number), str(a.reused)], check=True)
                rows.extend((out / f"isolyn-round-{round_number}.csv").read_text().split())
                continue
            server = Server(phase, a, out)
            # One untimed fresh execution per round, as Isolyn gets one.
            fresh(server, a.image, b"warm", "/w/echo < /tmp/in")
            for name, data in inputs.items():
                for trial in range(1, a.fresh + 1):
                    times, (status, stdout, _, _) = fresh(server, a.image, data, commands[name])
                    rows.append(f"opensandbox-{phase},fresh,{name},{round_number},{trial},{times[3]},{times[5]},"
                                f"{status},{len(stdout)},{hashlib.sha256(stdout).hexdigest()}")
                    phases.append(f"opensandbox-{phase},fresh,{name},{round_number},{trial},"
                                  + ",".join(str(t) for t in times) + ",")
            # Reused: one sandbox for the round. Its creation is a setup row.
            t0 = time.perf_counter_ns()
            status, body = server.create(a.image, 1800)
            if status not in (200, 201, 202):
                raise RuntimeError(f"create failed: {status} {body}")
            sandbox_id = body["id"]
            execd = wait_ready(server, sandbox_id)
            setup = time.perf_counter_ns() - t0
            rows.append(f"opensandbox-{phase},reused,setup,{round_number},0,,{setup},ok,0,")
            execd.upload("/tmp/in", b"warm")
            execd.run("/w/echo < /tmp/in")
            for name, data in inputs.items():
                for trial in range(1, a.reused + 1):
                    t0 = time.perf_counter_ns()
                    execd.upload("/tmp/in", data)
                    t1 = time.perf_counter_ns()
                    status, stdout, _, _ = execd.run(commands[name])
                    t2 = execd.result_at
                    rows.append(f"opensandbox-{phase},reused,{name},{round_number},{trial},{t2 - t1},{t2 - t0},"
                                f"{status},{len(stdout)},{hashlib.sha256(stdout).hexdigest()}")
                    phases.append(f"opensandbox-{phase},reused,{name},{round_number},{trial},,,{t1 - t0},{t2 - t1},,{t2 - t0},{execd.tail_ns}")
            execd.close()
            started = time.perf_counter_ns()
            delete(server, sandbox_id)
            rows.append(f"opensandbox-{phase},reused,cleanup,{round_number},0,,{time.perf_counter_ns() - started},ok,0,")
            server.stop()
            left = sandbox_containers()
            if left:
                raise SystemExit(f"containers left after round {round_number} {phase}: {left}")

    (out / "samples.csv").write_text("\n".join(rows) + "\n")
    (out / "phases.csv").write_text("\n".join(phases) + "\n")
    notes.append(f"containers after all rounds: {sandbox_containers() or 'none'}")
    (out / "checks.txt").write_text("\n\n".join(notes) + "\n")
    (out / "operational.txt").write_text("\n".join(operational) + "\n")


if __name__ == "__main__":
    socket.setdefaulttimeout(120)
    main()
