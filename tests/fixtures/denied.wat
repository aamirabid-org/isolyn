(module
  (import "wasi_snapshot_preview1" "environ_sizes_get"
    (func $env (param i32 i32) (result i32)))
  (import "wasi_snapshot_preview1" "fd_prestat_get"
    (func $prestat (param i32 i32) (result i32)))
  (import "wasi_snapshot_preview1" "path_open"
    (func $open (param i32 i32 i32 i32 i32 i64 i64 i32 i32) (result i32)))
  (import "wasi_snapshot_preview1" "sock_accept"
    (func $accept (param i32 i32 i32) (result i32)))
  (memory (export "memory") 1)
  (data (i32.const 32) "/etc/passwd")
  (func (export "_start")
    (if (call $env (i32.const 0) (i32.const 4)) (then unreachable))
    (if (i32.or (i32.load (i32.const 0)) (i32.load (i32.const 4))) (then unreachable))
    (if (i32.eqz (call $prestat (i32.const 3) (i32.const 8))) (then unreachable))
    (if (i32.eqz (call $open (i32.const 3) (i32.const 0) (i32.const 32)
          (i32.const 11) (i32.const 0) (i64.const 2) (i64.const 0)
          (i32.const 0) (i32.const 16))) (then unreachable))
    (if (i32.eqz (call $accept (i32.const 3) (i32.const 0) (i32.const 20)))
      (then unreachable))))
