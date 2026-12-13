# Development Log

Short record of experiments, architectural notes, failures, and benchmark results.

## 2026-12-13 — Repository Bootstrap

- Verified toolchain: `rustc 1.95.0 (59807616e 2026-04-14)`, `cargo 1.95.0 (f2d3ce0bd 2026-03-21)` on macOS `27.0.1` (`arm64`).
- Established `AGENTS.md`, `PROJECT.md`, ADR directory (`docs/decisions/`), minimal Cargo package, and CI workflow on `main`.
- Policy: all feature and experiment work proceeds via small, reviewed PR branches off `main`.
