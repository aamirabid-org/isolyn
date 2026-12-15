# Writing guide

This guide covers the README, the website, the documentation, release notes
and any other public text about Isolyn. Development records and benchmark
evidence keep the wording they had when they were written. Correct them with a
dated note, never by rewriting.

## Product description and tagline

- Tagline: **One interface. Multiple runtimes.**
- Description: "A lightweight, policy-driven execution engine for short-lived
  WebAssembly and isolated Linux workloads."

Use both exactly as written. Do not add a second slogan.

## Voice

Write as an engineer explaining a system to another engineer. Use the active
voice, plain words and sentences of varied length. Say what the software does,
under which conditions, and what it does not do. Explain why a design choice
matters when the reason is not obvious, and stop when the point is made.

- Start with the subject. No introductions that announce what the page will
  say, and no closing summaries that repeat it.
- Use paragraphs for explanations. Use lists for items that really are
  parallel, such as steps, options or limits, and tables for comparisons.
- Use headings that name the subject: "Cleanup and capacity", not "Peace of
  mind".
- Use bold only for a term being defined or a short lead-in to a list item.
  Do not bold whole sentences.
- No rhetorical questions, no "not just X, but Y", no stock lists of three for
  rhythm, no emojis or decorative symbols.
- Do not invent experiences, opinions, users, customers or adoption.

## Spelling and punctuation

- American English: behavior, license, color, artifact, authorize. Exceptions
  are identifiers and quoted names, such as the `cancelled` outcome, the
  `summarise-page` example tool and the file `BRAND_LICENSE.md`.
- No em dashes, en dashes or double hyphens as punctuation. Use a full stop, a
  comma, a colon, a semicolon or parentheses. An en dash in a numeric range,
  such as 49–113 ms, is acceptable; "49 to 113 ms" is often clearer.
- Keep required syntax exactly as it is: command-line options such as
  `--locked`, code, configuration keys, URLs and file names.
- Hyphenate compound modifiers before a noun: policy-driven, short-lived,
  fail-closed, default-deny, in-process, open-source.
- Use "None" or "Not applicable" in an empty table cell, not a dash.

## Terms

| Use | Not |
|---|---|
| Wasmtime runtime, gVisor runtime | Wasm backend, sandbox backend (except in code) |
| WebAssembly; Wasm as a short form | WASM |
| WASI Preview 1 command module | Wasm app, function |
| static, non-PIE Linux AMD64 executable | binary, container, image |
| operator-registered workload, pinned by SHA-256 | uploaded code, user code |
| Rust library, CLI, local HTTP service (loopback) | API server, cloud service |
| outcome (`succeeded`, `guest_failed`, `timed_out`, `cancelled`, `resource_exhausted`, `infrastructure_error`) | status, result code |
| error code (`cleanup_failed`, `queue_full`, `no_eligible_runtime`) | outcome |
| experimental pre-release | beta, production-ready |

## Security wording

Say exactly what is enforced, by which runtime, and under which assumptions.

- Distinguish what is implemented and tested from assumptions, residual risks
  and future work. Link the test or the threat model.
- The two runtimes are different boundaries. Never imply that Wasmtime and
  gVisor give the same isolation, or that either is a virtual machine.
- Keep the experimental notice on any page that describes security: Isolyn has
  not been independently security reviewed and is not intended for hostile
  multi-tenant production use.
- Cleanup failure: the outcome is `infrastructure_error`, the error code is
  `cleanup_failed`, and `original_outcome` keeps what the execution did. The
  worker is retired and its slot stays charged while that engine runs. The
  accounting is in memory, so a restart does not inspect or clean the host.
- Avoid "secure", "safe", "hardened" or "guaranteed" without saying against
  what.

## Performance wording

- Give the number, the unit, the statistic (median, p95) and the sample size,
  and link the run and the evidence file.
- State the conditions: runner, CPU, runtime versions, workload, warm or fresh.
- Compare paths only within one run. Hosted runners differ between runs.
- Treat rounds, not individual samples, as the independent unit. With five
  rounds, report the consistent direction, not a confidence interval.
- "No difference was detected" is not "equivalent". Do not claim equivalence,
  zero overhead, general superiority or a failure rate that was not measured.
- Say where other systems are faster.

## Search and metadata

Write titles and descriptions for a developer deciding whether the page
answers their question.

- Each indexable page has one subject, one `<h1>`, a unique title and a
  unique description of about one or two sentences.
- Use the words developers search with (WebAssembly, Wasmtime, gVisor, WASI,
  sandbox, Rust) where they describe the page accurately. Do not repeat them to
  rank.
- Link with descriptive text, never "click here".
- No hidden text, keyword lists, doorway pages, meta keywords or invented
  ratings and reviews in structured data.

## Claims: acceptable and not

| Acceptable | Not acceptable |
|---|---|
| "Isolyn refuses a request that no runtime can meet." | "Isolyn guarantees isolation." |
| "Median 88.8 ms against 87.3 ms for direct runsc, 12 sandboxes each." | "Zero overhead over runsc." |
| "Faster than Extism at the median in the three sessions measured; tails were higher." | "Faster than Extism." |
| "Runs operator-registered tools for an agent framework." | "Safely runs any AI-generated code." |
| "Planned: a persistent compilation cache (roadmap)." | "Isolyn caches compiled modules." |

## Implemented, planned and proposed

Describe a feature as available only when it is in a published release. Name
the release. Planned work belongs in the [roadmap](roadmap.md) and is
described as planned, without dates unless the owner has set one. Proposals
and research are not features.
