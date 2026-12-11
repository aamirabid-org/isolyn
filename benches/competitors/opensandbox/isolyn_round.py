#!/usr/bin/env python3
"""One timed round of Isolyn's gVisor profile for the OpenSandbox comparison
(docs/records/m5/M5_C1_COMPETITORS.md). Runs as root inside the delegated verification
service of .github/workflows/gvisor-native.yml, between OpenSandbox rounds
that run on the host, so the systems alternate on the same runner.

    isolyn_round.py --stage DIR --cgroup DIR --round N --samples N --out DIR

Reuses the service client and configuration of the nsjail harness, staged
next to this file as nsjail_bench.py, so both comparisons time Isolyn the
same way. Writes round-N.csv with the shared competitor columns.
"""
import argparse
import base64
import hashlib
from pathlib import Path

from nsjail_bench import WORKLOADS, Service, leftovers, write_config


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--stage", type=Path, required=True)
    p.add_argument("--cgroup", type=Path, required=True)
    p.add_argument("--round", type=int, required=True)
    p.add_argument("--samples", type=int, required=True)
    p.add_argument("--out", type=Path, required=True)
    a = p.parse_args()
    a.out.mkdir(parents=True, exist_ok=True)
    inputs = {name: (a.stage / "inputs" / f"{name}.input").read_bytes() for name in WORKLOADS}
    native = a.stage / "examples" / "native"
    config = a.out / "isolyn.toml"
    write_config(config, a.stage, a.cgroup, {name: str(native / binary) for name, binary in WORKLOADS.items()})

    service = Service(a.stage / "isolyn", config)
    # One untimed execution per round, as every OpenSandbox path gets.
    service.execute("echo", b"warm")
    rows = []
    for name, data in inputs.items():
        for trial in range(1, a.samples + 1):
            elapsed, _, payload = service.execute(name, data)
            output = base64.b64decode(payload.get("stdout_base64", ""))
            status = "ok" if payload.get("outcome") == "succeeded" else str(payload.get("outcome"))
            rows.append(
                f"isolyn,isolyn_http,{name},{a.round},{trial},{payload.get('elapsed_us', 0) * 1000},"
                f"{elapsed},{status},{len(output)},{hashlib.sha256(output).hexdigest()}"
            )
    health = service.health()
    log = service.stop()
    (a.out / f"round-{a.round}.csv").write_text("\n".join(rows) + "\n")
    (a.out / f"round-{a.round}-service.log").write_text(log)
    groups, scratch = leftovers(a.stage, a.cgroup)
    print(f"isolyn round {a.round}: cgroups {groups or 'none'}; scratch {scratch or 'none'}; "
          f"health in_flight {health.get('in_flight')} quarantined {health.get('quarantined')}")
    if groups or scratch:
        raise SystemExit("sandbox state left behind")


if __name__ == "__main__":
    main()
