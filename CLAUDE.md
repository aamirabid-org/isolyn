@AGENTS.md

AGENTS.md is the shared instruction source for every agent working here. Put engineering rules there, not in this file.

## Claude Code notes

- Treat the repository as the source of truth for milestone state. Check `git log` and the current milestone plan under `docs/` before relying on any handover summary.
- Native gVisor and adversarial suites run only through `.github/workflows/gvisor-native.yml` and `.github/workflows/ci.yml` on GitHub-hosted Linux. Never run them on the macOS host.
- Store CI evidence under `docs/benchmarks/` with the run ID in the filename, and cite the run and artifact URLs in the relevant document.
- Commits and pushes are made as `aamirabid` only. Do not add `Co-Authored-By` or any other Claude attribution to commit messages or pull requests.
