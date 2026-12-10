# Local setup

Open this directory in VS Code. Review the Apache 2.0 license before publishing. Initialize Git locally and use a private repository at aamirabid/isolyn. Check package names and trademark conflicts before public distribution.

Check `rustc --version`, `cargo --version` and `git --version`. Use macOS for initial WASI development if appropriate; arrange a disposable Linux host for gVisor later. No privileged installation is required for M1.

## First Codex prompt

Read AGENTS.md and all documents under docs. We are building the actual product, not a disposable prototype. Inspect the environment, identify any contradictions or security gaps in the draft contracts, then implement the first M1 slice in docs/ROADMAP.md. Keep the codebase small. Run the tests and report actual results, files changed and next steps. Do not commit, push, publish or install privileged software without my approval. Do not restart product discovery.

## Repository setup

Create an empty private repository at https://github.com/aamirabid/isolyn (no generated README or license). From this directory:

```sh
git init -b main
git add .
git commit -m "Initialize Isolyn project foundation"
git remote add origin git@github.com:aamirabid/isolyn.git
git push -u origin main
code .
```

Review the files before committing. These commands assume Git and SSH access are configured.
