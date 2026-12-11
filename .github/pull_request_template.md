## Summary

<!-- What changes and why. Link the issue if there is one. -->

## Verification

<!-- Commands you ran and their results, including any tests you skipped and why. -->

- [ ] `cargo fmt --check`
- [ ] `cargo clippy --locked --all-targets -- -D warnings`, with and without `--features cli`
- [ ] `cargo test --locked --features cli`
- [ ] Failure paths are tested, not only the success path
- [ ] Contract, threat model and CHANGELOG updated if behaviour, security or the public API changed
- [ ] New performance or security claims cite evidence under `docs/benchmarks/`
