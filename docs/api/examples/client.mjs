// Calls a running `isolyn serve` with the fetch API built into Node.js 18+.
const url = process.env.ISOLYN_URL ?? "http://127.0.0.1:7340";

async function call(method, path, body) {
  const response = await fetch(url + path, {
    method,
    headers: body === undefined ? {} : { "Content-Type": "application/json" },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  return { status: response.status, json: await response.json() };
}

async function execute(workload, stdin = Buffer.alloc(0), fields = {}) {
  const { status, json } = await call("POST", "/v1/executions", {
    workload,
    input_base64: stdin.toString("base64"),
    ...fields,
  });
  if (status !== 200) {
    throw new Error(`${status} ${json.error.code}: ${json.error.message}`);
  }
  return json;
}

const health = await call("GET", "/v1/health");
console.log("health", health.status, health.json.status, "in_flight", health.json.in_flight);

const result = await execute("echo", Buffer.from("hello from node"), { limits: { timeout_ms: 500 } });
console.log(
  result.outcome,
  "exit", result.exit_code,
  "runtime", result.decision.selected,
  "stdout", Buffer.from(result.stdout_base64, "base64").toString(),
);

try {
  await execute("echo", Buffer.alloc(0), { runtime: "gvisor" });
} catch (rejected) {
  console.log("rejected:", rejected.message);
}
