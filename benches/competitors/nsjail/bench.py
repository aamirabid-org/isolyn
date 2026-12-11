#!/usr/bin/env python3
"""nsjail 3.6 against Isolyn's gVisor profile, fresh sandbox per execution
(docs/records/m5/M5_C1_COMPETITORS.md). Runs as root inside the delegated verification
service of .github/workflows/gvisor-native.yml; never on a developer host.

    bench.py --stage DIR --cgroup DIR --rounds N --samples N --out DIR

Paths per workload, alternating order between rounds:
  nsjail       one nsjail process per execution
  isolyn_http  one fresh gVisor sandbox per request, persistent connection
  isolyn_cli   one `isolyn run` process per execution
Writes samples.csv (same columns as the other competitor harnesses, plus the
server-reported execution time in phase_ns), checks.txt and operational.txt.
Standard library only.
"""
import argparse
import base64
import threading
import hashlib
import http.client
import json
import os
import re
import shutil
import subprocess
import time
from pathlib import Path

WORKLOADS = {
    "echo": "echo",
    "csv-to-json": "csv_to_json",
    "primes": "primes",
    "order-router": "order_router",
}
MEMORY = 64 * 1024 * 1024
OUTPUT = 64 * 1024
HARNESS_OUTPUT_CAP = 1024 * 1024
TIMEOUT_MS = 2000
IDLE_RECONNECT_S = 4


def args():
    p = argparse.ArgumentParser()
    p.add_argument("--stage", type=Path, required=True)
    p.add_argument("--cgroup", type=Path, required=True)
    p.add_argument("--rounds", type=int, default=5)
    p.add_argument("--samples", type=int, default=20)
    p.add_argument("--out", type=Path, required=True)
    return p.parse_args()


def run_bounded(command, data, timeout):
    """Runs a command with stdin `data`; keeps at most HARNESS_OUTPUT_CAP
    bytes of stdout and kills the process past that. This bound is the
    harness's, not nsjail's."""
    started = time.perf_counter_ns()
    process = subprocess.Popen(
        command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE
    )
    try:
        process.stdin.write(data)
    except BrokenPipeError:
        pass
    process.stdin.close()
    output = bytearray()
    capped = False
    while True:
        chunk = process.stdout.read1(65536)
        if not chunk:
            break
        output += chunk
        if len(output) > HARNESS_OUTPUT_CAP:
            capped = True
            process.kill()
            break
    process.stdout.close()
    stderr = process.stderr.read()
    process.stderr.close()
    code = process.wait(timeout=timeout)
    return time.perf_counter_ns() - started, code, bytes(output[:HARNESS_OUTPUT_CAP]), capped, stderr


class Jail:
    def __init__(self, nsjail, cgroup, root):
        self.nsjail = nsjail
        self.cgroup = cgroup
        self.root = root

    def command(self, program, time_limit=2, log="--really_quiet", without=()):
        chroot = self.root / program
        options = {
            "chroot": ["--chroot", str(chroot)],
            "user": ["--user", "65534:65534:1", "--group", "65534:65534:1"],
            "cgroup": [
                "--use_cgroupv2", "--cgroupv2_mount", str(self.cgroup),
                "--cgroup_mem_max", str(MEMORY),
                "--cgroup_mem_swap_max", "0",
                "--cgroup_pids_max", "32",
                "--cgroup_cpu_ms_per_sec", "1000",
            ],
        }
        command = [str(self.nsjail), "--mode", "o", log, "--time_limit", str(time_limit)]
        for name, flags in options.items():
            if name not in without:
                command += flags
        return command + ["--", "/workload"]

    def diagnose(self):
        """Verbose runs of a failing echo, each without one group of options,
        to find which one the host refuses."""
        report = []
        for without in ((), ("cgroup",), ("user",), ("chroot",), ("cgroup", "user", "chroot")):
            command = self.command("echo", log="--verbose", without=without)
            if "chroot" in without:
                command[-1] = str(self.root / "echo" / "workload")
            _, code, output, _, stderr = run_bounded(command, b"diagnose", 30)
            report.append(f"without {list(without) or 'nothing'}: exit {code}, output {output!r}\n"
                          + stderr.decode(errors="replace")[-3000:])
        return "\n".join(report)

    def prepare(self, name, binary):
        chroot = self.root / name
        chroot.mkdir(parents=True)
        os.chmod(chroot, 0o755)
        shutil.copy(binary, chroot / "workload")
        os.chmod(chroot / "workload", 0o555)
        # nsjail creates its /proc mount point after switching to the guest
        # user, which cannot write the root-owned chroot (run 48768227031).
        (chroot / "proc").mkdir(mode=0o555)


class Service:
    def __init__(self, binary, config):
        self.process = subprocess.Popen(
            [str(binary), "serve", "--config", str(config)],
            stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE,
            text=True,
        )
        for line in self.process.stderr:
            match = re.match(r"isolyn: listening on http://127\.0\.0\.1:(\d+)", line)
            if match:
                self.port = int(match.group(1))
                break
        else:
            raise SystemExit("isolyn serve did not start")
        # Keep draining the service log so its writes never block.
        self.log = []
        self.reader = threading.Thread(
            target=lambda: self.log.extend(self.process.stderr), daemon=True)
        self.reader.start()
        self.connection = http.client.HTTPConnection("127.0.0.1", self.port, timeout=30)
        self.last_used = time.monotonic()

    def execute(self, workload, data, timeout_ms=TIMEOUT_MS):
        # The service closes a keep-alive connection that sends no request
        # within service.header_timeout_ms (5 s by default). A client that
        # has been idle that long opens a new connection, outside the timing.
        if time.monotonic() - self.last_used > IDLE_RECONNECT_S:
            self.connection.close()
            self.connection = http.client.HTTPConnection("127.0.0.1", self.port, timeout=30)
            self.connection.connect()
        body = json.dumps({
            "workload": workload,
            "input_base64": base64.b64encode(data).decode(),
            "limits": {"timeout_ms": timeout_ms, "memory_bytes": MEMORY, "output_bytes": OUTPUT},
        })
        started = time.perf_counter_ns()
        try:
            self.connection.request("POST", "/v1/executions", body, {"Content-Type": "application/json"})
            response = self.connection.getresponse()
            payload = json.loads(response.read())
        except (OSError, http.client.HTTPException) as error:
            # The service closes a connection after some rejections; record
            # the failure and continue on a new connection.
            self.connection.close()
            self.connection = http.client.HTTPConnection("127.0.0.1", self.port, timeout=30)
            self.last_used = time.monotonic()
            return time.perf_counter_ns() - started, 0, {"outcome": f"connection_error:{type(error).__name__}"}
        if response.will_close:
            self.connection.close()
            self.connection = http.client.HTTPConnection("127.0.0.1", self.port, timeout=30)
        self.last_used = time.monotonic()
        return time.perf_counter_ns() - started, response.status, payload

    def health(self):
        self.connection.close()
        self.connection = http.client.HTTPConnection("127.0.0.1", self.port, timeout=30)
        self.connection.request("GET", "/v1/health")
        return json.loads(self.connection.getresponse().read())

    def stop(self):
        self.connection.close()
        self.process.terminate()
        self.process.wait(timeout=30)
        self.reader.join(timeout=5)
        return "".join(self.log)


def write_config(path, stage, cgroup, binaries, listen="127.0.0.1:0"):
    lines = [
        '[policy]\npriority = ["gvisor"]\nallow_sandbox_loopback = true\n',
        "[admission]\nmax_in_flight = 1\nmax_queued = 0\n",
        f"[limits]\ntimeout_ms = {TIMEOUT_MS}\nmemory_bytes = {MEMORY}\noutput_bytes = {OUTPUT}\n",
        f"[defaults]\ntimeout_ms = {TIMEOUT_MS}\nmemory_bytes = {MEMORY}\noutput_bytes = {OUTPUT}\n",
        f'[gvisor]\nworkers = 1\nrunsc_dir = "{stage}/release"\nscratch = "{stage}/scratch"\ncgroup_parent = "{cgroup}"\n',
        f'[service]\nlisten = "{listen}"\n',
    ]
    for name, binary in binaries.items():
        digest = hashlib.sha256(Path(binary).read_bytes()).hexdigest()
        lines.append(f'[[artifacts]]\nname = "{name}"\nruntime = "gvisor"\npath = "{binary}"\nsha256 = "{digest}"\n')
        lines.append(f'[[workloads]]\nname = "{name}"\nvariants = ["{name}"]\n')
    path.write_text("\n".join(lines))


def leftovers(stage, cgroup):
    groups = sorted(p.name for p in cgroup.iterdir() if p.is_dir() and p.name != "supervisor")
    scratch = sorted(p.name for p in (stage / "scratch").iterdir())
    return groups, scratch


def process_cpu_rss(pid):
    stat = Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()
    ticks = int(stat[11]) + int(stat[12])
    rss = next(int(line.split()[1]) for line in Path(f"/proc/{pid}/status").read_text().splitlines()
               if line.startswith("VmRSS:"))
    return ticks, rss


def main():
    a = args()
    stage, cgroup, out = a.stage, a.cgroup, a.out
    out.mkdir(parents=True, exist_ok=True)
    inputs = {name: (stage / "inputs" / f"{name}.input").read_bytes() for name in WORKLOADS}
    native = stage / "examples" / "native"
    binaries = {name: str(native / binary) for name, binary in WORKLOADS.items()}
    binaries["probe"] = str(stage / "probe")
    binaries["spin"] = str(stage / "echo")
    config = out / "isolyn.toml"
    write_config(config, stage, cgroup, binaries)
    root = out / "jails"
    jail = Jail(stage / "nsjail", cgroup, root)
    for name, binary in binaries.items():
        jail.prepare(name, binary)

    checks = []
    operational = []
    note = checks.append

    def isolyn_cli(name, data, timeout_ms=TIMEOUT_MS):
        request = json.dumps({
            "workload": name,
            "input_base64": base64.b64encode(data).decode(),
            "limits": {"timeout_ms": timeout_ms, "memory_bytes": MEMORY, "output_bytes": OUTPUT},
        }).encode()
        elapsed, code, output, _, stderr = run_bounded(
            [str(stage / "isolyn"), "run", "--config", str(config), "--request", "-"], request, 60)
        return elapsed, code, json.loads(output) if output else {"stderr": stderr.decode(errors="replace")}

    # Idle cost of the service before any work.
    started = time.monotonic()
    service = Service(stage / "isolyn", config)
    operational.append(f"isolyn serve: listening after {time.monotonic() - started:.3f} s")
    t0, rss0 = process_cpu_rss(service.process.pid)
    time.sleep(30)
    t1, rss1 = process_cpu_rss(service.process.pid)
    hz = os.sysconf("SC_CLK_TCK")
    operational.append(f"isolyn serve idle 30 s: {(t1 - t0) / hz:.3f} CPU-s, RSS {rss0} -> {rss1} KiB")
    operational.append("nsjail: no resident process; each execution is one nsjail process")

    # First successful execution.
    started = time.monotonic()
    elapsed, code, output, _, _ = run_bounded(jail.command("echo"), b"first", 30)
    operational.append(f"nsjail first echo: exit {code}, {elapsed / 1e6:.1f} ms, output {output!r}")
    if code != 0:
        (out / "diagnostics.txt").write_text(jail.diagnose())
        (out / "operational.txt").write_text("\n".join(operational) + "\n")
        service.stop()
        shutil.rmtree(root)
        raise SystemExit("nsjail cannot run the echo workload; see diagnostics.txt")
    elapsed, status, payload = service.execute("echo", b"first")
    operational.append(f"isolyn http first echo: status {status}, {elapsed / 1e6:.1f} ms, outcome {payload.get('outcome')}")

    # Enforcement, observed.
    for label, data in (("probe view", b"p"), ("network", f"n{service.port}".encode())):
        _, code, output, _, stderr = run_bounded(jail.command("probe"), data, 30)
        note(f"nsjail {label}: exit {code}\n{output.decode(errors='replace')}{stderr.decode(errors='replace')[:400]}")
        _, status, payload = service.execute("probe", data)
        stdout = base64.b64decode(payload.get("stdout_base64", "")).decode(errors="replace")
        note(f"isolyn {label}: {payload.get('outcome')}\n{stdout}")
    elapsed, code, output, _, stderr = run_bounded(jail.command("primes"), b"200000000", 30)
    note(f"nsjail memory: primes 200000000 with a 64 MiB cgroup -> exit {code} after {elapsed / 1e6:.1f} ms, output {output[:40]!r}")
    elapsed, status, payload = service.execute("primes", b"200000000")
    note(f"isolyn memory: primes 200000000 with 64 MiB -> {payload.get('outcome')} after {elapsed / 1e6:.1f} ms")
    elapsed, code, _, _, _ = run_bounded(jail.command("spin", time_limit=1), b"\0", 30)
    note(f"nsjail deadline: spinning guest, --time_limit 1 (the smallest expressible; a 50 ms deadline cannot be set) -> exit {code} after {elapsed / 1e6:.1f} ms")
    elapsed, status, payload = service.execute("spin", b"\0", timeout_ms=50)
    note(f"isolyn deadline: spinning guest, 50 ms -> {payload.get('outcome')} after {elapsed / 1e6:.1f} ms")
    # 512 KiB: base64 of a full 1 MiB input exceeds the service's body limit.
    big = b"x" * (512 * 1024)
    _, code, output, capped, _ = run_bounded(jail.command("echo"), big, 30)
    note(f"nsjail output: echo of 512 KiB -> exit {code}, {len(output)} bytes returned (no output limit; harness cap {HARNESS_OUTPUT_CAP} bytes, hit {capped})")
    _, status, payload = service.execute("echo", big)
    kept = len(base64.b64decode(payload.get("stdout_base64", "")))
    note(f"isolyn output: echo of 512 KiB -> HTTP {status} {payload.get('outcome')}, {kept} bytes kept, truncated {payload.get('stdout_truncated')}")

    # Timed rounds.
    rows = ["system,path,workload,round,trial,phase_ns,total_ns,status,output_bytes,output_sha256"]
    paths = ["nsjail", "isolyn_http", "isolyn_cli"]
    for round_number in range(1, a.rounds + 1):
        order = paths[round_number % 3:] + paths[:round_number % 3]
        for path in order:
            for name, data in inputs.items():
                for trial in range(1, a.samples + 1):
                    phase = ""
                    if path == "nsjail":
                        elapsed, code, output, _, _ = run_bounded(jail.command(name), data, 30)
                        status = "ok" if code == 0 else f"exit{code}"
                    elif path == "isolyn_http":
                        elapsed, http_status, payload = service.execute(name, data)
                        output = base64.b64decode(payload.get("stdout_base64", ""))
                        status = "ok" if payload.get("outcome") == "succeeded" else str(payload.get("outcome"))
                        phase = str(payload.get("elapsed_us", 0) * 1000)
                    else:
                        elapsed, code, payload = isolyn_cli(name, data)
                        output = base64.b64decode(payload.get("stdout_base64", ""))
                        status = "ok" if payload.get("outcome") == "succeeded" else str(payload.get("outcome"))
                        phase = str(payload.get("elapsed_us", 0) * 1000)
                    rows.append(
                        f"{path.split('_')[0]},{path},{name},{round_number},{trial},{phase},{elapsed},"
                        f"{status},{len(output)},{hashlib.sha256(output).hexdigest()}"
                    )
    health = service.health()
    (out / "service.log").write_text(service.stop())
    (out / "samples.csv").write_text("\n".join(rows) + "\n")

    groups, scratch = leftovers(stage, cgroup)
    note(f"cleanup after all runs: cgroups {groups or 'none'}; scratch {scratch or 'none'}; isolyn health {health.get('status')} in_flight {health.get('in_flight')} quarantined {health.get('quarantined')}")
    (out / "checks.txt").write_text("\n\n".join(checks) + "\n")
    (out / "operational.txt").write_text("\n".join(operational) + "\n")
    shutil.rmtree(root)
    if groups or scratch:
        raise SystemExit("sandbox state left behind")


if __name__ == "__main__":
    main()
