# Support

Isolyn is experimental and maintained by one person on a best-effort basis.
There is no commercial support and no guaranteed response time, except for the
security targets in [SECURITY.md](SECURITY.md).

## Getting help

1. **GitHub Issues** for bugs and feature requests. Use the bug report or
   feature request template, and include the Isolyn version, the platform, the
   configuration and the result JSON.
2. **GitHub Discussions** for usage questions, integration feedback and ideas
   that are not yet a concrete request. Answers there help others too.
3. **support@isolyn.dev** for help with using Isolyn that cannot be discussed
   in public.

Email is answered on the same best-effort basis as issues and discussions.

Before opening an issue, check the [documentation](docs/README.md), especially
the [execution contract](docs/reference/execution-contract.md) and the
[threat model](docs/security/threat-model.md). Many apparent failures are refusals by
design: Isolyn rejects a request it cannot isolate rather than run it with
weaker guarantees.

## Other matters

- **Security vulnerabilities:** never use a public issue. Follow
  [SECURITY.md](SECURITY.md).
- **Code of Conduct reports:** follow the
  [Code of Conduct](CODE_OF_CONDUCT.md#enforcement).
- **General inquiries and brand questions:** hello@isolyn.dev. See the
  [brand license](BRAND_LICENSE.md).
- **The maintainer:** aamir@isolyn.dev, for project matters that fit none of the above.
