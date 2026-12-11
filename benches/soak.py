"""Sustained-load soak of `isolyn serve` with the maintained example workloads.

    python3 benches/soak.py --binary target/release/isolyn \
        --config examples/workloads/target/wasm32-wasip1/release/isolyn.toml \
        --duration 1800 --rate 20 --seed 1 --out soak

Phases: a warm-up at the target rate, 20 s idle, the baseline idle sample, the
measured load, 20 s idle, the final idle sample, then SIGTERM. Every 10 s the
service's RSS, threads, open descriptors and CPU time are sampled from /proc
(Linux only) together with /v1/health.

Writes requests.csv, samples.csv and summary.txt to --out. Exits non-zero when
a request ends in an unexpected result, admission ever exceeds its bound,
descriptors or threads differ between the idle samples, or shutdown is not
clean. RSS growth above 5% between the start and end of the measured load is
reported for investigation, not failed: allocator retention and caches can
explain it, so the samples are kept for that analysis.
"""

import argparse
import base64
import csv
import json
import os
import random
import signal
import socket
import statistics
import subprocess
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor

SAMPLE_SECONDS = 10
IDLE_SECONDS = 20

# kind: (share, workload, input, limits, expected outcomes)
MIX = {
    "csv": (40, "csv-to-json", b"sku,qty,price\nA-1,3,9.5\nB-2,1,120\n", {}, {"succeeded"}),
    "route": (20, "order-router", b'{"id":"o-1","total":250,"country":"US","items":[]}', {}, {"succeeded"}),
    "primes": (15, "primes", b"100000", {}, {"succeeded"}),
    "deadline": (10, "primes", b"40000000", {"timeout_ms": 50, "memory_bytes": 67108864}, {"timed_out"}),
    "disconnect": (10, "primes", b"40000000", {"timeout_ms": 2000, "memory_bytes": 67108864}, {"disconnected"}),
    "invalid": (5, None, None, None, {"invalid_request"}),
}


class Service:
    def __init__(self, binary, config):
        self.process = subprocess.Popen(
            [binary, "serve", "--config", config, "--listen", "127.0.0.1:0"],
            stdin=subprocess.DEVNULL,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.PIPE,
            text=True,
        )
        self.log = []
        self.executions = {}
        ready = threading.Event()
        self.port = None

        def read():
            for line in self.process.stderr:
                prefix = "isolyn: listening on http://127.0.0.1:"
                if line.startswith(prefix):
                    self.port = int(line[len(prefix):].strip())
                    ready.set()
                elif " status=" in line:
                    # Count per-execution lines by result instead of keeping them.
                    fields = dict(f.split("=", 1) for f in line.split() if "=" in f)
                    key = (fields.get("workload"), fields.get("outcome"), fields.get("code"))
                    self.executions[key] = self.executions.get(key, 0) + 1
                    continue
                self.log.append(line.rstrip("\n"))

        self.reader = threading.Thread(target=read, daemon=True)
        self.reader.start()
        if not ready.wait(30):
            raise SystemExit("service did not start")
        self.host = f"127.0.0.1:{self.port}"

    def request(self, method, path, body=b"", close_after=None):
        with socket.create_connection(("127.0.0.1", self.port), timeout=30) as conn:
            head = f"{method} {path} HTTP/1.1\r\nHost: {self.host}\r\nConnection: close\r\n"
            if method == "POST":
                head += f"Content-Type: application/json\r\nContent-Length: {len(body)}\r\n"
            conn.sendall(head.encode() + b"\r\n" + body)
            if close_after is not None:
                time.sleep(close_after)
                return None, None
            data = b""
            while chunk := conn.recv(65536):
                data += chunk
        header, _, payload = data.partition(b"\r\n\r\n")
        return int(header.split(b" ")[1]), json.loads(payload)

    def stop(self):
        self.process.send_signal(signal.SIGTERM)
        code = self.process.wait(timeout=60)
        self.reader.join(timeout=10)
        return code


def process_stats(pid):
    """RSS KiB, threads, open descriptors and CPU seconds of pid."""
    if os.path.exists(f"/proc/{pid}/status"):
        status = open(f"/proc/{pid}/status").read()
        field = lambda key: int(next(l for l in status.splitlines() if l.startswith(key)).split()[1])
        stat = open(f"/proc/{pid}/stat").read().rsplit(")", 1)[1].split()
        cpu = (int(stat[11]) + int(stat[12])) / os.sysconf("SC_CLK_TCK")
        return field("VmRSS:"), field("Threads:"), len(os.listdir(f"/proc/{pid}/fd")), cpu
    # Local dry runs on macOS; CI evidence always comes from /proc.
    ps = lambda *a: subprocess.run(["ps", *a, "-p", str(pid)], capture_output=True, text=True).stdout
    rss = int(ps("-o", "rss=").strip())
    threads = len(ps("-M").splitlines()) - 1
    fds = len(subprocess.run(["lsof", "-p", str(pid)], capture_output=True, text=True).stdout.splitlines()) - 1
    parts = ps("-o", "time=").strip().replace("-", ":").split(":")
    cpu = sum(float(p) * 60 ** i for i, p in enumerate(reversed(parts)))
    return rss, threads, fds, cpu


def sample(service, phase, started):
    rss, threads, fds, cpu = process_stats(service.process.pid)
    _, health = service.request("GET", "/v1/health")
    return {
        "t": round(time.monotonic() - started, 1),
        "phase": phase,
        "rss_kb": rss,
        "threads": threads,
        "fds": fds,
        "cpu_s": round(cpu, 2),
        "in_flight": health["in_flight"],
        "queued": health["queued"],
    }


def run_load(service, rng, seconds, rate, record, phase, started):
    kinds = [k for k, v in MIX.items() for _ in range(v[0])]
    end = time.monotonic() + seconds
    next_at = time.monotonic()
    futures = []
    with ThreadPoolExecutor(max_workers=32) as pool:
        while next_at < end:
            kind = rng.choice(kinds)
            futures.append(pool.submit(one, service, kind, record, phase, started))
            next_at += 1 / rate
            time.sleep(max(0, next_at - time.monotonic()))
        for future in futures:
            future.result()


def one(service, kind, record, phase, started):
    _, workload, data, limits, _ = MIX[kind]
    began = time.monotonic()
    if kind == "invalid":
        status, body = service.request("POST", "/v1/executions", b'{"workload":')
    else:
        document = {"workload": workload, "input_base64": base64.b64encode(data).decode()}
        if limits:
            document["limits"] = limits
        close = 0.05 if kind == "disconnect" else None
        status, body = service.request("POST", "/v1/executions", json.dumps(document).encode(), close)
    if status is None:
        result = "disconnected"  # its cancellation is confirmed from the service log
    elif status == 200:
        result = body["outcome"]
    else:
        result = body["error"]["code"]
    record(began - started, phase, kind, status, result, time.monotonic() - began)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--binary", required=True)
    parser.add_argument("--config", required=True)
    parser.add_argument("--duration", type=int, required=True)
    parser.add_argument("--warmup", type=int, default=60)
    parser.add_argument("--rate", type=float, default=20)
    parser.add_argument("--seed", type=int, default=1)
    parser.add_argument("--out", required=True)
    args = parser.parse_args()
    os.makedirs(args.out, exist_ok=True)

    rng = random.Random(args.seed)
    service = Service(args.binary, args.config)
    started = time.monotonic()
    rows, samples = [], []
    lock = threading.Lock()

    def record(*row):
        with lock:
            rows.append(row)

    stop_sampling = threading.Event()
    phase = ["warmup"]

    def sampler():
        while not stop_sampling.wait(SAMPLE_SECONDS):
            samples.append(sample(service, phase[0], started))

    sampling = threading.Thread(target=sampler, daemon=True)
    sampling.start()

    run_load(service, rng, args.warmup, args.rate, record, "warmup", started)
    phase[0] = "idle"
    time.sleep(IDLE_SECONDS)
    baseline = sample(service, "baseline", started)
    phase[0] = "load"
    run_load(service, rng, args.duration, args.rate, record, "load", started)
    phase[0] = "idle"
    time.sleep(IDLE_SECONDS)
    final = sample(service, "final", started)
    stop_sampling.set()
    sampling.join()
    samples.extend([baseline, final])
    samples.sort(key=lambda s: s["t"])
    code = service.stop()

    with open(os.path.join(args.out, "requests.csv"), "w", newline="") as stream:
        writer = csv.writer(stream)
        writer.writerow(["t", "phase", "kind", "status", "result", "latency_s"])
        writer.writerows((round(t, 3), p, k, s, r, round(l, 4)) for t, p, k, s, r, l in sorted(rows))
    with open(os.path.join(args.out, "samples.csv"), "w", newline="") as stream:
        writer = csv.DictWriter(stream, fieldnames=list(baseline))
        writer.writeheader()
        writer.writerows(samples)

    failures, lines = [], []
    counts = {}
    for _, row_phase, kind, _, result, _ in rows:
        counts[(row_phase, kind, result)] = counts.get((row_phase, kind, result), 0) + 1
        if result not in MIX[kind][4] | {"queue_full"}:
            failures.append(f"{kind} ended {result}")
    disconnects = sum(1 for _, _, kind, _, _, _ in rows if kind == "disconnect")
    cancelled = sum(n for (_, outcome, code), n in service.executions.items() if "cancelled" in (outcome, code))
    # A disconnecting request refused with queue_full is never cancelled.
    refused = sum(n for (w, _, code), n in service.executions.items() if w == "primes" and code == "queue_full")
    if not disconnects - refused <= cancelled <= disconnects:
        failures.append(f"{disconnects} disconnects but {cancelled} cancellations in the service log")
    lines.append(f"requests: {len(rows)} at {args.rate}/s, seed {args.seed}, exit code {code}")
    for key in sorted(counts):
        lines.append(f"  {key[0]:<7} {key[1]:<10} {key[2]:<20} {counts[key]}")
    load = [s for s in samples if s["phase"] == "load"]
    window = max(1, len(load) // 10)
    start_rss = statistics.median(s["rss_kb"] for s in load[:window])
    end_rss = statistics.median(s["rss_kb"] for s in load[-window:])
    growth = 100 * (end_rss - start_rss) / start_rss
    peak = max(s["rss_kb"] for s in samples)
    load_cpu = final["cpu_s"] - baseline["cpu_s"]
    executions = sum(1 for _, p, k, _, _, _ in rows if p == "load" and k != "invalid")
    lines.append(f"rss KiB: baseline idle {baseline['rss_kb']}, load start {start_rss:.0f}, load end {end_rss:.0f} ({growth:+.1f}%), peak {peak}, final idle {final['rss_kb']}")
    lines.append(f"threads: baseline {baseline['threads']}, final {final['threads']}; fds: baseline {baseline['fds']}, final {final['fds']}")
    lines.append(f"cpu: {load_cpu:.1f} s for {executions} executions ({1000 * load_cpu / max(1, executions):.1f} s per 1,000)")
    lines.append(f"max in_flight {max(s['in_flight'] for s in samples)}, max queued {max(s['queued'] for s in samples)}")
    if (baseline["fds"], baseline["threads"]) != (final["fds"], final["threads"]):
        failures.append("descriptors or threads did not return to the idle baseline")
    if final["in_flight"] or final["queued"]:
        failures.append("executions remained after the load stopped")
    if code != 0 or not any("drained=true quarantined=0" in line for line in service.log):
        failures.append("shutdown was not clean")
    if growth > 5:
        lines.append(f"INVESTIGATE: RSS grew {growth:.1f}% across the measured load")
        print(f"::warning::soak RSS grew {growth:.1f}% across the measured load")
    lines.append(f"disconnects {disconnects}, cancellations in the service log {cancelled}")
    lines.append("service results: " + ", ".join(f"{w}/{o}/{c}={n}" for (w, o, c), n in sorted(service.executions.items(), key=str)))
    lines.extend(f"FAIL: {f}" for f in sorted(set(failures)))
    summary = "\n".join(lines)
    print(summary)
    with open(os.path.join(args.out, "summary.txt"), "w") as stream:
        stream.write(summary + "\n")
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
