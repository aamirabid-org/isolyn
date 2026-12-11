//! Loopback HTTP/1.1 service over the managed engine.
//!
//! The engine's bounded queue is the only work queue. Each admitted or queued
//! execution holds one blocking thread and one execution slot, and the slot
//! count equals the engine's in-flight plus queue capacity. A request that
//! finds no free slot is rejected immediately with `queue_full`.

use std::collections::HashMap;
use std::convert::Infallible;
use std::future::poll_fn;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use hyper::body::{Body, Incoming};
use hyper::header::{self, HeaderMap};
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Method, Request, Response};
use hyper_util::rt::{TokioIo, TokioTimer};
use isolyn::CancellationToken;
use serde_json::{Value, json};
use tokio::io::AsyncWriteExt;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Semaphore;

use super::config::{Config, workloads_json};
use super::wire::{self, Code, ExecutionRequest, Ids, Prepared, Rejection};

const MAX_HEADER_BYTES: usize = 16 * 1024;
const READ_BUFFER_BYTES: usize = 64 * 1024;
/// Time allowed for backends to confirm cleanup after shutdown cancellation.
const SHUTDOWN_CLEANUP_GRACE: Duration = Duration::from_secs(15);

struct Active {
    shutting_down: bool,
    next: u64,
    tokens: HashMap<u64, CancellationToken>,
}

struct State {
    config: Config,
    allowed_hosts: [String; 2],
    max_body: usize,
    executions: Arc<Semaphore>,
    active: Mutex<Active>,
    ids: Ids,
}

impl State {
    fn new(config: Config, local: SocketAddr) -> Self {
        let port = local.port();
        let address = match local {
            SocketAddr::V4(v4) => format!("{}:{port}", v4.ip()),
            SocketAddr::V6(v6) => format!("[{}]:{port}", v6.ip()),
        };
        Self {
            allowed_hosts: [address, format!("localhost:{port}")],
            max_body: wire::max_request_bytes(config.max_input_bytes()),
            executions: Arc::new(Semaphore::new(config.execution_slots)),
            active: Mutex::new(Active {
                shutting_down: false,
                next: 0,
                tokens: HashMap::new(),
            }),
            ids: Ids::new(),
            config,
        }
    }

    fn lock_active(&self) -> std::sync::MutexGuard<'_, Active> {
        self.active
            .lock()
            .expect("active execution registry is poisoned")
    }

    /// Track a token for shutdown cancellation. Returns `None` once shutdown
    /// has begun, so no execution starts after the final cancellation sweep.
    fn register(&self, token: &CancellationToken) -> Option<u64> {
        let mut active = self.lock_active();
        if active.shutting_down {
            return None;
        }
        let key = active.next;
        active.next += 1;
        active.tokens.insert(key, token.clone());
        Some(key)
    }

    fn known_workload(&self, name: &str) -> bool {
        self.config.workloads.iter().any(|w| w.name == name)
    }
}

/// Cancels an execution whose request future is dropped, which is how hyper
/// reports a client that disconnects before the response.
struct CancelOnDrop {
    state: Arc<State>,
    id: String,
    key: u64,
    token: CancellationToken,
    finished: bool,
}

impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        if !self.finished {
            self.token.cancel();
            eprintln!(
                "isolyn: execution id={} cancelled: client disconnected",
                self.id
            );
        }
        self.state.lock_active().tokens.remove(&self.key);
    }
}

pub fn serve(config: Config, listen: Option<SocketAddr>) -> Result<bool, String> {
    let listen = listen.unwrap_or(config.service.listen);
    if !listen.ip().is_loopback() {
        return Err(format!(
            "{listen} is not a loopback address; remote exposure is not supported"
        ));
    }
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .max_blocking_threads(config.execution_slots)
        .enable_io()
        .enable_time()
        .build()
        .map_err(|e| format!("service runtime: {e}"))?;
    runtime.block_on(run(config, listen))
}

async fn run(config: Config, listen: SocketAddr) -> Result<bool, String> {
    let listener = TcpListener::bind(listen)
        .await
        .map_err(|e| format!("listen on {listen}: {e}"))?;
    let local = listener
        .local_addr()
        .map_err(|e| format!("listen on {listen}: {e}"))?;
    let slots = u32::try_from(config.execution_slots).expect("bounded by configuration");
    let state = Arc::new(State::new(config, local));
    eprintln!("isolyn: listening on http://{local}");
    let accept = tokio::spawn(accept_loop(listener, state.clone()));

    shutdown_signal().await?;
    accept.abort();
    {
        let mut active = state.lock_active();
        active.shutting_down = true;
        for token in active.tokens.values() {
            token.cancel();
        }
    }
    eprintln!("isolyn: shutting down; cancelled in-flight executions");
    let grace = state.config.ceilings.timeout + SHUTDOWN_CLEANUP_GRACE;
    let drained = tokio::time::timeout(grace, state.executions.acquire_many(slots))
        .await
        .is_ok();
    let capacity = state.config.engine.capacity();
    let clean = drained && capacity.quarantined == 0;
    eprintln!(
        "isolyn: stopped drained={drained} quarantined={}",
        capacity.quarantined
    );
    Ok(clean)
}

async fn shutdown_signal() -> Result<(), String> {
    let (sender, mut receiver) = tokio::sync::mpsc::channel(1);
    let interrupt = sender.clone();
    tokio::spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            let _ = interrupt.send(()).await;
        }
    });
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let mut terminate =
            signal(SignalKind::terminate()).map_err(|e| format!("signal handler: {e}"))?;
        tokio::spawn(async move {
            terminate.recv().await;
            let _ = sender.send(()).await;
        });
    }
    receiver.recv().await;
    Ok(())
}

async fn accept_loop(listener: TcpListener, state: Arc<State>) {
    let connections = Arc::new(Semaphore::new(state.config.service.max_connections));
    loop {
        let stream = match listener.accept().await {
            Ok((stream, _)) => stream,
            Err(error) => {
                eprintln!("isolyn: accept failed: {error}");
                tokio::time::sleep(Duration::from_millis(50)).await;
                continue;
            }
        };
        let Ok(permit) = connections.clone().try_acquire_owned() else {
            tokio::spawn(refuse(stream));
            continue;
        };
        let state = state.clone();
        tokio::spawn(async move {
            let _permit = permit;
            let header_timeout = state.config.service.header_timeout;
            let service = service_fn(move |request| {
                let state = state.clone();
                async move { Ok::<_, Infallible>(route(state, request).await) }
            });
            let _ = http1::Builder::new()
                .timer(TokioTimer::new())
                .header_read_timeout(header_timeout)
                .max_buf_size(READ_BUFFER_BYTES)
                .max_header_size(MAX_HEADER_BYTES)
                .half_close(false)
                .serve_connection(TokioIo::new(stream), service)
                .await;
        });
    }
}

async fn refuse(mut stream: TcpStream) {
    let body = wire::rejection_json(
        None,
        &Rejection::new(Code::TooManyConnections, "too many open connections"),
    )
    .to_string();
    let response = format!(
        "HTTP/1.1 503 Service Unavailable\r\ncontent-type: application/json\r\n\
         content-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = tokio::time::timeout(Duration::from_secs(1), async {
        stream.write_all(response.as_bytes()).await?;
        stream.shutdown().await
    })
    .await;
}

async fn route(state: Arc<State>, request: Request<Incoming>) -> Response<String> {
    if let Err(rejection) = check_headers(&state, request.headers(), request.uri()) {
        log_request("-", &rejection);
        return rejection_response(None, rejection);
    }
    let path = request.uri().path().to_owned();
    let method = request.method().clone();
    match (path.as_str(), method) {
        ("/v1/health", Method::GET) => json_response(200, health(&state)),
        ("/v1/workloads", Method::GET) => json_response(200, workloads_json(&state.config)),
        ("/v1/selections", Method::POST) => select(&state, request).await,
        ("/v1/executions", Method::POST) => execute(state, request).await,
        ("/v1/health" | "/v1/workloads", _) => method_not_allowed("GET"),
        ("/v1/selections" | "/v1/executions", _) => method_not_allowed("POST"),
        _ => rejection_response(None, Rejection::new(Code::NotFound, "unknown endpoint")),
    }
}

/// Reject requests that did not come from a local client addressing this
/// listener. A Host check defeats DNS rebinding; browsers always send Origin
/// on POST and Sec-Fetch-Site on modern requests.
fn check_headers(state: &State, headers: &HeaderMap, uri: &hyper::Uri) -> Result<(), Rejection> {
    let mut hosts = headers.get_all(header::HOST).iter();
    let host = hosts.next().and_then(|value| value.to_str().ok());
    let valid_host = hosts.next().is_none()
        && uri.authority().is_none()
        && host.is_some_and(|host| {
            state
                .allowed_hosts
                .iter()
                .any(|allowed| allowed.eq_ignore_ascii_case(host))
        });
    if !valid_host {
        return Err(Rejection::new(
            Code::InvalidHost,
            "Host must name the loopback listener",
        ));
    }
    let cross_site = headers
        .get("sec-fetch-site")
        .is_some_and(|value| value != "none");
    if headers.contains_key(header::ORIGIN) || cross_site {
        return Err(Rejection::new(
            Code::OriginForbidden,
            "browser-origin requests are not accepted",
        ));
    }
    Ok(())
}

fn is_json(headers: &HeaderMap) -> bool {
    let mut values = headers.get_all(header::CONTENT_TYPE).iter();
    let (Some(value), None) = (values.next(), values.next()) else {
        return false;
    };
    let Ok(value) = value.to_str() else {
        return false;
    };
    let mut parts = value.split(';').map(str::trim);
    parts
        .next()
        .is_some_and(|media| media.eq_ignore_ascii_case("application/json"))
        && parts.all(|parameter| parameter.eq_ignore_ascii_case("charset=utf-8"))
}

/// hyper removes chunked framing but passes any other transfer coding, and
/// every content coding, through undecoded. Isolyn decodes neither.
fn has_unsupported_coding(headers: &HeaderMap) -> bool {
    headers.contains_key(header::CONTENT_ENCODING)
        || headers
            .get_all(header::TRANSFER_ENCODING)
            .iter()
            .any(|value| !value.as_bytes().eq_ignore_ascii_case(b"chunked"))
}

async fn read_prepared(state: &State, request: Request<Incoming>) -> Result<Prepared, Rejection> {
    if !is_json(request.headers()) {
        return Err(Rejection::new(
            Code::UnsupportedMediaType,
            "Content-Type must be application/json",
        ));
    }
    if has_unsupported_coding(request.headers()) {
        return Err(Rejection::new(
            Code::UnsupportedMediaType,
            "content codings and transfer codings other than chunked are not supported",
        ));
    }
    let too_large = || {
        Rejection::new(
            Code::PayloadTooLarge,
            format!("request body exceeds {} bytes", state.max_body),
        )
    };
    let declared = request
        .headers()
        .get(header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok()?.parse::<u64>().ok());
    if declared.is_some_and(|length| length > state.max_body as u64) {
        return Err(too_large());
    }
    let mut body = request.into_body();
    let read = async {
        let mut bytes = Vec::with_capacity(declared.unwrap_or(0) as usize);
        while let Some(frame) = poll_fn(|cx| Pin::new(&mut body).poll_frame(cx)).await {
            let frame = frame
                .map_err(|e| Rejection::new(Code::InvalidRequest, format!("request body: {e}")))?;
            if let Ok(data) = frame.into_data() {
                if data.len() > state.max_body - bytes.len() {
                    return Err(too_large());
                }
                bytes.extend_from_slice(&data);
            }
        }
        Ok(bytes)
    };
    let bytes = tokio::time::timeout(state.config.service.body_timeout, read)
        .await
        .map_err(|_| {
            Rejection::new(
                Code::RequestTimeout,
                "request body was not received in time",
            )
        })??;
    ExecutionRequest::parse(&bytes)?.prepare(state.config.defaults)
}

async fn select(state: &State, request: Request<Incoming>) -> Response<String> {
    let result = match read_prepared(state, request).await {
        Ok(prepared) => prepared.select(&state.config.engine),
        Err(rejection) => Err(rejection),
    };
    match result {
        Ok(decision) => json_response(200, json!({ "decision": wire::decision_json(&decision) })),
        Err(rejection) => {
            log_request("selection", &rejection);
            rejection_response(None, rejection)
        }
    }
}

async fn execute(state: Arc<State>, request: Request<Incoming>) -> Response<String> {
    let id = state.ids.next();
    let prepared = match read_prepared(&state, request).await {
        Ok(prepared) => prepared,
        Err(rejection) => {
            log_execution(
                &id,
                "-",
                rejection.code.http_status(),
                &wire::rejection_json(None, &rejection),
            );
            return rejection_response(Some(&id), rejection);
        }
    };
    let Ok(slot) = state.executions.clone().try_acquire_owned() else {
        let rejection = Rejection::new(Code::QueueFull, "execution capacity and queue are full");
        log_execution(&id, "-", 503, &wire::rejection_json(None, &rejection));
        return rejection_response(Some(&id), rejection);
    };
    let token = CancellationToken::default();
    let Some(key) = state.register(&token) else {
        return rejection_response(
            Some(&id),
            Rejection::new(Code::ShuttingDown, "the service is shutting down"),
        );
    };
    let mut guard = CancelOnDrop {
        state: state.clone(),
        id: id.clone(),
        key,
        token: token.clone(),
        finished: false,
    };
    let task_state = state.clone();
    let task_id = id.clone();
    let task = tokio::task::spawn_blocking(move || {
        let _slot = slot;
        let workload = prepared.workload.clone();
        let logged = if task_state.known_workload(&workload) {
            workload.as_str()
        } else {
            "-"
        };
        let (status, body) = match prepared.execute(&task_state.config.engine, &token) {
            Ok(report) => (200, wire::report_json(&task_id, &workload, &report)),
            Err(rejection) => (
                rejection.code.http_status(),
                wire::rejection_json(Some(&task_id), &rejection),
            ),
        };
        log_execution(&task_id, logged, status, &body);
        (status, body)
    });
    let result = task.await;
    guard.finished = true;
    match result {
        Ok((status, body)) => json_response(status, body),
        Err(_) => rejection_response(
            Some(&id),
            Rejection::new(Code::Internal, "execution task failed"),
        ),
    }
}

fn health(state: &State) -> Value {
    let capacity = state.config.engine.capacity();
    // The engine counts an execution until it returns; the service slot is
    // released a moment later, on the blocking thread. Count the slot, so
    // health never shows capacity the service cannot yet admit.
    let held = state.config.execution_slots - state.executions.available_permits();
    let in_flight = capacity.in_flight.max(held.saturating_sub(capacity.queued));
    let runtimes: Vec<Value> = state
        .config
        .runtimes
        .iter()
        .map(|(runtime, workers, _)| {
            let i = match runtime {
                isolyn::engine::Runtime::Wasmtime => 0,
                isolyn::engine::Runtime::Gvisor => 1,
            };
            json!({
                "runtime": wire::runtime_name(*runtime),
                "workers": workers,
                "healthy": capacity.healthy[i],
                "idle": capacity.idle[i],
            })
        })
        .collect();
    json!({
        "status": if capacity.quarantined == 0 { "ok" } else { "degraded" },
        "in_flight": in_flight,
        "queued": capacity.queued,
        "quarantined": capacity.quarantined,
        "max_in_flight": capacity.max_in_flight,
        "max_queued": capacity.max_queued,
        "runtimes": runtimes,
    })
}

/// Logs carry identifiers, codes and timings only. Guest input, output and
/// diagnostic messages are never logged.
fn log_execution(id: &str, workload: &str, status: u16, body: &Value) {
    let field = |value: &Value| value.as_str().unwrap_or("-").to_owned();
    eprintln!(
        "isolyn: execution id={id} status={status} workload={workload} runtime={} outcome={} code={} admission_us={} elapsed_us={}",
        field(&body["decision"]["selected"]),
        field(&body["outcome"]),
        field(&body["error"]["code"]),
        body["admission_us"]
            .as_u64()
            .map_or("-".to_owned(), |v| v.to_string()),
        body["elapsed_us"]
            .as_u64()
            .map_or("-".to_owned(), |v| v.to_string()),
    );
}

fn log_request(route: &str, rejection: &Rejection) {
    eprintln!(
        "isolyn: request route={route} status={} code={}",
        rejection.code.http_status(),
        rejection.code.name()
    );
}

fn json_response(status: u16, body: Value) -> Response<String> {
    let mut text = body.to_string();
    text.push('\n');
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::CACHE_CONTROL, "no-store")
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .body(text)
        .expect("valid response")
}

fn rejection_response(id: Option<&str>, rejection: Rejection) -> Response<String> {
    let code = rejection.code;
    let mut response = json_response(code.http_status(), wire::rejection_json(id, &rejection));
    if matches!(code, Code::PayloadTooLarge | Code::RequestTimeout) {
        // The unread body makes the connection unusable for another request.
        response.headers_mut().insert(
            header::CONNECTION,
            header::HeaderValue::from_static("close"),
        );
    }
    response
}

fn method_not_allowed(allow: &'static str) -> Response<String> {
    let mut response = rejection_response(
        None,
        Rejection::new(Code::MethodNotAllowed, format!("use {allow}")),
    );
    response
        .headers_mut()
        .insert(header::ALLOW, header::HeaderValue::from_static(allow));
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(pairs: &[(&'static str, &'static str)]) -> HeaderMap {
        let mut map = HeaderMap::new();
        for (name, value) in pairs {
            map.append(*name, header::HeaderValue::from_static(value));
        }
        map
    }

    /// Run 48773902622: health reported `in_flight` 0 after the engine
    /// returned but before the service released the execution's slot, and a
    /// request sent in that window was rejected with `queue_full`.
    #[test]
    fn health_counts_an_execution_until_its_service_slot_is_released() {
        use sha2::{Digest, Sha256};
        let dir = tempfile::tempdir().unwrap();
        let wasm = wat::parse_str(include_str!("../../tests/fixtures/echo.wat")).unwrap();
        std::fs::write(dir.path().join("echo.wasm"), &wasm).unwrap();
        let digest: String = Sha256::digest(&wasm)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        let path = dir.path().join("isolyn.toml");
        std::fs::write(
            &path,
            format!(
                "[policy]\npriority = [\"wasmtime\"]\n\n[admission]\nmax_in_flight = 1\nmax_queued = 1\n\n\
                 [limits]\ntimeout_ms = 1000\nmemory_bytes = 16777216\noutput_bytes = 1024\n\n\
                 [wasmtime]\nworkers = 1\n\n[[artifacts]]\nname = \"echo\"\nruntime = \"wasmtime\"\n\
                 path = \"echo.wasm\"\nsha256 = \"{digest}\"\n\n[[workloads]]\nname = \"echo\"\nvariants = [\"echo\"]\n"
            ),
        )
        .unwrap();
        let config = super::super::config::load(&path, super::super::config::Workers::One).unwrap();
        let state = State::new(config, "127.0.0.1:1".parse().unwrap());
        assert_eq!(health(&state)["in_flight"], 0);
        // The engine has returned; the slot is still held by the request.
        let slot = state.executions.clone().try_acquire_owned().unwrap();
        assert_eq!(health(&state)["in_flight"], 1);
        assert_eq!(health(&state)["queued"], 0);
        drop(slot);
        assert_eq!(health(&state)["in_flight"], 0);
    }

    #[test]
    fn content_type_must_be_exactly_json() {
        assert!(is_json(&headers(&[("content-type", "application/json")])));
        assert!(is_json(&headers(&[(
            "content-type",
            "Application/JSON; charset=UTF-8"
        )])));
        for bad in [
            &[][..],
            &[("content-type", "text/plain")],
            &[("content-type", "application/x-www-form-urlencoded")],
            &[("content-type", "application/json; charset=latin1")],
            &[("content-type", "application/json-seq")],
            &[
                ("content-type", "application/json"),
                ("content-type", "application/json"),
            ],
        ] {
            assert!(!is_json(&headers(bad)), "{bad:?}");
        }
    }
}
