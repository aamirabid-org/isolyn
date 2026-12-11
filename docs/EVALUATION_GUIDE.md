# Hands-on evaluation guide

This guide takes you through Isolyn the way an application developer would meet it. You build three operator-registered WebAssembly workloads and pin them in a configuration. You then run them through the CLI, the loopback HTTP API, small Python and Node.js applications, and the Rust library. Finally, you exercise concurrency, admission limits, policy rejection, resource limits and cancellation.

Every command and file below was run as written on December 11, 2026. The environment was macOS ARM64 with Rust 1.100.1, Python 3.13, Node.js 22.4 and Isolyn revision `2fb80da`. Timings in sample output vary between machines. Native gVisor execution runs only on the approved Linux worker, described in [step 11](#11-native-linux-workloads).

## 1. Prerequisites

- Stable Rust from rustup, plus the WASI Preview 1 target for building guest programs: `rustup target add wasm32-wasip1`.
- Python 3.9 or later, using only the standard library.
- Node.js 18 or later, for its built-in `fetch`.
- `curl`.
- Nothing privileged. Isolyn runs as your user, and the Wasmtime runtime needs no system configuration.

## 2. Build Isolyn

From your clone of the repository:

```sh
export REPO=$PWD
cargo build --locked --release --features cli
export ISOLYN=$REPO/target/release/isolyn
$ISOLYN            # prints usage and exits 2
```

The first release build compiles Wasmtime and takes a few minutes. Without `--features cli`, Cargo builds only the library.

## 3. Write and build the workloads

Isolyn runs WASI Preview 1 command modules. A guest reads its input from standard input, writes to standard output and standard error, and reports success or failure through its exit code. It gets no arguments, environment variables, files, sockets or blocking clock waits. A module that imports anything outside that profile is refused when the configuration is checked. For example, Rust's `std::thread::sleep` imports `poll_oneoff`, and `isolyn check` then reports `unsupported host import`.

Create a scratch directory outside the repository and a Cargo package holding three guest programs:

```sh
mkdir -p ~/isolyn-eval/workloads/src/bin && cd ~/isolyn-eval
```

`workloads/Cargo.toml`:

```toml
[package]
name = "isolyn-example-workloads"
version = "0.1.0"
edition = "2024"
publish = false

[dependencies]
serde_json = "1"

[profile.release]
opt-level = "s"
lto = true
strip = true
```

`workloads/src/bin/csv_to_json.rs` is a data transformation. It converts a CSV upload to JSON and rejects input it cannot parse correctly.

```rust
//! Data transformation: CSV with a header row on stdin, JSON array on stdout.
//! Quoted fields are rejected rather than parsed incorrectly.
use std::io::{self, Read, Write};
use std::process::ExitCode;

use serde_json::{Map, Value};

fn main() -> ExitCode {
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        eprintln!("input is not UTF-8");
        return ExitCode::from(2);
    }
    let mut lines = input.lines().filter(|line| !line.is_empty());
    let Some(header) = lines.next() else {
        eprintln!("missing header row");
        return ExitCode::from(2);
    };
    let columns: Vec<&str> = header.split(',').map(str::trim).collect();
    let mut rows = Vec::new();
    for (number, line) in lines.enumerate() {
        if line.contains('"') {
            eprintln!("row {}: quoted fields are not supported", number + 2);
            return ExitCode::from(2);
        }
        let fields: Vec<&str> = line.split(',').map(str::trim).collect();
        if fields.len() != columns.len() {
            eprintln!(
                "row {}: expected {} fields, found {}",
                number + 2,
                columns.len(),
                fields.len()
            );
            return ExitCode::from(2);
        }
        let row: Map<String, Value> = columns
            .iter()
            .zip(fields)
            .map(|(column, field)| {
                let value = field
                    .parse::<f64>()
                    .ok()
                    .and_then(serde_json::Number::from_f64)
                    .map_or_else(|| Value::from(field), Value::Number);
                ((*column).to_owned(), value)
            })
            .collect();
        rows.push(Value::Object(row));
    }
    let mut out = io::stdout().lock();
    serde_json::to_writer(&mut out, &rows).expect("stdout");
    out.write_all(b"\n").expect("stdout");
    ExitCode::SUCCESS
}
```

`workloads/src/bin/primes.rs` is an isolated computation. Its memory and CPU use grow with the input, which makes it useful for exercising limits.

```rust
//! Isolated computation: count the primes below N with a sieve of N bytes.
//! Large N exercises the memory limit; a short deadline exercises the timeout.
use std::io::{self, Read};
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).ok();
    let Ok(limit) = input.trim().parse::<usize>() else {
        eprintln!("expected a decimal integer, got {:?}", input.trim());
        return ExitCode::from(2);
    };
    let mut composite = vec![false; limit];
    let mut count = 0u64;
    for n in 2..limit {
        if !composite[n] {
            count += 1;
            for multiple in (n.saturating_mul(n)..limit).step_by(n) {
                composite[multiple] = true;
            }
        }
    }
    println!("{count}");
    ExitCode::SUCCESS
}
```

`workloads/src/bin/order_router.rs` is a workflow automation step. Business rules decide which actions follow an order event. The guest only decides; your application performs the actions.

```rust
//! Workflow automation: route one order event to the actions a workflow
//! engine should take. The guest decides; the host application acts.
use std::io::{self, Read};
use std::process::ExitCode;

use serde_json::{Value, json};

fn main() -> ExitCode {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).ok();
    let order: Value = match serde_json::from_slice(&input) {
        Ok(order @ Value::Object(_)) => order,
        Ok(_) => {
            eprintln!("invalid order event: expected a JSON object");
            return ExitCode::from(2);
        }
        Err(error) => {
            eprintln!("invalid order event: {error}");
            return ExitCode::from(2);
        }
    };
    let total = order["total"].as_f64().unwrap_or(0.0);
    let country = order["country"].as_str().unwrap_or("");
    let mut actions = Vec::new();
    if total >= 1000.0 {
        actions.push(json!({"action": "require_approval", "queue": "finance"}));
    }
    if !["US", "CA"].contains(&country) {
        actions.push(json!({"action": "customs_check", "country": country}));
    }
    if order["items"]
        .as_array()
        .is_some_and(|items| items.iter().any(|i| i["hazmat"] == true))
    {
        actions.push(json!({"action": "hazmat_review"}));
    }
    if actions.is_empty() {
        actions.push(json!({"action": "auto_fulfil"}));
    }
    println!("{}", json!({"order_id": order["id"], "actions": actions}));
    ExitCode::SUCCESS
}
```

Build the modules and copy them into place as the operator's artifacts:

```sh
(cd workloads && cargo build --release --target wasm32-wasip1)
mkdir -p artifacts && cp workloads/target/wasm32-wasip1/release/*.wasm artifacts/
```

## 4. Configure and check

The operator configuration pins each artifact by SHA-256. A changed file then fails startup instead of running. This script writes `isolyn.toml` with the digests of the files you just built. Rerun it after every rebuild: building the same source in another directory produced different bytes, and therefore a different digest. On Linux, replace `shasum -a 256` with `sha256sum`.

`make-config.sh`:

```sh
#!/bin/sh
# Writes isolyn.toml, pinning each artifact to the digest of the file built here.
set -eu
digest() { shasum -a 256 "$1" | cut -d' ' -f1; }
cat > isolyn.toml <<CONFIG
[policy]
priority = ["wasmtime"]
requirements = { network = "denied", host_filesystem = "denied" }

[admission]
max_in_flight = 2
max_queued = 2

[limits]
timeout_ms = 3000
memory_bytes = 67108864
output_bytes = 65536

[defaults]
timeout_ms = 2000
memory_bytes = 33554432
output_bytes = 65536

[wasmtime]
workers = 2

[service]
listen = "127.0.0.1:7340"

[[artifacts]]
name = "csv-to-json"
runtime = "wasmtime"
path = "artifacts/csv_to_json.wasm"
sha256 = "$(digest artifacts/csv_to_json.wasm)"

[[artifacts]]
name = "primes"
runtime = "wasmtime"
path = "artifacts/primes.wasm"
sha256 = "$(digest artifacts/primes.wasm)"

[[artifacts]]
name = "order-router"
runtime = "wasmtime"
path = "artifacts/order_router.wasm"
sha256 = "$(digest artifacts/order_router.wasm)"

[[workloads]]
name = "csv-to-json"
variants = ["csv-to-json"]

[[workloads]]
name = "primes"
variants = ["primes"]

[[workloads]]
name = "order-router"
variants = ["order-router"]
CONFIG
```

```sh
sh make-config.sh
$ISOLYN check --config isolyn.toml
```

`check` prepares every artifact in every worker and prints the effective bounds, including the per-runtime maximum (`max_timeout_ms` is 3000 for Wasmtime). It also prints each workload's digest. A wrong digest or an unsupported module exits with status 2:

```
isolyn: configuration rejected: artifact csv-to-json: sha256 digest mismatch
isolyn: configuration rejected: artifact sleeper: invalid WASI artifact: unsupported host import
```

The configuration keys are listed in the [API reference](API.md#configuration). The example allows two executions at a time and two waiting. This makes saturation easy to reach in [step 10](#10-behaviour-under-load-and-failure).

## 5. Run workloads from the CLI

`isolyn run` builds the same engine in-process and prints the same JSON document the HTTP API returns. Streams are base64-encoded. This helper prints a readable summary:

`show.py`:

```python
"""Summarize an Isolyn result or rejection read from stdin, decoding the streams."""
import base64
import json
import sys

body = json.load(sys.stdin)
if "error" in body and "outcome" not in body:
    print(f"rejected: {body['error']['code']}: {body['error']['message']}")
    if "decision" in body:
        print("candidates:", ", ".join(f"{c['runtime']}={c['status']}" for c in body["decision"]["candidates"]))
    sys.exit()
print(f"outcome={body['outcome']} exit_code={body.get('exit_code')} "
      f"runtime={body['decision']['selected']} elapsed_us={body['elapsed_us']}")
for stream in ("stdout", "stderr"):
    data = base64.b64decode(body[f"{stream}_base64"])
    if data:
        suffix = " (truncated)" if body[f"{stream}_truncated"] else ""
        print(f"{stream}{suffix}: {data.decode(errors='replace').rstrip()}")
```

```sh
printf 'sku,qty,price\nA-1,3,9.5\nB-2,1,120\n' | $ISOLYN run --config isolyn.toml --workload csv-to-json | python3 show.py
# outcome=succeeded exit_code=0 runtime=wasmtime elapsed_us=986
# stdout: [{"price":9.5,"qty":3.0,"sku":"A-1"},{"price":120.0,"qty":1.0,"sku":"B-2"}]

printf 'sku,qty\nA-1,"3"\n' | $ISOLYN run --config isolyn.toml --workload csv-to-json | python3 show.py
# outcome=guest_failed exit_code=2 runtime=wasmtime elapsed_us=492
# stderr: row 2: quoted fields are not supported

echo 1000000 | $ISOLYN run --config isolyn.toml --workload primes | python3 show.py
# outcome=succeeded exit_code=0 runtime=wasmtime elapsed_us=6875
# stdout: 78498

echo '{"id":"o-17","total":1250,"country":"DE","items":[{"sku":"X","hazmat":true}]}' \
  | $ISOLYN run --config isolyn.toml --workload order-router | python3 show.py
# stdout: {"actions":[{"action":"require_approval","queue":"finance"},{"action":"customs_check","country":"DE"},{"action":"hazmat_review"}],"order_id":"o-17"}
```

The exit status separates the cases: 0 succeeded, 1 the guest or execution did not succeed, 2 usage or configuration error, 3 rejected before execution. At revision `2fb80da`, each `run` prepared every configured worker, about 0.17 s per worker for these three modules. Since M5, `run` applies the same checks but creates one worker per runtime, so startup stays at about 0.17 s for any worker count.

## 6. Start and call the HTTP service

```sh
$ISOLYN serve --config isolyn.toml     # in a second terminal; logs go to stderr
```

```sh
curl -s http://127.0.0.1:7340/v1/health
curl -s http://127.0.0.1:7340/v1/workloads
curl -s -H 'Content-Type: application/json' \
  -d "{\"workload\":\"primes\",\"input_base64\":\"$(printf 1000000 | base64)\"}" \
  http://127.0.0.1:7340/v1/executions | python3 show.py
curl -s -H 'Content-Type: application/json' -d '{"workload":"primes","runtime":"gvisor"}' \
  http://127.0.0.1:7340/v1/selections
# {"decision":{"candidates":[{"runtime":"wasmtime","status":"excluded_by_preference"},{"runtime":"gvisor","status":"disabled_by_policy"}],"selected":null}}
```

`/v1/selections` explains the policy decision without running anything. The service log records one line per request, with identifiers, codes and timings but no guest data:

```
isolyn: execution id=18f0d67d0efcc020-5 status=200 workload=primes runtime=wasmtime outcome=succeeded code=- admission_us=0 elapsed_us=533563
```

## 7. Integrate from Python

`isolyn_client.py` is a small client using only the standard library:

```python
"""A minimal Isolyn client using only the Python standard library."""
import base64
import json
import urllib.error
import urllib.request


class Rejected(Exception):
    def __init__(self, status, body):
        super().__init__(f"{status} {body['error']['code']}: {body['error']['message']}")
        self.status, self.code, self.body = status, body["error"]["code"], body


class Isolyn:
    def __init__(self, url="http://127.0.0.1:7340", timeout=30):
        self.url, self.timeout = url, timeout

    def _call(self, method, path, payload=None):
        data = None if payload is None else json.dumps(payload).encode()
        request = urllib.request.Request(self.url + path, data=data, method=method,
                                         headers={"Content-Type": "application/json"})
        try:
            with urllib.request.urlopen(request, timeout=self.timeout) as response:
                return json.load(response)
        except urllib.error.HTTPError as error:
            raise Rejected(error.code, json.load(error)) from None

    def run(self, workload, data=b"", **limits):
        """Run a workload. Returns (outcome, stdout bytes, full result)."""
        result = self._call("POST", "/v1/executions", {
            "workload": workload,
            "input_base64": base64.b64encode(data).decode(),
            "limits": limits,
        })
        return result["outcome"], base64.b64decode(result["stdout_base64"]), result

    def health(self):
        return self._call("GET", "/v1/health")
```

`orders.py` routes orders through the workflow workload. It handles a guest failure and a rejected request differently:

```python
"""Workflow automation: route incoming orders through the order-router workload."""
import json

from isolyn_client import Isolyn, Rejected

isolyn = Isolyn()
orders = [
    {"id": "o-1", "total": 42.0, "country": "US", "items": [{"sku": "A"}]},
    {"id": "o-2", "total": 1800.0, "country": "DE", "items": [{"sku": "B", "hazmat": True}]},
    "not an order",
]
for order in orders:
    outcome, stdout, result = isolyn.run("order-router", json.dumps(order).encode(), timeout_ms=500)
    if outcome == "succeeded":
        print(json.loads(stdout))
    else:
        print(f"order rejected by the guest: {outcome}, exit {result.get('exit_code')}")

try:
    isolyn.run("order-router", b"{}", timeout_ms=60_000)
except Rejected as error:
    print("rejected:", error, [c["status"] for c in error.body["decision"]["candidates"]])
print("health:", isolyn.health())
```

```sh
python3 orders.py
# {'actions': [{'action': 'auto_fulfil'}], 'order_id': 'o-1'}
# {'actions': [{'action': 'require_approval', 'queue': 'finance'}, {'action': 'customs_check', 'country': 'DE'}, {'action': 'hazmat_review'}], 'order_id': 'o-2'}
# order rejected by the guest: guest_failed, exit 2
# rejected: 422 no_eligible_runtime: no runtime satisfies the request ['invalid_limits', 'disabled_by_policy']
# health: {'in_flight': 0, 'max_in_flight': 2, 'max_queued': 2, 'quarantined': 0, 'queued': 0, 'runtimes': [{'healthy': 2, 'idle': 2, 'runtime': 'wasmtime', 'workers': 2}], 'status': 'ok'}
```

The 60-second timeout exceeds the 3-second ceiling, so the request is refused before execution. The decision gives the reason for each runtime.

## 8. Integrate from Node.js

`import.mjs` converts an uploaded CSV file:

```js
// Data transformation: convert an uploaded CSV file to JSON through the csv-to-json workload.
const url = process.env.ISOLYN_URL ?? "http://127.0.0.1:7340";

async function run(workload, input, limits = {}) {
  const response = await fetch(`${url}/v1/executions`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ workload, input_base64: Buffer.from(input).toString("base64"), limits }),
  });
  const body = await response.json();
  if (!response.ok) throw new Error(`${response.status} ${body.error.code}: ${body.error.message}`);
  return body;
}

const csv = "sku,qty,price\nA-1,3,9.5\nB-2,1,120\n";
const ok = await run("csv-to-json", csv, { timeout_ms: 500 });
console.log(ok.outcome, JSON.parse(Buffer.from(ok.stdout_base64, "base64")));

const bad = await run("csv-to-json", "sku,qty\nA-1\n");
console.log(bad.outcome, "exit", bad.exit_code, Buffer.from(bad.stderr_base64, "base64").toString().trim());

try {
  await run("csv-to-json", csv, { memory_bytes: 1 << 30 });
} catch (error) {
  console.log("rejected:", error.message);
}
```

```sh
node import.mjs
# succeeded [ { price: 9.5, qty: 3, sku: 'A-1' }, { price: 120, qty: 1, sku: 'B-2' } ]
# guest_failed exit 2 row 2: expected 2 fields, found 1
# rejected: 422 no_eligible_runtime: no runtime satisfies the request
```

The repository's own [curl, Python and Node.js examples](api/examples/) use the bundled echo workload and run in CI.

## 9. Embed the Rust library

The library has no service dependencies. An application creates workers, registers the operator's artifacts in each, binds workloads to them, and calls `Engine::execute` from any thread. In this layout `$REPO` is your Isolyn clone:

```sh
mkdir -p embed/src
cat > embed/Cargo.toml <<EOF
[package]
name = "isolyn-embed-example"
version = "0.1.0"
edition = "2024"
publish = false

[dependencies]
isolyn = { path = "$REPO" }
sha2 = "0.10"
EOF
```

`embed/src/main.rs`:

```rust
//! Embed the managed engine: register operator-built artifacts, run them from
//! several threads, and cancel one in flight.
use std::num::NonZeroUsize;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use isolyn::engine::{
    CompletedExecution, Engine, EngineError, Policy, Preference, Request, Runtime, Variant, Worker,
};
use isolyn::{Access, CancellationToken, Executor, Limits, Requirement};
use sha2::{Digest, Sha256};

const WORKLOADS: [(&str, &str); 3] = [
    ("csv-to-json", "artifacts/csv_to_json.wasm"),
    ("primes", "artifacts/primes.wasm"),
    ("order-router", "artifacts/order_router.wasm"),
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // In production the expected digests come from your release records, not
    // from hashing the file you are about to trust.
    let mut artifacts = Vec::new();
    for (name, path) in WORKLOADS {
        let wasm = std::fs::read(path)?;
        let digest: [u8; 32] = Sha256::digest(&wasm).into();
        artifacts.push((name, wasm, digest));
    }

    let mut workers = Vec::new();
    for _ in 0..2 {
        let mut executor = Executor::new()?;
        for (name, wasm, digest) in &artifacts {
            executor.register(name, wasm, *digest)?;
        }
        workers.push(Worker::Wasmtime(executor));
    }
    let ceilings = Limits {
        timeout: Duration::from_secs(3),
        memory_bytes: 64 << 20,
        output_bytes: 64 << 10,
    };
    let policy = Policy::new(
        &[Runtime::Wasmtime],
        &[Requirement::Network(Access::Denied)],
        ceilings,
        false,
    )?;
    let mut engine = Engine::new(policy, workers, NonZeroUsize::new(2).unwrap(), 2);
    for (name, _, digest) in &artifacts {
        engine.register_workload(
            name,
            &[Variant {
                runtime: Runtime::Wasmtime,
                artifact: name,
                digest: *digest,
            }],
        )?;
    }
    let engine = Arc::new(engine);

    let request = |workload, input: &[u8], cancellation| Request {
        workload,
        preference: Preference::Auto,
        input: input.to_vec(),
        limits: Limits {
            timeout: Duration::from_secs(2),
            memory_bytes: 64 << 20,
            output_bytes: 64 << 10,
        },
        requirements: &[],
        cancellation,
    };

    // Two requests in parallel on separate threads.
    let csv = {
        let engine = engine.clone();
        thread::spawn(move || engine.execute(request("csv-to-json", b"a,b\n1,x\n", None)))
    };
    let primes = {
        let engine = engine.clone();
        thread::spawn(move || engine.execute(request("primes", b"1000000", None)))
    };
    for (name, handle) in [("csv-to-json", csv), ("primes", primes)] {
        let report = handle.join().unwrap()?;
        let CompletedExecution::Wasmtime(execution) = report.execution? else {
            unreachable!("the policy allows only Wasmtime");
        };
        println!(
            "{name}: {:?} {}",
            execution.outcome,
            String::from_utf8_lossy(&execution.stdout.bytes).trim()
        );
    }

    // Cancel a long computation from another thread.
    let token = CancellationToken::default();
    let canceller = {
        let token = token.clone();
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(50));
            token.cancel()
        })
    };
    let report = engine.execute(request("primes", b"60000000", Some(&token)))?;
    canceller.join().unwrap();
    if let CompletedExecution::Wasmtime(execution) = report.execution? {
        println!(
            "cancelled run: {:?} after {:?}",
            execution.outcome, execution.elapsed
        );
    }

    // Policy is enforced before anything runs.
    match engine.execute(Request {
        preference: Preference::Explicit(Runtime::Gvisor),
        ..request("primes", b"10", None)
    }) {
        Err(EngineError::NoEligibleRuntime(decision)) => {
            println!("rejected: {:?}", decision.candidates)
        }
        other => println!("unexpected: {:?}", other.map(|r| r.decision)),
    }
    println!("capacity after: {:?}", engine.capacity());
    Ok(())
}
```

```sh
cargo run --release --manifest-path embed/Cargo.toml     # from ~/isolyn-eval, where artifacts/ is
# csv-to-json: Succeeded [{"a":1.0,"b":"x"}]
# primes: Succeeded 78498
# cancelled run: Cancelled after 52.979917ms
# rejected: [Candidate { runtime: Wasmtime, status: ExcludedByPreference }, Candidate { runtime: Gvisor, status: DisabledByPolicy }]
# capacity after: Capacity { idle: [2, 0], healthy: [2, 0], in_flight: 0, queued: 0, quarantined: 0, max_in_flight: 2, max_queued: 2 }
```

Two details are visible here. The application computes digests itself, which needs `sha2`. Results arrive as a per-runtime `CompletedExecution`, so reading the outcome and streams needs a match on the runtime. The [repository review](REPOSITORY_REVIEW.md) proposes improving both.

## 10. Behaviour under load and failure

**Concurrency and admission.** `saturate.py` sends six slow requests at once. Two slots run and two queue. The remaining two are refused immediately instead of waiting in a hidden queue:

```python
"""Admission: send six slow requests at once to a service with 2 running and 2 queued slots."""
from collections import Counter
from concurrent.futures import ThreadPoolExecutor

from isolyn_client import Isolyn, Rejected

isolyn = Isolyn()


def one(_):
    try:
        outcome, stdout, result = isolyn.run("primes", b"60000000", memory_bytes=67108864, timeout_ms=3000)
        return f"{outcome} admission_us={result['admission_us']}"
    except Rejected as error:
        return f"rejected {error.status} {error.code}"


with ThreadPoolExecutor(6) as pool:
    results = list(pool.map(one, range(6)))
for line in results:
    print(line)
print(Counter(line.split()[0] + " " + line.split()[1] if line.startswith("rejected") else line.split()[0] for line in results))
```

```sh
python3 saturate.py
# rejected 503 queue_full
# succeeded admission_us=541003
# rejected 503 queue_full
# succeeded admission_us=0
# succeeded admission_us=2
# succeeded admission_us=533503
# Counter({'succeeded': 4, 'rejected 503': 2})
```

Queued requests report their wait in `admission_us`, and the wait counts against their deadline.

**Resource limits.** Each limit produces a distinct outcome:

```sh
echo 200000000 | $ISOLYN run --config isolyn.toml --workload primes --memory-bytes 67108864 | python3 show.py
# outcome=resource_exhausted ...      a 200 MB sieve exceeds the 64 MiB memory limit
echo 50000000 | $ISOLYN run --config isolyn.toml --workload primes --memory-bytes 67108864 --timeout-ms 20 | python3 show.py
# outcome=timed_out ... elapsed_us=20630
printf 'sku,qty,price\nA-1,3,9.5\nB-2,1,120\n' | $ISOLYN run --config isolyn.toml --workload csv-to-json --output-bytes 16 | python3 show.py
# outcome=succeeded ...
# stdout (truncated): [{"price":9.5,"q
echo 1 | $ISOLYN run --config isolyn.toml --workload primes --timeout-ms 4000 | python3 show.py
# rejected: no_eligible_runtime: no runtime satisfies the request
# candidates: wasmtime=invalid_limits, gvisor=disabled_by_policy
```

**Policy.** Requests can add requirements but never relax the operator's. A named runtime goes through the same checks:

```sh
echo 1 | $ISOLYN run --config isolyn.toml --workload primes --require network=allowed | python3 show.py
# rejected: conflicting_requirements: network requirement "allowed" conflicts with "denied"
echo 1 | $ISOLYN run --config isolyn.toml --workload primes --runtime gvisor | python3 show.py
# rejected: no_eligible_runtime: no runtime satisfies the request
# candidates: wasmtime=excluded_by_preference, gvisor=disabled_by_policy
```

**Cancellation.** A client that disconnects cancels its execution, and capacity returns after cleanup:

```sh
curl -s --max-time 0.2 -H 'Content-Type: application/json' \
  -d "{\"workload\":\"primes\",\"input_base64\":\"$(printf 60000000 | base64)\",\"limits\":{\"memory_bytes\":67108864}}" \
  http://127.0.0.1:7340/v1/executions; echo "curl exit $?"
curl -s http://127.0.0.1:7340/v1/health      # in_flight is 0 again
# service log: ... workload=primes runtime=wasmtime outcome=cancelled ... elapsed_us=208161
```

In the CLI, Ctrl-C during `isolyn run` cancels the execution through the same token, and the printed result has outcome `cancelled`. Pressed during startup, before the engine runs anything, it ends the process.

**Local exposure.** The service refuses requests a web page or a rebinding DNS name could send:

```sh
curl -s -H 'Host: evil.example:7340' http://127.0.0.1:7340/v1/health          # invalid_host
curl -s -H 'Origin: https://evil.example' http://127.0.0.1:7340/v1/health      # origin_forbidden
curl -s -d 'workload=primes' http://127.0.0.1:7340/v1/executions               # unsupported_media_type
```

Stop the service with Ctrl-C or `SIGTERM`. It cancels in-flight work, waits for cleanup, and exits 0 only when every slot has drained:

```
isolyn: stopped drained=true quarantined=0
```

## 11. Native Linux workloads

The gVisor runtime runs static Linux AMD64 executables under a root-owned, operator-configured worker. Do not run it on your development machine. The approved environment is the `gvisor-native.yml` workflow, which runs on a disposable GitHub-hosted AMD64 runner:

```sh
gh workflow run gvisor-native.yml --ref main
gh run watch "$(gh run list --workflow gvisor-native.yml --limit 1 --json databaseId --jq '.[0].databaseId')"
gh run download <run-id> -D native-evidence
```

The run covers the following:

- Native echo, host-file and network denial, cgroup memory, CPU and PID limits.
- Active cancellation, concurrent workers and cleanup-failure quarantine.
- The native HTTP and CLI comparison, including client-disconnect cancellation.
- The matched Isolyn-versus-runsc benchmark.

`verification.log` holds the test output and cleanup snapshots. `environment.txt` and `matched.csv` hold the runner details and raw timings. A run uses about 7 minutes of the Actions allowance.

The workflow runs only the repository's fixtures. Running the workloads from this guide natively would mean building them as static Linux executables and adding them to the workflow. That is planned as the mixed-runtime workload set in [M5](M5_PLAN.md), not something to improvise on a host.

## 12. Evaluation summary

| Area | Observation |
|---|---|
| Installation | One Cargo build and one Rust target. No privileged steps for Wasmtime. Native gVisor needs a dedicated root worker, so evaluating it means dispatching the workflow, not installing anything. |
| Configuration | Explicit and fail-closed. Unknown keys, digest mismatches and unsupported imports stop startup with a specific message. At `2fb80da`, `check` accepted a timeout ceiling above the runtime's 3-second maximum. M5 rejects such ceilings at startup. |
| Integration effort | The Python and Node.js clients are about 40 lines each using standard libraries. The JSON contract and its schema are the integration surface. The embedding example is about 100 lines of code. It needs `sha2` and a per-runtime match to read results. |
| Error clarity | Codes are stable, and decisions name the reason for each runtime. At `2fb80da`, `invalid_limits` did not say which limit or the allowed maximum; M5 adds both to the message. `resource_exhausted` does not say which resource. |
| Developer experience | Base64 streams make raw CLI output hard to read without a helper such as `show.py`. Before M5, each `isolyn run` prepared every configured worker even for a single execution. |

These observations are tracked as recommendations in the [repository review](REPOSITORY_REVIEW.md#prioritized-recommendations).
