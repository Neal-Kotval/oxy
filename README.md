# oxy

A small, open-source numerical computing language and GPU compiler in Rust (targeting Apple Metal first).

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
