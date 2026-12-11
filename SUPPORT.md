# Support

Isolyn is experimental and maintained by one person on a best-effort basis.
There is no commercial support and no guaranteed response time, except for the
security targets in [SECURITY.md](SECURITY.md).

- **Bugs:** open an issue with the bug report template.
- **Feature requests:** open an issue with the feature request template.
- **Security vulnerabilities:** report them privately, as described in
  [SECURITY.md](SECURITY.md). Never use a public issue.

Before opening an issue, check the [documentation](docs/README.md), especially
the [execution contract](docs/EXECUTION_CONTRACT.md) and the
[threat model](docs/THREAT_MODEL.md). Many apparent failures are refusals by
design: Isolyn rejects a request it cannot isolate rather than run it with
weaker guarantees.
