# AGENTS.md

Instructions for coding agents working on `oxy`.

## Project Mission

`oxy` is a small, open-source numerical computing language and GPU compiler (inspired by JAX and Triton), written in Rust with Apple Metal as the first GPU backend.

- **Learning-first & transparent:** Prefer clear, understandable implementations over magic abstractions. Do not hide core compiler logic behind LLVM, MLIR, or XLA.
- **Performance-first:** Treat performance and memory layout as first-class design concerns from day one, while preserving correctness and clarity.
- **Minimal dependencies:** Keep `Cargo.toml` lean; do not add crates without approval.

See [PROJECT.md](./PROJECT.md) for the roadmap and milestones, and [docs/decisions/](./docs/decisions/) for accepted Architecture Decision Records (ADRs).

---

## Decision Boundary (Owner vs. Agent)

High-level decisions belong to the project owner. **Stop, present concise options with trade-offs, and wait for approval** before committing to:

- Language syntax, grammar, operator precedence, or runtime semantics
- Core data structures and memory layouts (tokens, AST, Tensor IR, Kernel IR, tensor buffers)
- Public APIs, CLI flags, or crate/module architecture
- New dependencies in `Cargo.toml`
- GPU scheduling, fusion rules, floating-point tolerances, or fast-math behavior
- Any use of `unsafe` outside vetted FFI boundaries (e.g., Metal bindings)

Agents may proceed autonomously within an already-approved PR scope on:

- Local helper functions and internal refactors that preserve approved designs
- Unit, integration, error-path, and edge-case tests
- Diagnostic message clarity and documentation updates
- Benchmark harnesses and reproducible measurement scripts

---

## PR Workflow

1. **Never commit directly to `main`** (after the initial bootstrap commit).
2. **One focused slice per PR:** Keep changes small, reviewable, and tied to a single milestone item (e.g., `feat/lexer`, `feat/pratt-parser`, `exp/metal-vec-add`).
3. **Required checks before proposing a PR for review:**
   - `cargo fmt --check`
   - `cargo clippy --all-targets -- -D warnings`
   - `cargo test`
   - Benchmarks (when modifying hot paths or kernels)
4. **PR summary must include:**
   - What changed and why
   - Any open questions or design trade-offs
   - Memory/allocation behavior and benchmark results (when relevant)
5. **Log lessons:** Record meaningful experiments, failures, and benchmark numbers in [DEVLOG.md](./DEVLOG.md).

---

## Performance Standards

- **Data-oriented by default:** Prefer contiguous arrays, flat arenas (`Vec<T>` + integer IDs), and `Copy` value types over pointer-chasing trees (`Box`, `Rc`) and per-node heap allocations on hot paths.
- **Zero-copy where practical:** Slice source text via byte spans or intern identifiers rather than allocating `String` per token/node.
- **GPU discipline:** Minimize host↔device copies and synchronization points, reuse buffers where safe, and keep a simple CPU reference path for correctness verification.
- **Measure, don't guess:** Never claim an optimization or speedup without reproducible measurements. Always separate:
  1. Compilation / pipeline creation time
  2. Kernel execution time (after warmup, with proper GPU synchronization)
  3. End-to-end latency
- **Report context:** Include hardware, OS/toolchain, input shapes, and repetition counts in benchmark notes.
- **Preserve semantics:** Do not silently alter floating-point semantics; document any fast-math modes and tolerances explicitly.
