//! Startup validation of operator configuration.

use crate::support::*;

#[test]
fn startup_rejects_unsafe_or_oversized_configuration() {
    let (dir, config) = fixture(&Settings::default());
    let (code, _) = check_config(&config);
    assert_eq!(code, 0);
    let original = std::fs::read_to_string(&config).unwrap();
    let replace = |from: &str, to: &str| {
        assert!(original.contains(from), "{from}");
        std::fs::write(&config, original.replacen(from, to, 1)).unwrap();
        check_config(&config)
    };

    for (from, to, message) in [
        ("127.0.0.1:0", "0.0.0.0:0", "not a loopback address"),
        ("127.0.0.1:0", "[::]:0", "not a loopback address"),
        ("workers = 2", "workers = 65", "wasmtime.workers"),
        (
            "max_in_flight = 2",
            "max_in_flight = 0",
            "admission.max_in_flight",
        ),
        (
            "max_queued = 2",
            "max_queued = 4097",
            "admission.max_queued",
        ),
        (
            "max_connections = 16",
            "max_connections = 257",
            "service.max_connections",
        ),
        (
            "[admission]",
            "unexpected = 1\n[admission]",
            "unknown field",
        ),
        (
            "timeout_ms = 1000",
            "timeout_ms = 3001",
            "defaults must not exceed limits",
        ),
        // A ceiling no configured runtime can honour would make part of the
        // advertised range unusable.
        (
            "timeout_ms = 3000",
            "timeout_ms = 5000",
            "limits.timeout_ms 5000 exceeds the largest runtime maximum 3000",
        ),
        (
            "memory_bytes = 67108864\noutput_bytes = 65536\n\n[defaults]",
            "memory_bytes = 134217728\noutput_bytes = 65536\n\n[defaults]",
            "limits.memory_bytes 134217728 exceeds the largest runtime maximum 67108864",
        ),
        (
            "network = \"denied\"",
            "network = \"closed\"",
            "policy.requirements",
        ),
        (
            "[[workloads]]\nname = \"exit\"\nvariants = [\"exit-wasm\"]\n",
            "",
            "not used by any workload",
        ),
        (
            "variants = [\"echo-wasm\"]",
            "variants = [\"echo-native\"]",
            "unknown artifact",
        ),
        (
            "runtime = \"wasmtime\"",
            "runtime = \"gvisor\"",
            "needs a [gvisor] section",
        ),
    ] {
        let (code, stderr) = replace(from, to);
        assert_eq!(code, 2, "{to}: {stderr}");
        assert!(stderr.contains(message), "{to}: {stderr}");
    }

    // A changed artifact is caught by its pinned digest.
    std::fs::write(&config, &original).unwrap();
    std::fs::write(
        dir.path().join("echo.wasm"),
        wat::parse_str("(module)").unwrap(),
    )
    .unwrap();
    let (code, stderr) = check_config(&config);
    assert_eq!(code, 2);
    assert!(
        stderr.contains("echo-wasm: sha256 digest mismatch"),
        "{stderr}"
    );

    // Startup work is bounded before any artifact is read: 64 workers each
    // holding a 5 MiB artifact exceeds the prepared-byte budget.
    let sparse = std::fs::File::create(dir.path().join("spin.wasm")).unwrap();
    sparse.set_len(5 * 1024 * 1024).unwrap();
    std::fs::write(&config, original.replacen("workers = 2", "workers = 64", 1)).unwrap();
    let (code, stderr) = check_config(&config);
    assert_eq!(code, 2);
    assert!(stderr.contains("workers times artifact bytes"), "{stderr}");

    // The configuration file itself is size-bounded.
    let mut padded = original.clone();
    padded.push_str(&format!("# {}\n", "x".repeat(1024 * 1024)));
    std::fs::write(&config, padded).unwrap();
    let (code, stderr) = check_config(&config);
    assert_eq!(code, 2);
    assert!(stderr.contains("larger than"), "{stderr}");

    // An explicit listen override is also restricted to loopback.
    std::fs::write(
        dir.path().join("spin.wasm"),
        wat::parse_str(FIXTURES[1].1).unwrap(),
    )
    .unwrap();
    std::fs::write(
        dir.path().join("echo.wasm"),
        wat::parse_str(FIXTURES[0].1).unwrap(),
    )
    .unwrap();
    std::fs::write(&config, &original).unwrap();
    let output = isolyn()
        .args(["serve", "--config"])
        .arg(&config)
        .args(["--listen", "0.0.0.0:0"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("not a loopback address"));
}
