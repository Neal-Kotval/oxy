# Development Log

Short record of experiments, architectural notes, failures, and benchmark results.

## 2026-12-13 — Repository Bootstrap & v0.1 Roadmap

- Verified toolchain: `rustc 1.95.0 (59807616e 2026-04-14)`, `cargo 1.95.0 (f2d3ce0bd 2026-03-21)` on macOS `27.0.1` (`arm64`).
- Established `AGENTS.md`, `PROJECT.md`, ADR directory (`docs/decisions/`), minimal Cargo package, and CI workflow on `main`.
- Locked in [ADR-0001](./docs/decisions/0001-v0.1-frontend-and-foundations.md) and the PR-by-PR v0.1 roadmap (`docs/roadmap-v0.1`):
  - Frontend + CPU reference first, then Metal experiments, Tensor IR, and Metal codegen/fusion.
  - Data-oriented flat `Vec` + `u32` ID arenas + zero-alloc `Copy` tokens internally, with S-expr + box-drawing tree views externally.
  - `f32` everywhere for v0.1; immutable variables with shadowing; handwritten `rustc`-style diagnostics (to revisit later for multi-span rendering); `criterion` as a `dev-dependency` for benchmarks.

## 2026-12-13 — Zero-Alloc Lexer & Diagnostics (`feat/lexer-and-diagnostics`)

- Implemented 8-byte `Span` (`u32` offsets), decoupled `Diagnostic` + handwritten `rustc`-style snippet renderer (`src/diagnostics.rs`), and 12-byte `Copy` `Token` (`TokenKind` `#[repr(u8)]` + `Span`) with byte-oriented ASCII hot path and UTF-8 fallback (`src/frontend/lexer.rs`).
- Added `criterion = "0.5"` as a `dev-dependency` and `benches/lexer.rs`.
- **Benchmark (`cargo bench --bench lexer`, `rustc 1.95.0`, macOS `27.0.1` `arm64`, 100 samples after 3s warmup):**
  - `lexer/sample_program` (123 B): **152.03 ns** (`[151.40 ns, 152.71 ns]`, **771.55 MiB/s**)
  - `lexer/large_program_100kb` (110,700 B): **87.84 µs** (`[87.06 µs, 88.73 µs]`, **1.17 GiB/s**)
- **Takeaway:** Zero per-token heap allocations + `Vec::with_capacity` + direct `&[u8]` scanning hits >1.1 GiB/s sustained lexing throughput on a single core while remaining ~230 lines of straightforward Rust.
