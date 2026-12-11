//! HTTP exposure, transport bounds, admission, disconnects and shutdown.

use crate::schema::*;
use crate::support::*;

#[test]
fn http_rejects_non_local_and_non_json_requests() {
    let (_dir, config) = fixture(&Settings::default());
    let server = Server::start(&config);
    let host = server.host();
    let port = server.addr.port();
    let echo = r#"{"workload":"echo"}"#;
    let post = |headers: &str| {
        format!(
            "POST /v1/executions HTTP/1.1\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{echo}",
            echo.len()
        )
    };
    let json = "Content-Type: application/json\r\n";
    let cases = [
        (
            post(&format!("Host: localhost:{port}\r\n{json}")),
            200,
            None,
        ),
        (
            post(&format!(
                "Host: LOCALHOST:{port}\r\n{json}Sec-Fetch-Site: none\r\n"
            )),
            200,
            None,
        ),
        (
            post(&format!("Host: evil.example:{port}\r\n{json}")),
            421,
            Some("invalid_host"),
        ),
        (
            post(&format!("Host: 127.0.0.1:{}\r\n{json}", port + 1)),
            421,
            Some("invalid_host"),
        ),
        (
            post(&format!("Host: {host}\r\nHost: {host}\r\n{json}")),
            421,
            Some("invalid_host"),
        ),
        (post(json), 421, Some("invalid_host")),
        (
            format!(
                "POST http://{host}/v1/executions HTTP/1.1\r\nHost: {host}\r\n{json}Content-Length: {}\r\nConnection: close\r\n\r\n{echo}",
                echo.len()
            ),
            421,
            Some("invalid_host"),
        ),
        (
            post(&format!("Host: {host}\r\n{json}Origin: http://{host}\r\n")),
            403,
            Some("origin_forbidden"),
        ),
        (
            post(&format!("Host: {host}\r\n{json}Origin: null\r\n")),
            403,
            Some("origin_forbidden"),
        ),
        (
            post(&format!(
                "Host: {host}\r\n{json}Sec-Fetch-Site: cross-site\r\n"
            )),
            403,
            Some("origin_forbidden"),
        ),
        (
            post(&format!(
                "Host: {host}\r\n{json}Sec-Fetch-Site: same-origin\r\n"
            )),
            403,
            Some("origin_forbidden"),
        ),
        (
            post(&format!("Host: {host}\r\nContent-Type: text/plain\r\n")),
            415,
            Some("unsupported_media_type"),
        ),
        (
            post(&format!(
                "Host: {host}\r\nContent-Type: application/x-www-form-urlencoded\r\n"
            )),
            415,
            Some("unsupported_media_type"),
        ),
        (
            post(&format!("Host: {host}\r\n")),
            415,
            Some("unsupported_media_type"),
        ),
        (
            format!("GET /v1/executions HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n"),
            405,
            Some("method_not_allowed"),
        ),
        (
            format!("DELETE /v1/health HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n"),
            405,
            Some("method_not_allowed"),
        ),
        (
            format!("GET /v2/health HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n"),
            404,
            Some("not_found"),
        ),
        (
            "GET /v1/health HTTP/1.0\r\n\r\n".to_owned(),
            421,
            Some("invalid_host"),
        ),
    ];
    for (request, status, code) in cases {
        let (actual, head, body) = exchange(server.addr, request.as_bytes());
        assert_eq!(actual, status, "{request}\n{head}");
        let head = head.to_ascii_lowercase();
        assert!(head.contains("content-type: application/json"), "{head}");
        assert!(head.contains("cache-control: no-store"), "{head}");
        assert!(!head.contains("access-control-"), "{head}");
        let body: Value = serde_json::from_slice(&body).unwrap();
        validate_response(actual, &body);
        if let Some(code) = code {
            assert_eq!(body["error"]["code"], code, "{request}");
        }
        if status == 405 {
            assert!(head.contains("allow: "), "{head}");
        }
    }
    let (status, log) = server.stop();
    assert!(status.success(), "{log}");
}

/// An IPv6 loopback listener applies the same Host rule: the bracketed
/// listener address or `localhost` with its port, and nothing else.
#[test]
fn ipv6_loopback_listener_accepts_only_its_own_host() {
    if std::net::TcpListener::bind("[::1]:0").is_err() {
        eprintln!("SKIPPED: IPv6 loopback is unavailable on this host");
        return;
    }
    let (_dir, config) = fixture(&Settings {
        listen: "[::1]:0",
        ..Settings::default()
    });
    let server = Server::start(&config);
    assert!(server.addr.ip().is_loopback() && server.addr.is_ipv6());
    let port = server.addr.port();
    for (host, status) in [
        (format!("[::1]:{port}"), 200),
        (format!("localhost:{port}"), 200),
        (format!("[::1]:{}", port + 1), 421),
        (format!("::1:{port}"), 421),
        (format!("127.0.0.1:{port}"), 421),
        (format!("[::ffff:127.0.0.1]:{port}"), 421),
        (format!("[0:0:0:0:0:0:0:1]:{port}"), 421),
    ] {
        let (actual, head, _) = exchange(
            server.addr,
            format!("GET /v1/health HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n")
                .as_bytes(),
        );
        assert_eq!(actual, status, "{host}\n{head}");
    }
    let (status, log) = server.stop();
    assert!(status.success(), "{log}");
}

#[test]
fn http_bounds_request_bodies_and_slow_clients() {
    let (_dir, config) = fixture(&Settings {
        header_ms: 300,
        body_ms: 300,
        ..Settings::default()
    });
    let server = Server::start(&config);
    let host = server.host();
    let max_body = (MAX_INPUT_BYTES.div_ceil(3) * 4 + 16 * 1024) as u64;

    // A declared length over the bound is refused before the body is read.
    let (status, head, body) = exchange(
        server.addr,
        format!(
            "POST /v1/executions HTTP/1.1\r\nHost: {host}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n",
            max_body + 1
        )
        .as_bytes(),
    );
    assert_eq!(status, 413, "{head}");
    assert!(head.to_ascii_lowercase().contains("connection: close"));
    let body: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(body["error"]["code"], "payload_too_large");

    // A chunked body is counted as it arrives. The upload runs on its own
    // thread so the early response is read while the client is still sending.
    let mut stream = TcpStream::connect(server.addr).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let mut upload = stream.try_clone().unwrap();
    let head = format!(
        "POST /v1/executions HTTP/1.1\r\nHost: {host}\r\nContent-Type: application/json\r\nTransfer-Encoding: chunked\r\n\r\n"
    );
    let writer = thread::spawn(move || {
        upload.write_all(head.as_bytes())?;
        let chunk = vec![b' '; 64 * 1024];
        let mut sent = 0;
        while sent <= max_body {
            write!(upload, "{:x}\r\n", chunk.len())?;
            upload.write_all(&chunk)?;
            upload.write_all(b"\r\n")?;
            sent += chunk.len() as u64;
        }
        Ok::<_, std::io::Error>(())
    });
    let (status, _, body) = read_response(&mut stream);
    let _ = writer.join().unwrap();
    assert_eq!(status, 413);
    assert_eq!(
        serde_json::from_slice::<Value>(&body).unwrap()["error"]["code"],
        "payload_too_large"
    );

    // An accepted body that stops arriving times out.
    let started = Instant::now();
    let (status, _, body) = exchange(
        server.addr,
        format!(
            "POST /v1/executions HTTP/1.1\r\nHost: {host}\r\nContent-Type: application/json\r\nContent-Length: 50\r\n\r\n{{\"work"
        )
        .as_bytes(),
    );
    assert_eq!(status, 408);
    assert_eq!(
        serde_json::from_slice::<Value>(&body).unwrap()["error"]["code"],
        "request_timeout"
    );
    assert!(started.elapsed() >= Duration::from_millis(300));

    // Incomplete headers and idle keep-alive connections are closed.
    for prefix in [&b""[..], b"GET /v1/health HTTP/1.1\r\nHost: "] {
        let mut stream = TcpStream::connect(server.addr).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        stream.write_all(prefix).unwrap();
        let started = Instant::now();
        let mut rest = Vec::new();
        let _ = stream.read_to_end(&mut rest);
        let waited = started.elapsed();
        assert!(
            waited >= Duration::from_millis(250) && waited < Duration::from_secs(4),
            "{waited:?}"
        );
        assert!(!String::from_utf8_lossy(&rest).contains(" 200 "));
    }
    let (status, log) = server.stop();
    assert!(status.success(), "{log}");
}

#[test]
fn http_caps_open_connections() {
    let (_dir, config) = fixture(&Settings {
        connections: 2,
        header_ms: 5_000,
        ..Settings::default()
    });
    let server = Server::start(&config);
    let held: Vec<TcpStream> = (0..2)
        .map(|_| TcpStream::connect(server.addr).unwrap())
        .collect();
    // Give the accept loop time to take both permits.
    thread::sleep(Duration::from_millis(100));
    let mut refused = TcpStream::connect(server.addr).unwrap();
    refused
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let (status, _, body) = read_response(&mut refused);
    assert_eq!(status, 503);
    assert_eq!(
        serde_json::from_slice::<Value>(&body).unwrap()["error"]["code"],
        "too_many_connections"
    );
    drop(held);
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        let mut stream = TcpStream::connect(server.addr).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        write!(
            stream,
            "GET /v1/health HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
            server.host()
        )
        .unwrap();
        if read_response(&mut stream).0 == 200 {
            break;
        }
        assert!(
            Instant::now() < until,
            "released connections were not reused"
        );
        thread::sleep(Duration::from_millis(20));
    }
    let (status, log) = server.stop();
    assert!(status.success(), "{log}");
}

/// A keep-alive connection the test holds through the saturated phase. Its
/// requests reuse one server slot, so the test never depends on when the
/// server releases the slot of a connection the client has just closed: the
/// server holds a closed connection's slot until it has finished with it, and
/// a client that has read the whole response may connect again before then.
struct Control {
    stream: TcpStream,
    host: String,
}

impl Control {
    fn open(server: &Server) -> Self {
        let stream = TcpStream::connect(server.addr).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        Self {
            stream,
            host: server.host(),
        }
    }

    fn send(&mut self, request: &str) -> (u16, Value) {
        self.stream.write_all(request.as_bytes()).unwrap();
        let (status, head, body) = read_response(&mut self.stream);
        assert!(
            !head.to_ascii_lowercase().contains("connection: close"),
            "the control connection was closed: {head}"
        );
        (status, serde_json::from_slice(&body).unwrap())
    }

    fn health(&mut self) -> Value {
        let request = format!("GET /v1/health HTTP/1.1\r\nHost: {}\r\n\r\n", self.host);
        let (status, health) = self.send(&request);
        assert_eq!(status, 200, "{health}");
        health
    }

    fn post(&mut self, path: &str, body: &str) -> (u16, Value) {
        let request = format!(
            "POST {path} HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\n\
             Content-Length: {}\r\n\r\n{body}",
            self.host,
            body.len()
        );
        self.send(&request)
    }

    /// Polls health on this connection until `field` reaches `count`.
    fn wait_for(&mut self, field: &str, count: u64) {
        let until = Instant::now() + Duration::from_secs(5);
        while self.health()[field] != count {
            assert!(Instant::now() < until, "{field} never reached {count}");
            thread::sleep(Duration::from_millis(5));
        }
    }
}

/// Saturated admission and slow clients at the same time. One execution runs
/// and one waits; three slow clients and one keep-alive connection fill the
/// connection cap. New work is still refused at once, a connection over the
/// cap is refused, the slow clients are dropped at their deadlines while the
/// executions continue, health is served again during the saturation, and
/// nothing is left in flight or queued at the end.
#[test]
fn http_slow_clients_during_saturation_are_bounded_and_release_everything() {
    let (_dir, config) = fixture(&Settings {
        in_flight: 1,
        queued: 1,
        connections: 6,
        header_ms: 1_000,
        body_ms: 1_000,
        ..Settings::default()
    });
    let server = Arc::new(Server::start(&config));
    let host = server.host();
    // Every health poll and the refused submission below go over this one
    // connection, so no connection the client has closed can still hold a
    // slot while the cap is full.
    let mut control = Control::open(&server);
    // The queued request's deadline ends before the running one finishes, so
    // it expires in the queue rather than being admitted at the last moment.
    let spin = |server: &Arc<Server>, timeout_ms| {
        let server = server.clone();
        thread::spawn(move || server.post("/v1/executions", &spin_request(timeout_ms)))
    };
    let running = spin(&server, 3_000);
    control.wait_for("in_flight", 1);
    let queued = spin(&server, 2_500);
    control.wait_for("queued", 1);

    let slow_started = Instant::now();
    let prefixes = [
        Vec::new(),
        format!("GET /v1/health HTTP/1.1\r\nHost: {host}").into_bytes(),
        format!(
            "POST /v1/executions HTTP/1.1\r\nHost: {host}\r\nContent-Type: application/json\r\nContent-Length: 50\r\n\r\n{{\"work"
        )
        .into_bytes(),
    ];
    let slow: Vec<TcpStream> = prefixes
        .iter()
        .map(|prefix| {
            let mut stream = TcpStream::connect(server.addr).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            stream.write_all(prefix).unwrap();
            stream
        })
        .collect();

    // Admission is full: new work is refused at once, not held by the
    // connections the slow clients occupy.
    let started = Instant::now();
    let (status, full) = control.post("/v1/executions", r#"{"workload":"echo"}"#);
    assert_eq!(
        (status, full["error"]["code"].as_str()),
        (503, Some("queue_full")),
        "{full}"
    );
    assert!(started.elapsed() < Duration::from_millis(500));

    // Two executions, three slow clients and the control connection fill the
    // cap. The server accepts in arrival order, so the slow clients are
    // counted before the next connection. They hold their slots only until
    // their 1 s header deadline, so this part must finish well before then.
    let setup = slow_started.elapsed();
    assert!(
        setup < Duration::from_millis(800),
        "setup took {setup:?}, too close to the slow clients' header deadline"
    );
    let mut refused = TcpStream::connect(server.addr).unwrap();
    refused
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let (status, _, body) = read_response(&mut refused);
    assert_eq!(status, 503);
    assert_eq!(
        serde_json::from_slice::<Value>(&body).unwrap()["error"]["code"],
        "too_many_connections"
    );
    assert!(slow_started.elapsed() < Duration::from_millis(900));

    // Each slow client is closed at its deadline; the partial body receives
    // request_timeout first.
    for (index, mut stream) in slow.into_iter().enumerate() {
        let mut rest = Vec::new();
        let _ = stream.read_to_end(&mut rest);
        let closed = slow_started.elapsed();
        assert!(
            closed >= Duration::from_millis(900) && closed < Duration::from_millis(2_500),
            "slow client {index} closed after {closed:?}"
        );
        let text = String::from_utf8_lossy(&rest);
        assert!(!text.contains(" 200 "), "{text}");
        if index == 2 {
            assert!(text.contains(" 408 "), "{text}");
        }
    }
    // The control connection, idle since the refused submission, is closed
    // at its own header deadline. Every connection the cap counted except
    // the two executions has now been closed by the server.
    let mut rest = Vec::new();
    let _ = control.stream.read_to_end(&mut rest);
    assert!(rest.is_empty(), "{}", String::from_utf8_lossy(&rest));

    // The executions are still holding admission, and health is served.
    let (status, health) = server.get("/v1/health");
    assert_eq!(status, 200);
    assert_eq!(
        (health["in_flight"].as_u64(), health["queued"].as_u64()),
        (Some(1), Some(1))
    );
    assert!(slow_started.elapsed() < Duration::from_millis(2_000));

    let (status, ran) = running.join().unwrap();
    assert_eq!(
        (status, ran["outcome"].as_str()),
        (200, Some("timed_out")),
        "{ran}"
    );
    let (status, expired) = queued.join().unwrap();
    assert_eq!(
        (status, expired["error"]["code"].as_str()),
        (503, Some("admission_timed_out")),
        "{expired}"
    );
    let (_, health) = server.get("/v1/health");
    assert_eq!(
        (health["in_flight"].as_u64(), health["queued"].as_u64()),
        (Some(0), Some(0))
    );
    assert_eq!(health["status"], "ok");

    let server = Arc::try_unwrap(server).ok().unwrap();
    let (status, log) = server.stop();
    assert!(status.success(), "{log}");
}

#[test]
fn http_admission_is_bounded_and_queue_time_counts_against_the_deadline() {
    let (_dir, config) = fixture(&Settings {
        in_flight: 1,
        queued: 1,
        ..Settings::default()
    });
    let server = Arc::new(Server::start(&config));
    let running = {
        let server = server.clone();
        thread::spawn(move || server.post("/v1/executions", &spin_request(1_500)))
    };
    server.wait_for_in_flight(1);

    let queued = {
        let server = server.clone();
        thread::spawn(move || {
            let started = Instant::now();
            let result = server.post("/v1/executions", &spin_request(300));
            (started.elapsed(), result)
        })
    };
    let until = Instant::now() + Duration::from_secs(5);
    while server.get("/v1/health").1["queued"] != 1 {
        assert!(Instant::now() < until, "request never queued");
        thread::sleep(Duration::from_millis(5));
    }
    // The engine holds one running and one queued request; nothing else waits.
    let (status, full) = server.post("/v1/executions", r#"{"workload":"echo"}"#);
    assert_eq!(status, 503);
    assert_eq!(full["error"]["code"], "queue_full");

    let (waited, (status, expired)) = queued.join().unwrap();
    assert_eq!(status, 503, "{expired}");
    assert_eq!(expired["error"]["code"], "admission_timed_out");
    assert!(
        waited >= Duration::from_millis(290) && waited < Duration::from_millis(1_400),
        "{waited:?}"
    );

    let (status, ran) = running.join().unwrap();
    assert_eq!(status, 200);
    assert_eq!(ran["outcome"], "timed_out");
    let (_, health) = server.get("/v1/health");
    assert_eq!(health["in_flight"], 0);
    assert_eq!(health["queued"], 0);
    assert_eq!(health["status"], "ok");

    let server = Arc::try_unwrap(server).ok().unwrap();
    let (status, log) = server.stop();
    assert!(status.success(), "{log}");
}

#[test]
fn client_disconnect_cancels_execution_and_returns_capacity_after_cleanup() {
    let (_dir, config) = fixture(&Settings {
        in_flight: 1,
        queued: 0,
        ..Settings::default()
    });
    let server = Server::start(&config);
    let body = spin_request(3_000);
    let mut stream = TcpStream::connect(server.addr).unwrap();
    write!(
        stream,
        "POST /v1/executions HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        server.host(),
        body.len()
    )
    .unwrap();
    server.wait_for_in_flight(1);
    // Disconnect only once the guest holds a worker, so the disconnect cancels
    // a running execution rather than one still being admitted.
    server.wait_for_idle("wasmtime", 1);
    let (status, full) = server.post("/v1/executions", r#"{"workload":"echo"}"#);
    assert_eq!(
        (status, full["error"]["code"].as_str()),
        (503, Some("queue_full"))
    );

    let disconnected = Instant::now();
    stream.shutdown(Shutdown::Both).unwrap();
    drop(stream);
    server.wait_for_in_flight(0);
    let released = disconnected.elapsed();
    assert!(released < Duration::from_secs(1), "{released:?}");

    let (status, echo) = server.post(
        "/v1/executions",
        &json!({"workload": "echo", "input_base64": BASE64.encode(b"next")}).to_string(),
    );
    assert_eq!(status, 200);
    assert_eq!(echo["outcome"], "succeeded");
    let (status, log) = server.stop();
    assert!(status.success(), "{log}");
    let cancelled: Vec<&str> = log
        .lines()
        .filter(|line| line.contains("workload=spin"))
        .collect();
    assert_eq!(cancelled.len(), 1, "{log}");
    assert!(
        cancelled[0].contains("status=200 workload=spin runtime=wasmtime outcome=cancelled"),
        "{log}"
    );
    let id = cancelled[0]
        .split_whitespace()
        .find(|field| field.starts_with("id="))
        .unwrap();
    assert!(
        log.contains(&format!("execution {id} cancelled: client disconnected")),
        "{log}"
    );
    eprintln!("disconnect released capacity in {released:?}");
}

/// Ambiguous or malformed framing is refused, or framed one way and the
/// connection closed, so bytes after the first request never run as a second
/// one. Each case is followed by a smuggled `spin` request on its connection.
#[test]
fn http_framing_is_unambiguous_and_smuggled_requests_never_run() {
    let (_dir, config) = fixture(&Settings::default());
    let server = Server::start(&config);
    let host = server.host();
    let echo = r#"{"workload":"echo"}"#;
    let json = "Content-Type: application/json\r\n";
    let spin = spin_request(1_000);
    let smuggled = format!(
        "POST /v1/executions HTTP/1.1\r\nHost: {host}\r\n{json}Content-Length: {}\r\n\r\n{spin}",
        spin.len()
    );
    let chunked = format!("{:x}\r\n{echo}\r\n0\r\n\r\n", echo.len());
    let request = |version: &str, headers: &str, body: &str| {
        format!(
            "POST /v1/executions HTTP/{version}\r\nHost: {host}\r\n{json}{headers}\r\n{body}{smuggled}"
        )
    };
    let length = echo.len();
    let cases = [
        (
            "conflicting lengths",
            request(
                "1.1",
                &format!(
                    "Content-Length: {length}\r\nContent-Length: {}\r\n",
                    length + 1
                ),
                echo,
            ),
            400,
        ),
        (
            "signed length",
            request("1.1", &format!("Content-Length: +{length}\r\n"), echo),
            400,
        ),
        (
            "folded length",
            request("1.1", &format!("Content-Length: {length}\r\n 5\r\n"), echo),
            400,
        ),
        (
            "space before colon",
            request("1.1", &format!("Content-Length : {length}\r\n"), echo),
            400,
        ),
        (
            "invalid chunk size",
            request(
                "1.1",
                "Transfer-Encoding: chunked\r\n",
                &format!("zz\r\n{echo}\r\n0\r\n\r\n"),
            ),
            400,
        ),
        (
            "oversized chunk size",
            request(
                "1.1",
                "Transfer-Encoding: chunked\r\n",
                &format!("ffffffffffffffffff\r\n{echo}"),
            ),
            400,
        ),
        (
            "chunked not last",
            request("1.1", "Transfer-Encoding: chunked, gzip\r\n", &chunked),
            400,
        ),
        (
            "identity coding",
            request(
                "1.1",
                &format!("Transfer-Encoding: identity\r\nContent-Length: {length}\r\n"),
                echo,
            ),
            400,
        ),
        (
            "chunked in HTTP/1.0",
            request("1.0", "Transfer-Encoding: chunked\r\n", &chunked),
            400,
        ),
        (
            "too many headers",
            request(
                "1.1",
                &format!("{}Content-Length: {length}\r\n", "X-A: a\r\n".repeat(200)),
                echo,
            ),
            431,
        ),
    ];
    for (name, raw, expected) in &cases {
        let (status, head, _) = exchange(server.addr, raw.as_bytes());
        assert_eq!(status, *expected, "{name}: {head}");
    }

    // Codings Isolyn does not decode are refused. Their framing is valid, so
    // these carry no trailing request.
    for (name, headers, body) in [
        (
            "undecoded transfer coding",
            "Transfer-Encoding: gzip, chunked\r\n".to_string(),
            chunked.as_str(),
        ),
        (
            "content coding",
            format!("Content-Encoding: gzip\r\nContent-Length: {length}\r\n"),
            echo,
        ),
    ] {
        let raw = format!(
            "POST /v1/executions HTTP/1.1\r\nHost: {host}\r\n{json}{headers}Connection: close\r\n\r\n{body}"
        );
        let (status, head, response) = exchange(server.addr, raw.as_bytes());
        let response: Value = serde_json::from_slice(&response).unwrap();
        assert_eq!(
            (status, response["error"]["code"].as_str()),
            (415, Some("unsupported_media_type")),
            "{name}: {head}"
        );
    }

    // With both headers, chunked framing wins and the connection closes after
    // the response, so the trailing bytes are never read as a request.
    for (name, headers, body) in [
        (
            "length and chunked",
            format!(
                "Content-Length: {}\r\nTransfer-Encoding: chunked\r\n",
                chunked.len()
            ),
            &chunked,
        ),
        (
            "chunked and short length",
            "Transfer-Encoding: chunked\r\nContent-Length: 4\r\n".to_string(),
            &chunked,
        ),
    ] {
        let mut stream = TcpStream::connect(server.addr).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        stream
            .write_all(request("1.1", &headers, body).as_bytes())
            .unwrap();
        let (status, head, response) = read_response(&mut stream);
        let response: Value = serde_json::from_slice(&response).unwrap();
        assert_eq!(
            (status, response["outcome"].as_str()),
            (200, Some("succeeded")),
            "{name}: {head}"
        );
        let mut rest = Vec::new();
        stream.read_to_end(&mut rest).unwrap();
        assert!(
            rest.is_empty(),
            "{name}: {}",
            String::from_utf8_lossy(&rest)
        );
    }

    let (status, log) = server.stop();
    assert!(status.success(), "{log}");
    assert!(!log.contains("workload=spin"), "{log}");
}

/// Pins the documented pipelining limitation (docs/M5_PLAN.md §3.3). hyper
/// stops watching for end-of-file once a second request is buffered, so a
/// pipelining client's disconnect is not seen. The execution is still bounded
/// by its deadline, after which capacity returns and the service stays healthy.
#[test]
fn pipelined_disconnect_is_bounded_by_the_deadline_and_cleans_up() {
    let (_dir, config) = fixture(&Settings {
        in_flight: 1,
        queued: 0,
        ..Settings::default()
    });
    let server = Server::start(&config);
    let timeout = Duration::from_millis(1_500);
    let body = spin_request(timeout.as_millis() as u64);
    let host = server.host();
    let mut stream = TcpStream::connect(server.addr).unwrap();
    write!(
        stream,
        "POST /v1/executions HTTP/1.1\r\nHost: {host}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}\
         GET /v1/health HTTP/1.1\r\nHost: {host}\r\n\r\n",
        body.len()
    )
    .unwrap();
    server.wait_for_in_flight(1);
    let disconnected = Instant::now();
    stream.shutdown(Shutdown::Both).unwrap();
    drop(stream);

    // Unlike a plain disconnect, the execution keeps its slot.
    thread::sleep(Duration::from_millis(500));
    assert_eq!(server.get("/v1/health").1["in_flight"], 1);

    let until = disconnected + timeout + Duration::from_secs(2);
    while server.get("/v1/health").1["in_flight"] != 0 {
        assert!(
            Instant::now() < until,
            "capacity was not returned after the deadline"
        );
        thread::sleep(Duration::from_millis(10));
    }
    let released = disconnected.elapsed();
    assert!(released >= Duration::from_millis(500), "{released:?}");

    let (status, echo) = server.post(
        "/v1/executions",
        &json!({"workload": "echo", "input_base64": BASE64.encode(b"next")}).to_string(),
    );
    assert_eq!((status, echo["outcome"].as_str()), (200, Some("succeeded")));
    let (status, log) = server.stop();
    assert!(status.success(), "{log}");
    let spin: Vec<&str> = log
        .lines()
        .filter(|line| line.contains("workload=spin"))
        .collect();
    assert_eq!(spin.len(), 1, "{log}");
    assert!(spin[0].contains("outcome=timed_out"), "{log}");
    assert!(log.contains("drained=true quarantined=0"), "{log}");
    eprintln!("pipelined disconnect released capacity in {released:?}");
}

#[test]
fn shutdown_cancels_in_flight_work_and_logs_no_guest_data() {
    let (_dir, config) = fixture(&Settings::default());
    let server = Server::start(&config);
    let marker = "guest-secret-7d1f";
    let (status, echo) = server.post(
        "/v1/executions",
        &json!({"workload": "echo", "input_base64": BASE64.encode(marker)}).to_string(),
    );
    assert_eq!(status, 200);
    assert_eq!(
        BASE64
            .decode(echo["stdout_base64"].as_str().unwrap())
            .unwrap(),
        marker.as_bytes()
    );

    // A body at the output ceiling stays within the documented response bound.
    let (status, large) = server.post(
        "/v1/executions",
        &json!({"workload": "echo", "input_base64": BASE64.encode(vec![b'z'; 70_000])}).to_string(),
    );
    assert_eq!(status, 200);
    assert_eq!(large["stdout_truncated"], true);
    let encoded = large.to_string().len();
    assert!(
        encoded <= (64 * 1024usize).div_ceil(3) * 4 + 4 + 8 * 1024,
        "{encoded}"
    );

    let (addr, host) = (server.addr, server.host());
    let spinning = thread::spawn(move || {
        let body = spin_request(3_000);
        let mut stream = TcpStream::connect(addr).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        write!(
                stream,
                "POST /v1/executions HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                host,
                body.len()
            )
            .unwrap();
        let mut rest = Vec::new();
        let _ = stream.read_to_end(&mut rest);
    });
    server.wait_for_in_flight(1);
    // Stop only once the guest holds a worker, so shutdown cancels a running
    // execution rather than one still being admitted.
    server.wait_for_idle("wasmtime", 1);
    let started = Instant::now();
    let (status, log) = server.stop();
    spinning.join().unwrap();
    assert!(status.success(), "{log}");
    assert!(started.elapsed() < Duration::from_secs(2), "{log}");
    assert!(log.contains("outcome=cancelled"), "{log}");
    assert!(log.contains("drained=true quarantined=0"), "{log}");
    assert!(!log.contains(marker), "{log}");
    assert!(!log.contains(&BASE64.encode(marker)), "{log}");
}

/// Temporary diagnostic (validation branch only): the original test up to the
/// refused submission.
#[test]
#[ignore]
fn diag_original_saturation_extra_slot() {
    let (_dir, config) = fixture(&Settings {
        in_flight: 1,
        queued: 1,
        connections: 6,
        header_ms: 1_000,
        body_ms: 1_000,
        ..Settings::default()
    });
    let server = Arc::new(Server::start(&config));
    let host = server.host();
    // The queued request's deadline ends before the running one finishes, so
    // it expires in the queue rather than being admitted at the last moment.
    let spin = |server: &Arc<Server>, timeout_ms| {
        let server = server.clone();
        thread::spawn(move || server.post("/v1/executions", &spin_request(timeout_ms)))
    };
    let running = spin(&server, 3_000);
    server.wait_for_in_flight(1);
    let queued = spin(&server, 2_500);
    let until = Instant::now() + Duration::from_secs(5);
    while server.get("/v1/health").1["queued"] != 1 {
        assert!(Instant::now() < until, "request never queued");
        thread::sleep(Duration::from_millis(5));
    }

    let slow_started = Instant::now();
    let prefixes = [
        Vec::new(),
        format!("GET /v1/health HTTP/1.1\r\nHost: {host}").into_bytes(),
        format!(
            "POST /v1/executions HTTP/1.1\r\nHost: {host}\r\nContent-Type: application/json\r\nContent-Length: 50\r\n\r\n{{\"work"
        )
        .into_bytes(),
    ];
    let slow: Vec<TcpStream> = prefixes
        .iter()
        .map(|prefix| {
            let mut stream = TcpStream::connect(server.addr).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            stream.write_all(prefix).unwrap();
            stream
        })
        .collect();

    // Admission is full: new work is refused at once, not held by the
    // connections the slow clients occupy.
    let started = Instant::now();
    let (status, full) = server.post("/v1/executions", r#"{"workload":"echo"}"#);
    let first = (status, full["error"]["code"].as_str().map(str::to_owned));
    if first.1.as_deref() == Some("too_many_connections") {
        // The original test fails here. Both executions and all three slow
        // clients still hold their slots (the slow clients until their 1 s
        // deadline), so a slot that frees now belonged to a connection the
        // client had already finished with.
        let refused_at = started.elapsed();
        let mut attempts = 0;
        let second = loop {
            attempts += 1;
            thread::sleep(Duration::from_millis(2));
            let (status, again) = server.post("/v1/executions", r#"{"workload":"echo"}"#);
            let code = again["error"]["code"].as_str().map(str::to_owned);
            if code.as_deref() != Some("too_many_connections") || attempts == 50 {
                break (status, code);
            }
        };
        eprintln!(
            "DIAG extra_slot first={first:?} refused_at={refused_at:?} second={second:?} after={:?} attempts={attempts} slow_elapsed={:?}",
            started.elapsed(),
            slow_started.elapsed()
        );
    } else {
        eprintln!("DIAG no_extra_slot first={first:?}");
    }
    drop(slow);
    let _ = running.join();
    let _ = queued.join();
}
