<p align="center">
  <img src="./assets/logo.png" alt="oxy logo" width="112" />
</p>

<h1 align="center">oxy</h1>

<p align="center">
  A small, open-source numerical computing language and GPU compiler in Rust (targeting Apple Metal first).
</p>

> **Designed for the machine. Legible to the human by craft.**
> `oxy` optimizes memory layouts, dataflow semantics, and kernel execution for CPU caches and Apple Silicon GPUs first — then earns human (and agent) usability through clean math syntax, glass-box stage dumps, and a local Compiler Explorer.

- **Philosophy:** [PHILOSOPHY.md](./PHILOSOPHY.md)
- **Roadmap & Architecture:** [PROJECT.md](./PROJECT.md)
- **Agent Guidelines & PR Rules:** [AGENTS.md](./AGENTS.md)
- **Architecture Decisions:** [docs/decisions/](./docs/decisions/)
- **Development Log:** [DEVLOG.md](./DEVLOG.md)

## Quick Checks

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```
