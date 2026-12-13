# Development Log

Short record of experiments, architectural notes, failures, and benchmark results.

## 2026-12-13 — Repository Bootstrap & v0.1 Roadmap

- Verified toolchain: `rustc 1.95.0 (59807616e 2026-04-14)`, `cargo 1.95.0 (f2d3ce0bd 2026-03-21)` on macOS `27.0.1` (`arm64`).
- Established `AGENTS.md`, `PROJECT.md`, ADR directory (`docs/decisions/`), minimal Cargo package, and CI workflow on `main`.
- Locked in [ADR-0001](./docs/decisions/0001-v0.1-frontend-and-foundations.md) and the PR-by-PR v0.1 roadmap (`docs/roadmap-v0.1`):
  - Frontend + CPU reference first, then Metal experiments, Tensor IR, and Metal codegen/fusion.
  - Data-oriented flat `Vec` + `u32` ID arenas + zero-alloc `Copy` tokens internally, with S-expr + box-drawing tree views externally.
  - `f32` everywhere for v0.1; immutable variables with shadowing; handwritten `rustc`-style diagnostics (to revisit later for multi-span rendering); `criterion` as a `dev-dependency` for benchmarks.
