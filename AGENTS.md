# Working on this repository

Build the product incrementally in this repository. Do not create a disposable prototype or restart market discovery. Read the requirements, threat model, execution contract and roadmap before changing code.

Start with M1. Inspect the local Rust toolchain and available Linux environment. Explain the first small implementation slice, then implement and test it. Use stable Rust and pin resolved dependencies. Start with one crate; split only when a real boundary warrants it.

- Prefer straightforward code and explicit errors. Avoid speculative abstractions, filler comments and generated-looking prose.
- Deny capabilities by default. Never fall back to host execution or weaken isolation when a backend fails.
- Test failure paths, deadlines, output bounds and cleanup alongside successful execution.
- Do not run hostile fixtures on the developer's host. Use a disposable Linux environment without secrets or production access.
- Run formatting, clippy and relevant tests. Report actual commands and outcomes, including skipped tests and missing prerequisites.
- Record decisions that change the contract or security model. Do not claim security or performance without evidence.
- Do not install privileged software, spend money, publish, commit or push without approval.

Keep working through small tested slices of the current milestone. Ask only when blocked by a material decision or missing permission.

Product development comes first. Keep benchmark scripts, raw results and environment details reproducible; a possible SoftwareX paper is a later objective, not a milestone or implementation dependency.
