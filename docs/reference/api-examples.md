# API client examples

Small clients for the local HTTP API. Each one calls a running `isolyn serve`, checks health and runs the bundled echo workload. CI runs all three against every engineering change, and the published-release verification workflow runs them against the published crate.

| File | What it is |
|---|---|
| [`isolyn.toml`](../api/examples/isolyn.toml) | Configuration for the examples: the bundled echo workload and the default listen address |
| [`echo.wasm`](../api/examples/echo.wasm) | The bundled echo workload that the configuration registers |
| [`curl.sh`](../api/examples/curl.sh) | curl. Set `ISOLYN_URL` to override the address |
| [`client.py`](../api/examples/client.py) | Python, standard library only |
| [`client.mjs`](../api/examples/client.mjs) | Node.js 18 or later, with the built-in fetch API |

Start the server from the repository root, then run any client in another terminal:

```sh
cargo run --release --features cli -- serve --config docs/api/examples/isolyn.toml
sh docs/api/examples/curl.sh
```

The request and response formats are in the [CLI and HTTP API reference](api.md) and the [JSON schema](../api/isolyn-v1.schema.json).
